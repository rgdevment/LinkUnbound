use crate::platform::Registration;
use crate::system::{Association, Health, Owner, SystemState};
use linkunbound_core::{Language, Registered, link_handler, what_is_registered};
use linkunbound_platform::System;
use linkunbound_win::{
    Registration as Keys, app_key, association_report, installed_browsers, is_build_tree,
    is_default_browser, notify_associations_changed, reclaim_startup, startup_state,
    sweep_legacy_edge_capture,
};
use std::collections::HashMap;
use std::path::PathBuf;

/// The entries Windows lists are worded in the language chosen in the preferences, so a
/// registration written again after a change of language follows it.
fn registration() -> Keys {
    Keys::default().speaking(Language::chosen(&crate::store().prefs().locale).strings())
}

/// Looking registered is not the same as working: the command can point at a
/// path this executable no longer occupies, and nothing else would say so.
fn health(registration: &Keys) -> Health {
    // The manifest is the registration inside a package, and there is no path by which it can
    // be wrong: it shipped with the build.
    if linkunbound_win::packaged() {
        return Health::Fine;
    }
    let Some(handler) = handler() else {
        return Health::NotRegistered;
    };
    let command = registration.registered_command();
    let health = verdict(command.as_deref(), &handler, handler.exists());
    // Links from other apps arrive through the scheme key, which can be missing or point
    // elsewhere while the browser registration looks right.
    if health == Health::Fine && registration.own_scheme_command() != command {
        return Health::Stale;
    }
    health
}

/// Whether the resident is there is handed in rather than read here, so the verdict stays a
/// function of its arguments and every branch can be put in front of it.
fn verdict(command: Option<&str>, handler: &std::path::Path, present: bool) -> Health {
    let registered = what_is_registered(command, handler);
    // A build tree that holds the registration was registered on purpose, by the button
    // that says so; one that does not is the mistake the check exists to name.
    if is_build_tree(&handler.to_string_lossy()) && registered != Registered::Correct {
        return Health::BuildTree;
    }
    if !present {
        return Health::NoResident;
    }
    match registered {
        Registered::Correct => Health::Fine,
        Registered::WrongBinary(_) => Health::WrongBinary,
        Registered::Elsewhere(_) => Health::Stale,
        Registered::Absent => Health::NotRegistered,
    }
}

fn left_behind(
    command: Option<&str>,
    handler: &std::path::Path,
    scheme_agrees: bool,
    exists: impl Fn(&std::path::Path) -> bool,
) -> bool {
    match what_is_registered(command, handler) {
        Registered::Absent => false,
        Registered::Correct => !scheme_agrees,
        Registered::WrongBinary(_) => true,
        Registered::Elsewhere(path) => !exists(std::path::Path::new(&path)),
    }
}

/// The resident, never this process: settings cannot open a link, and
/// registering it is the one mistake this whole check exists to catch.
fn handler() -> Option<PathBuf> {
    Some(link_handler(&std::env::current_exe().ok()?))
}

/// Each owner's picture once, however many types it holds.
fn associations() -> Vec<Association> {
    let mut pictures: HashMap<String, Option<String>> = HashMap::new();
    association_report()
        .into_iter()
        .map(|found| Association {
            owner: found.owner.map(|owner| Owner {
                icon: owner.icon.and_then(|source| {
                    pictures
                        .entry(source.clone())
                        .or_insert_with(|| crate::app_icon_data(&source, &app_key(&source)))
                        .clone()
                }),
                name: owner.name,
            }),
            ..Association::new(found.kind, found.held)
        })
        .collect()
}

