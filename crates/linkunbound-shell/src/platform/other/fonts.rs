use crate::platform::Fonts;
use linkunbound_core::fonts::Family;
use linkunbound_platform::System;

impl Fonts for System {
    fn system(&self) -> Option<String> {
        None
    }

    fn installed(&self, _name: &str) -> bool {
        false
    }

    fn families(&self) -> Vec<Family> {
        Vec::new()
    }
}
