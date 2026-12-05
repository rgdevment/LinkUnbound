use crate::platform::Clipboard;
use linkunbound_platform::System;

impl Clipboard for System {
    fn copy_text(&self, text: &str) -> bool {
        linkunbound_mac::copy_text(text)
    }
}
