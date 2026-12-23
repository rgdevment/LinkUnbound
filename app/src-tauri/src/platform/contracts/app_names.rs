use linkunbound_core::SeenApp;
use std::path::Path;

/// Where a system answers nothing, the common code keeps today's rule: the name lowercased,
/// without `.exe`, and nothing is a bundle.
pub trait AppNames {
    /// The key a rule saves for the app typed by its name.
    fn key_named(&self, _said: &str) -> Option<String> {
        None
    }

    /// The name the person reads for an app a rule saved by its key.
    fn name_of(&self, _saved: &str) -> Option<String> {
        None
    }

    /// The apps seen as the person tells them apart, where two may go by one name.
    fn told_apart(&self, seen: Vec<SeenApp>) -> Vec<SeenApp> {
        seen
    }

    /// Where the app saved under this key lives, to draw its icon.
    fn path_of(&self, _key: &str) -> Option<String> {
        None
    }

    /// Whether this path is an app that is a folder, not a file.
    fn is_bundle(&self, _path: &Path) -> bool {
        false
    }
}
