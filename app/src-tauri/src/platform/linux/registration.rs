use std::collections::HashMap;

use crate::platform::Registration;
use crate::system::{Association, Health, Owner, SystemState};
use linkunbound_linux::Holder;
use linkunbound_platform::System;

/// The extension each document type stands for, so it counts for receiving everything as it does
/// on the other systems; a scheme keeps its own name.
fn told_as(reported: &str) -> String {
    match reported {
        "text/html" => ".html",
        "application/xhtml+xml" => ".xhtml",
        scheme => scheme,
    }
    .to_owned()
}

fn association(
    reported: String,
    held: bool,
    owner: Option<Holder>,
    picture: impl FnOnce(&Holder) -> Option<String>,
) -> Association {
    Association {
        owner: owner.map(|holder| Owner {
            icon: picture(&holder),
            name: holder.name,
        }),
        ..Association::new(told_as(&reported), held)
    }
}

fn health(bundled: bool, default: bool) -> Health {
    match (bundled, default) {
        (false, _) => Health::BuildTree,
        (true, true) => Health::Fine,
        (true, false) => Health::NotRegistered,
    }
}

impl Registration for System {
    fn reconcile(&self) {}

    fn register_for_the_installer(&self) -> bool {
        true
    }

    fn is_default(&self) -> bool {
        linkunbound_linux::is_default_browser()
    }

    fn state(&self) -> SystemState {
        let bundled = linkunbound_linux::is_bundled();
        let default = linkunbound_linux::is_default_browser();
        let mut pictures: HashMap<String, Option<String>> = HashMap::new();
        SystemState {
            health: health(bundled, default),
            registered: bundled,
            is_default: default,
            associations: linkunbound_linux::association_report()
                .into_iter()
                .map(|(reported, held, owner)| {
                    association(reported, held, owner, |holder| {
                        let icon = holder.icon.as_deref()?;
                        pictures
                            .entry(icon.to_owned())
                            .or_insert_with(|| crate::app_icon_data(icon, &holder.id))
                            .clone()
                    })
                })
                .collect(),
            starts_with_system: linkunbound_linux::startup::is_on(),
            startup_is_ours: true,
            registered_path: linkunbound_linux::desktop_id(),
            edge_installed: false,
        }
    }

    fn set_registered(&self, enabled: bool) -> Result<SystemState, String> {
        if enabled {
            linkunbound_linux::register()
        } else {
            linkunbound_linux::unregister()
        }?;
        Ok(self.state())
    }

    fn register_anyway(&self) -> Result<SystemState, String> {
        Err("notOnThisPlatform".to_owned())
    }

    fn open_default_apps(&self) -> Result<(), String> {
        linkunbound_linux::open_default_apps()
    }
}

#[cfg(test)]
mod tests {
    use super::health;
    use crate::platform::{Current, Registration};
    use crate::system::Health;

    #[test]
    fn each_state_gets_the_verdict_the_screen_draws() {
        assert_eq!(health(true, true), Health::Fine);
        assert_eq!(health(true, false), Health::NotRegistered);
        assert_eq!(health(false, false), Health::BuildTree);
        assert_eq!(
            health(false, true),
            Health::BuildTree,
            "whatever the account says, a build is not the copy it names"
        );
    }

    /// A test binary is not the installed copy: registering is refused rather than tried, so the
    /// tests never change the browser of whoever runs them.
    #[test]
    fn a_build_is_reported_and_refused_rather_than_registered() {
        Current.reconcile();
        assert!(Current.register_for_the_installer());
        let state = Current.state();
        assert_eq!(state.health, Health::BuildTree);
        assert!(!state.registered);
        assert!(!state.edge_installed);
        assert_eq!(
            state
                .associations
                .iter()
                .map(|a| a.scheme.as_str())
                .collect::<Vec<_>>(),
            ["http", "https", ".html", ".xhtml"]
        );
        assert_eq!(
            Current.set_registered(true).map(|_| ()),
            Err("notBundled".to_owned())
        );
        assert_eq!(
            Current.register_anyway().err().as_deref(),
            Some("notOnThisPlatform")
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
}
