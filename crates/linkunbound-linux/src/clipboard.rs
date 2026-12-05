//! Copying the link, with no clipboard asked: nothing is copied.

pub fn copy_text(_text: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_copied() {
        assert!(!copy_text("a"));
    }
}