impl Registration for System {
    /// Follows an install that moved, on every launch: an update moves the executable and the
    /// keys keep pointing at a path that no longer exists. Only keys that are there are
    /// re-pointed — a registration the person took away stays away — and the Run value 1.x
    /// left under the same name is claimed. Creating the keys is the installer's, by `--register`.
    fn reconcile(&self) {
        // A packaged build is registered by its manifest, and its writes to these keys land in a
        // container the shell never reads — so writing them would only teach the health panel to
        // report a registration nothing honours.
        if linkunbound_win::packaged() {
            return;
        }
        let Some(handler) = handler() else { return };
        // Registering a path nothing occupies hands every link to a process that cannot start.
        if !handler.exists() {
            return;
        }
        let registration = registration();
        let command = registration.registered_command();
        let scheme_agrees = registration.own_scheme_command() == command;
        if left_behind(command.as_deref(), &handler, scheme_agrees, |p| p.exists())
            && registration.register(&handler.to_string_lossy()).is_ok()
        {
            notify_associations_changed();
        }
        if let Ok(running) = std::env::current_exe() {
            reclaim_startup(&running);
        }
        sweep_legacy_edge_capture();
    }

    /// What the installer asks for once it has put the files in place.
    fn register_for_the_installer(&self) -> bool {
        if linkunbound_win::packaged() {
            return true;
        }
        let Some(handler) = handler() else {
            return false;
        };
        if !handler.exists() {
            return false;
        }
        let done = registration().register(&handler.to_string_lossy()).is_ok();
        if done {
            notify_associations_changed();
        }
        if let Ok(running) = std::env::current_exe() {
            reclaim_startup(&running);
        }
        sweep_legacy_edge_capture();
        done
    }

    fn is_default(&self) -> bool {
        is_default_browser()
    }

    fn state(&self) -> SystemState {
        let startup = startup_state();
        let registration = Keys::default();
        SystemState {
            health: health(&registration),
            registered_path: registration.registered_command(),
            edge_installed: installed_browsers().iter().any(|b| b.id.contains("edge")),
            // The manifest registers a packaged copy; the keys a person could flip are not read.
            registered: linkunbound_win::packaged() || registration.is_registered(),
            is_default: is_default_browser(),
            associations: associations(),
            starts_with_system: startup.is_some_and(|s| s.enabled),
            startup_is_ours: startup.is_none_or(|s| s.ours_to_change),
        }
    }

    /// Only Windows may pick the default, so the most we can do is open the very
    /// panel where the user picks it.
    /// Straight to our own page rather than the list of every app on the machine: the person
    /// pressed a button that named us, and landing on an alphabetical list of a hundred entries
    /// leaves them to find us. The name is the one under `RegisteredApplications`.
    fn open_default_apps(&self) -> Result<(), String> {
        std::process::Command::new("cmd")
            .args(["/C", "start", "", &linkunbound_win::default_apps_page()])
            .spawn()
            .map(|_| ())
            .map_err(|e| e.to_string())
    }

    /// From a build tree, with eyes open: the registration points into `target/` until the
    /// next reconcile refuses to touch it, and the links stop when the folder goes.
    fn register_anyway(&self) -> Result<SystemState, String> {
        let handler = handler().ok_or_else(|| "ownPathUnknown".to_owned())?;
        if !handler.exists() {
            return Err("noResident".to_owned());
        }
        registration()
            .register_wherever(&handler.to_string_lossy())
            .map_err(|e| e.to_string())?;
        notify_associations_changed();
        Ok(self.state())
    }

    fn set_registered(&self, enabled: bool) -> Result<SystemState, String> {
        // Its writes would land in the package's own hive, and the panel would then report a
        // registration nothing honours.
        if linkunbound_win::packaged() {
            return Err("packagedRegistration".to_owned());
        }
        let outcome = if enabled {
            let handler = handler().ok_or_else(|| "ownPathUnknown".to_owned())?;
            registration().register(&handler.to_string_lossy())
        } else {
            Keys::default().unregister()
        };
        outcome.map_err(|e| e.to_string())?;
        notify_associations_changed();
        Ok(self.state())
    }
}

#[cfg(test)]
mod tests {
    use super::{left_behind, verdict};
    use crate::platform::{Current, Registration};
    use crate::system::Health;
    use std::path::Path;

