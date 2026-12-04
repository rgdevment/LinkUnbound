use crate::platform::{Autostart, Registration};
use crate::system::SystemState;
use linkunbound_platform::System;
use linkunbound_win::set_startup;

impl Autostart for System {
    fn set_starts_with_system(&self, enabled: bool) -> Result<SystemState, String> {
        set_startup(enabled).ok_or_else(|| "noStartupTask".to_owned())?;
        Ok(self.state())
    }
}
