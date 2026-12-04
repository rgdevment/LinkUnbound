use std::path::Path;

/// Where none answers, the common code keeps today's rule: lowercase, without `.exe`.
pub trait AppNames {
    fn key_named(&self, said: &str) -> Option<String>;

    fn name_of(&self, saved: &str) -> Option<String>;

    fn path_of(&self, key: &str) -> Option<String>;

    fn is_bundle(&self, path: &Path) -> bool;
}
