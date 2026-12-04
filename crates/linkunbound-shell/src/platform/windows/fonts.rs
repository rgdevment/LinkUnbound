use crate::platform::Fonts;
use linkunbound_core::fonts::Family;
use linkunbound_platform::System;

impl Fonts for System {
    fn system(&self) -> Option<String> {
        linkunbound_win::fonts::system()
    }

    fn installed(&self, name: &str) -> bool {
        linkunbound_win::fonts::installed(name)
    }

    fn families(&self) -> Vec<Family> {
        linkunbound_win::fonts::families()
    }
}
