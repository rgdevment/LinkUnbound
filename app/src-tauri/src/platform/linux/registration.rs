use crate::platform::Registration;
use crate::system::{Association, Health, SystemState};
use linkunbound_platform::System;

impl Registration for System {
    fn reconcile(&self) {}

    fn register_for_the_installer(&self) -> bool {
        true
    }

    fn is_default(&self) -> bool {
        linkunbound_linux::is_default_browser()
    }

    fn state(&self) -> SystemState {
        SystemState {
            registered: linkunbound_linux::is_bundled(),
            is_default: linkunbound_linux::is_default_browser(),
            associations: linkunbound_linux::association_report()
                .into_iter()
                .map(|(scheme, held)| Association { scheme, held })
                .collect(),
            starts_with_system: linkunbound_linux::startup::is_on(),
            startup_is_ours: true,
            health: Health::NotRegistered,
            registered_path: None,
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
        Err("notOnThisPlatform".to_owned())
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Autostart, Current, Registration};
    use crate::system::Health;

    /// Nothing here can be the default or start with the system yet, and the window already
    /// translates the refusal.
    #[test]
    fn a_system_with_no_registration_says_so_and_changes_nothing() {
        Current.reconcile();
        assert!(Current.register_for_the_installer());
        assert!(!Current.is_default());
        let state = Current.state();
        assert!(!state.registered);
        assert!(!state.is_default);
        assert!(state.associations.is_empty());
        assert!(!state.starts_with_system);
        assert!(state.startup_is_ours);
        assert_eq!(state.health, Health::NotRegistered);
        assert!(state.registered_path.is_none());
        assert!(!state.edge_installed);
        for refused in [
            Current.set_registered(true),
            Current.set_registered(false),
            Current.register_anyway(),
            Current.set_starts_with_system(true),
            Current.set_starts_with_system(false),
        ] {
            assert_eq!(refused.err().as_deref(), Some("notOnThisPlatform"));
        }
        assert_eq!(
            Current.open_default_apps().err().as_deref(),
            Some("notOnThisPlatform")
        );
    }
}