    #[test]
    fn only_a_registration_nobody_answers_for_is_taken_over() {
        let here = Path::new(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe");
        let other = r#""D:\Portable\LinkUnbound\linkunbound-shell.exe" "%1""#;
        let ours = r#""C:\Program Files\LinkUnbound\linkunbound-shell.exe" "%1""#;
        let settings = r#""C:\Program Files\LinkUnbound\linkunbound-settings.exe" "%1""#;
        let alive = |_: &Path| true;
        let gone = |_: &Path| false;

        assert!(
            !left_behind(None, here, true, gone),
            "taken away stays away"
        );
        assert!(
            !left_behind(Some(other), here, true, alive),
            "another copy keeps its own"
        );
        assert!(
            left_behind(Some(other), here, true, gone),
            "a moved install is followed"
        );
        assert!(!left_behind(Some(ours), here, true, gone), "ours and whole");
        assert!(
            left_behind(Some(ours), here, false, gone),
            "ours but the scheme strayed"
        );
        assert!(
            left_behind(Some(settings), here, true, alive),
            "the wrong binary of ours"
        );
    }

    /// The screen's reaction to each verdict is tested with literals; this
    /// is the side that decides which verdict it gets.
    #[test]
    fn each_registration_gets_the_verdict_the_screen_draws() {
        let installed = Path::new(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe");

        assert_eq!(
            verdict(
                Some(r#""C:\Program Files\LinkUnbound\linkunbound-shell.exe" "%1""#),
                installed,
                true
            ),
            Health::Fine
        );
        assert_eq!(
            verdict(
                Some(r#""C:\Program Files\LinkUnbound\linkunbound-settings.exe" "%1""#),
                installed,
                true
            ),
            Health::WrongBinary,
            "settings cannot open a link, and registering it is the mistake this catches"
        );
        assert_eq!(
            verdict(
                Some(r#""C:\Otra\LinkUnbound\linkunbound-shell.exe" "%1""#),
                installed,
                true
            ),
            Health::Stale
        );
        assert_eq!(verdict(None, installed, true), Health::NotRegistered);
    }

    /// A build that shipped without the resident read as healthy, because the command and the
    /// path it was compared against were the same absent file.
    #[test]
    fn a_missing_resident_is_named_rather_than_read_as_healthy() {
        let installed = Path::new(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe");
        let command = format!("\"{}\" \"%1\"", installed.to_string_lossy());

        assert_eq!(
            verdict(Some(&command), installed, false),
            Health::NoResident,
            "a package that shipped without the resident read as Fine, because the command \
             and the path it was compared against were the same absent file"
        );
    }

    /// A build tree cannot own the registration by accident: its path disappears when the
    /// project is cleaned, and the dead key hijacks the installed copy. Holding it on purpose,
    /// through the button, reads as fine — that is what the button is for.
    #[test]
    fn a_build_tree_is_named_before_anything_else_is_judged() {
        let built = r"D:\Code\LinkUnbound\target\release\linkunbound-shell.exe";
        let command = format!("\"{built}\" \"%1\"");
        assert_eq!(
            verdict(Some(&command), Path::new(built), true),
            Health::Fine,
            "registered on purpose, from the build tree, and pointing here"
        );
        assert_eq!(
            verdict(
                Some(r#""C:\Elsewhere\linkunbound-shell.exe" "%1""#),
                Path::new(built),
                true
            ),
            Health::BuildTree,
            "a build tree holding nothing of its own is the mistake the check names"
        );
        assert_eq!(
            verdict(None, Path::new(built), true),
            Health::BuildTree,
            "and so is one not registered at all"
        );
    }

    /// Only read: writing here would change this machine's default browser and its startup.
    #[test]
    fn this_machine_is_read_the_same_way_twice_without_being_changed() {
        let first = Current.state();
        let again = Current.state();
        assert_eq!(first.registered, again.registered);
        assert_eq!(first.registered_path, again.registered_path);
        assert_eq!(first.health, again.health);
        assert_eq!(first.starts_with_system, again.starts_with_system);
        assert_eq!(first.startup_is_ours, again.startup_is_ours);
        assert_eq!(first.associations.len(), again.associations.len());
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
        assert_eq!(counted, ["http", "https", ".htm", ".html", ".xhtml"]);
    }
}
