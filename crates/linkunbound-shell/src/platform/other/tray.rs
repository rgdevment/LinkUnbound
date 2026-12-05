use crate::platform::Tray;
use linkunbound_platform::System;

impl Tray for System {
    const TEMPLATE: bool = false;
}
