use crate::platform::Legacy;
use crate::system;
use linkunbound_platform::System;

impl Legacy for System {
    fn settle(&self) -> bool {
        false
    }

    fn found(&self) -> Option<system::Legacy> {
        None
    }

    fn retire(&self) -> Result<(), String> {
        Err("notOnThisPlatform".to_owned())
    }

    fn reveal(&self) {}
}
