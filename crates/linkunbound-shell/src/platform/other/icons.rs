use crate::platform::{Current, Icons};
use std::path::{Path, PathBuf};

impl Icons for Current {
    const SETTINGS_SCALE: u32 = 1;

    fn icon(&self, _source: &str, _id: &str, _dir: &Path, _side: u32) -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_picture_is_drawn_and_the_settings_keep_their_scale() {
        assert_eq!(
            Current.icon("chrome.exe", "chrome", Path::new("icons"), 24),
            None
        );
        assert_eq!(<Current as Icons>::SETTINGS_SCALE, 1);
    }
}
