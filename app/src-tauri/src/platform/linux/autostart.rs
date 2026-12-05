use crate::platform::Autostart;
use crate::system::SystemState;
use linkunbound_platform::System;

impl Autostart for System {
    fn set_starts_with_system(&self, _enabled: bool) -> Result<SystemState, String> {
        Err("notOnThisPlatform".to_owned())
    }
}
