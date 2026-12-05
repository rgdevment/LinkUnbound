use crate::platform::Clipboard;
use linkunbound_platform::System;

impl Clipboard for System {
    fn copy_text(&self, _text: &str) -> bool {
        false
    }
}
