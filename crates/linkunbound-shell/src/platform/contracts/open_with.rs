use crate::opener::Offered;
use std::path::Path;

pub trait OpenWith {
    fn offered(&self, kind: &str) -> Vec<Offered>;

    fn open(&self, key: &str, kind: &str, path: &Path) -> bool;

    fn key_of(&self, exe: &str) -> String;

    fn is_this_package(&self, key: &str) -> bool;

    /// A PNG for an offered app, drawn where the browsers' own icons are; nothing where none is.
    fn app_icon(&self, source: &str, id: &str, side: u32) -> Option<String>;
}
