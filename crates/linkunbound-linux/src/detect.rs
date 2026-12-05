use linkunbound_core::Browser;
use std::path::{Path, PathBuf};

/// Nobody is asked yet, so no browser is found.
pub fn installed_browsers() -> Vec<Browser> {
    Vec::new()
}

/// No picture is drawn: the picker falls back to its letter.
pub fn icon_for(_app: &str, _id: &str, _dir: &Path, _side: u32) -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_browser_is_found_and_no_picture_is_drawn() {
        assert!(installed_browsers().is_empty());
        assert_eq!(icon_for("firefox", "firefox", Path::new("icons"), 24), None);
    }
}
