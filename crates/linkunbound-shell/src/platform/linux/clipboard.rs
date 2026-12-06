use crate::platform::Clipboard;
use linkunbound_platform::System;

impl Clipboard for System {
    const COPIES_THROUGH_THE_WINDOW: bool = true;

    /// The hidden text field already copied: this answers whether any clipboard could take it.
    fn copy_text(&self, text: &str) -> bool {
        linkunbound_linux::copy_text(text)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::Clipboard;
    use linkunbound_platform::System;

    #[test]
    fn the_window_copies_and_an_empty_link_never_counts() {
        const { assert!(<System as Clipboard>::COPIES_THROUGH_THE_WINDOW) };
        assert!(!System.copy_text(""));
    }
}
