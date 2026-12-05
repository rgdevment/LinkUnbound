use crate::platform::{Autostart, Registration};
use crate::system::SystemState;
use linkunbound_platform::System;

impl Autostart for System {
    fn set_starts_with_system(&self, enabled: bool) -> Result<SystemState, String> {
        linkunbound_linux::set_startup(enabled)?;
        Ok(self.state())
    }
}
