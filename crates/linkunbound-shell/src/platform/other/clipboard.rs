use crate::platform::Clipboard;
use linkunbound_platform::System;

impl Clipboard for System {
    fn copy_text(&self, _text: &str) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::conformance;
    use linkunbound_platform::System;

    #[test]
    fn it_copies_nothing_and_says_so() {
        conformance::clipboard_refuses(&System);
    }
}
