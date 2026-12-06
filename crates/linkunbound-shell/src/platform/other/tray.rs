use crate::platform::{NoTray, Tray};
use linkunbound_core::Strings;
use linkunbound_platform::System;

impl Tray for System {
    const TEMPLATE: bool = false;

    type Host = NoTray;

    fn host(&self, _words: &Strings) -> Option<NoTray> {
        None
    }
}
