use crate::platform::Registration;
use crate::system::{Health, SystemState};
use linkunbound_platform::System;

impl Registration for System {
    fn reconcile(&self) {}

    fn register_for_the_installer(&self) -> bool {
        true
    }

    fn is_default(&self) -> bool {
        false
    }

    fn state(&self) -> SystemState {
        SystemState {
            registered: false,
            is_default: false,
            associations: Vec::new(),
            starts_with_system: false,
            startup_is_ours: true,
            health: Health::NotRegistered,
            registered_path: None,
            edge_installed: false,
        }
    }

    fn set_registered(&self, _enabled: bool) -> Result<SystemState, String> {
        Err("notOnThisPlatform".to_owned())
    }

    fn register_anyway(&self) -> Result<SystemState, String> {
        Err("notOnThisPlatform".to_owned())
    }

    fn open_default_apps(&self) -> Result<(), String> {
        Err("notOnThisPlatform".to_owned())
    }
}
