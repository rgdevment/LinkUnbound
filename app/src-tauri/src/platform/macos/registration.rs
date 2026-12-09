use crate::platform::Registration;
use std::collections::HashMap;

use crate::system::{Association, Health, Owner, SystemState};
use linkunbound_mac::{
    Holder, Reported, association_report, is_bundled, is_default_browser, own_bundle_id, register,
    startup_state, unregister,
};
use linkunbound_platform::System;

/// Where the person is sent to choose. Ventura moved the default browser out
/// of its own pane and into Desktop & Dock.
const DEFAULT_BROWSER_PANE: &str = "x-apple.systempreferences:com.apple.Desktop-Settings.extension";

/// Only two states can be true here. A copy outside a bundle declares no
/// schemes at all, and the registration it would claim is the directory it
/// happens to sit in.
fn health(bundled: bool, default: bool, mounted: bool) -> Health {
    if !bundled {
        return Health::BuildTree;
    }
    if mounted {
        return Health::Mounted;
    }
    if default {
        Health::Fine
    } else {
        Health::NotRegistered
    }
}

/// The owner by name and picture. One application usually opens most of the types, so its
/// picture is read once per report rather than once per type.
fn associations(
    report: Vec<Reported>,
    mut picture: impl FnMut(&Holder) -> Option<String>,
) -> Vec<Association> {
    let mut pictures: HashMap<String, Option<String>> = HashMap::new();
    report
        .into_iter()
        .map(|reported| {
            let mut association = Association::new(reported.name, reported.held);
            association.owner = reported.owner.map(|holder| Owner {
                icon: pictures
                    .entry(holder.bundle_id.to_ascii_lowercase())
                    .or_insert_with(|| picture(&holder))
                    .clone(),
                name: holder.name,
            });
            association
        })
        .collect()
}

impl Registration for System {
    /// The declaration lives in the bundle's `Info.plist` and ships with the
    /// build: there is nothing to reconcile at launch, and Launch Services owns
    /// the final choice the way `UserChoice` does on Windows.
    fn reconcile(&self) {}

    fn register_for_the_installer(&self) -> bool {
        true
    }

    fn is_default(&self) -> bool {
        is_default_browser()
    }

    fn state(&self) -> SystemState {
        let startup = startup_state();
        let bundled = is_bundled();
        let default = is_default_browser();
        SystemState {
            health: health(bundled, default, crate::update::from_a_mount()),
            registered_path: own_bundle_id(),
            edge_installed: false,
            registered: bundled,
            is_default: default,
            associations: associations(association_report(), |holder| {
                crate::app_icon_data(&holder.path, &holder.bundle_id)
            }),
            starts_with_system: startup.as_ref().is_some_and(|s| s.enabled),
            startup_is_ours: startup.is_none_or(|s| s.ours_to_change),
        }
    }

    fn open_default_apps(&self) -> Result<(), String> {
        linkunbound_core::spawn_and_forget(
            std::process::Command::new("/usr/bin/open").arg(DEFAULT_BROWSER_PANE),
        )
        .map_err(|e| e.to_string())
    }

    /// Nothing outside a bundle can be registered, from a build tree or anywhere else.
    fn register_anyway(&self) -> Result<SystemState, String> {
        Err("notOnThisPlatform".to_owned())
    }

    /// The system has no "no default browser", so letting go hands the schemes
    /// back to Safari rather than leaving links with nowhere to arrive.
    fn set_registered(&self, enabled: bool) -> Result<SystemState, String> {
        if enabled && crate::update::from_a_mount() {
            return Err("mounted".to_owned());
        }
        if enabled { register() } else { unregister() }?;
        Ok(self.state())
    }
}

#[cfg(test)]
mod tests {
    use super::{associations, health};
    use crate::platform::{Autostart, Current, Registration};
    use crate::system::Health;

    /// The screen draws a different panel for each, and a copy running outside a bundle
    /// has to be told so rather than shown a button that cannot work.
    #[test]
    fn each_state_gets_the_verdict_the_screen_draws() {
        assert_eq!(health(true, true, false), Health::Fine);
        assert_eq!(health(true, false, false), Health::NotRegistered);
        assert_eq!(
            health(false, false, false),
            Health::BuildTree,
            "a bare executable declares no schemes and owns no registration"
        );
        assert_eq!(
            health(false, true, false),
            Health::BuildTree,
            "whatever the system says, an unbundled copy is not what it named"
        );
        assert_eq!(
            health(true, true, true),
            Health::Mounted,
            "a registration pointing into a disk image dies with the eject"
        );
        assert_eq!(health(false, false, true), Health::BuildTree);
    }

