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
    fn a_name_no_theme_knows_draws_nothing_and_the_settings_keep_their_scale() {
        assert_eq!(
            Current.icon("linkunbound-no-such-icon", "nobody", Path::new("icons"), 24),
            None
        );
        assert_eq!(<Current as Icons>::SETTINGS_SCALE, 1);
    }
}
