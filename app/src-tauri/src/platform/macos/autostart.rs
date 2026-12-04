use crate::platform::{Autostart, Registration};
use crate::system::SystemState;
use linkunbound_mac::set_startup;
use linkunbound_platform::System;

impl Autostart for System {
    fn set_starts_with_system(&self, enabled: bool) -> Result<SystemState, String> {
        if crate::update::from_a_mount() {
            return Err("mounted".to_owned());
        }
        set_startup(enabled)?;
        Ok(self.state())
    }
}
