use std::path::{Path, PathBuf};

pub trait Icons {
    const SETTINGS_SCALE: u32;

    /// A PNG inside `dir`, or nothing: it writes nowhere else.
    fn icon(&self, source: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf>;
}
