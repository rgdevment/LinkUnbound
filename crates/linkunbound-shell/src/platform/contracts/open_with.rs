use crate::opener::Offered;
use std::path::Path;

pub trait OpenWith {
    fn offered(&self, kind: &str) -> Vec<Offered>;

    fn open(&self, key: &str, kind: &str, path: &Path) -> bool;

    fn key_of(&self, exe: &str) -> String;

    /// A key saved by an older version, as an offered app's key reads today.
    fn current_key(&self, saved: &str) -> String {
        saved.to_owned()
    }

    /// The family of the package `exe` comes from, never kept.
    fn package_of(&self, _exe: &str) -> Option<String> {
        None
    }

    fn is_this_package(&self, key: &str) -> bool;

    /// A PNG for an offered app, drawn where the browsers' own icons are; nothing where none is.
    fn app_icon(&self, source: &str, id: &str, dir: &Path, side: u32) -> Option<String>;
}
