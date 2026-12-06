use crate::platform::Clipboard;
use linkunbound_platform::System;

impl Clipboard for System {
    const COPIES_THROUGH_THE_WINDOW: bool = true;

    fn copy_text(&self, text: &str) -> bool {
        linkunbound_linux::copy_text(text)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Clipboard, conformance};
    use linkunbound_platform::System;

    #[test]
    fn it_copies_nothing_and_says_so() {
        const { assert!(<System as Clipboard>::COPIES_THROUGH_THE_WINDOW) };
        conformance::clipboard_refuses(&System);
    }
}
