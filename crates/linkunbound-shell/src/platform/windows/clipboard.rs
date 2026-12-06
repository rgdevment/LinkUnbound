use crate::platform::Clipboard;
use linkunbound_platform::System;

impl Clipboard for System {
    const COPIES_THROUGH_THE_WINDOW: bool = false;

    fn copy_text(&self, text: &str) -> bool {
        linkunbound_win::copy_text(text)
    }
}
