use crate::platform::{Current, Icons};
use std::path::{Path, PathBuf};

impl Icons for Current {
    const SETTINGS_SCALE: u32 = 1;

    fn icon(&self, _source: &str, _id: &str, _dir: &Path, _side: u32) -> Option<PathBuf> {
        None
    }
}
