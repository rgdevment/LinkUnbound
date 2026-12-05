use crate::platform::{Current, Icons};
use std::path::{Path, PathBuf};

impl Icons for Current {
    const SETTINGS_SCALE: u32 = 1;

    fn icon(&self, source: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf> {
        linkunbound_linux::icon_for(source, id, dir, side)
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
