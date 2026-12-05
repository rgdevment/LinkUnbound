//! A program's icon, with no theme asked: the picker falls back to its letter.

use std::path::{Path, PathBuf};

pub fn icon_for(_app: &str, _id: &str, _dir: &Path, _side: u32) -> Option<PathBuf> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_picture_is_drawn() {
        assert_eq!(icon_for("firefox", "firefox", Path::new("icons"), 24), None);
    }
}
