use crate::platform::{Current, Icons};
use std::path::{Path, PathBuf};

impl Icons for Current {
    const SETTINGS_SCALE: u32 = 2;

    fn icon(&self, source: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf> {
        linkunbound_mac::icon_for(source, id, dir, side)
    }
}