    #[test]
    fn the_bundle_launches_the_resident_for_a_link() {
        let plist = include_str!("../../../Info.plist");
        let executable = plist
            .split("<key>CFBundleExecutable</key>")
            .nth(1)
            .and_then(|rest| rest.split("<string>").nth(1))
            .and_then(|rest| rest.split("</string>").next())
            .expect("the plist names an executable");
        assert_eq!(executable, "linkunbound-shell");
        assert!(plist.contains("<key>LSUIElement</key>"));
    }

    /// A test binary is not a bundle: the screen has to be told so, and both switches
    /// have to refuse with a reason rather than register the directory the binary sits in.
    /// Letting go is never tried here, since it would hand the links to Safari for real.
    #[test]
    fn a_copy_outside_a_bundle_is_reported_and_refused_rather_than_registered() {
        let state = Current.state();
        assert_eq!(state.health, Health::BuildTree);
        assert!(!state.registered);
        assert!(state.registered_path.is_none());
        assert!(!state.is_default);
        assert_eq!(state.associations.len(), 7);
        assert!(state.associations.iter().all(|a| !a.held));
        assert!(!state.starts_with_system);
        assert!(state.startup_is_ours);
        assert_eq!(
            Current.set_registered(true).map(|_| ()),
            Err("notBundled".to_owned())
        );
        assert_eq!(
            Current.set_starts_with_system(true).map(|_| ()),
            Err("noStartupTask".to_owned())
        );
    }

    #[test]
    fn the_types_it_reports_count_for_receiving_everything_by_the_names_it_gives_them() {
        let counted: Vec<String> = Current
            .state()
            .associations
            .into_iter()
            .filter(|a| !a.optional)
            .map(|a| a.scheme)
            .collect();
        assert_eq!(counted, ["http", "https", ".html", ".xhtml"]);
    }

    /// Every type tabear declares is shown, but only the web and its pages decide whether
    /// it receives everything: the drawings, the PDFs and the pictures are the person's choice.
    #[test]
    fn the_declared_extras_are_reported_as_optional() {
        let optional: Vec<String> = Current
            .state()
            .associations
            .into_iter()
            .filter(|a| a.optional)
            .map(|a| a.scheme)
            .collect();
        assert_eq!(optional, [".svg", ".pdf", ".webp"]);
    }

    fn holder(bundle_id: &str, name: &str) -> linkunbound_mac::Holder {
        linkunbound_mac::Holder {
            bundle_id: bundle_id.to_owned(),
            name: name.to_owned(),
            path: format!("/Applications/{name}.app"),
        }
    }

    fn reported(
        name: &str,
        held: bool,
        owner: Option<linkunbound_mac::Holder>,
    ) -> linkunbound_mac::Reported {
        linkunbound_mac::Reported {
            name: name.to_owned(),
            held,
            owner,
        }
    }

    /// The screen names the application, never its bundle id, and a type nobody opens keeps
    /// no owner rather than an empty one.
    #[test]
    fn each_owner_is_named_and_pictured_once_per_application() {
        let mut drawn = Vec::new();
        let report = vec![
            reported(
                "http",
                false,
                Some(holder("org.mozilla.firefox", "Firefox")),
            ),
            reported(
                "https",
                false,
                Some(holder("ORG.mozilla.Firefox", "Firefox")),
            ),
            reported(
                ".html",
                true,
                Some(holder("dev.rgdevment.linkunbound", "tabear")),
            ),
            reported(".webp", false, None),
        ];
        let found = associations(report, |h| {
            drawn.push(h.bundle_id.clone());
            Some(format!("picture of {}", h.name))
        });
        assert_eq!(drawn, ["org.mozilla.firefox", "dev.rgdevment.linkunbound"]);
        let owners: Vec<_> = found
            .iter()
            .map(|a| {
                a.owner
                    .as_ref()
                    .map(|o| (o.name.as_str(), o.icon.as_deref()))
            })
            .collect();
        assert_eq!(
            owners,
            [
                Some(("Firefox", Some("picture of Firefox"))),
                Some(("Firefox", Some("picture of Firefox"))),
                Some(("tabear", Some("picture of tabear"))),
                None,
            ]
        );
        assert_eq!(
            found
                .iter()
                .map(|a| (a.scheme.as_str(), a.held, a.optional))
                .collect::<Vec<_>>(),
            [
                ("http", false, false),
                ("https", false, false),
                (".html", true, false),
                (".webp", false, true),
            ]
        );
    }

    #[test]
    fn an_owner_without_a_picture_is_still_named() {
        let found = associations(
            vec![reported(
                "https",
                false,
                Some(holder("com.example.browser", "Example")),
            )],
            |_| None,
        );
        let owner = found[0].owner.as_ref().expect("an owner");
        assert_eq!(owner.name, "Example");
        assert!(owner.icon.is_none());
    }
}
