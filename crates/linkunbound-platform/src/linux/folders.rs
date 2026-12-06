use crate::{Folders, System};
use std::path::PathBuf;

/// The temporary data folder until the XDG one takes its place.
impl Folders for System {
    fn data_base(&self) -> Option<PathBuf> {
        None
    }
}

#[cfg(test)]
mod tests {
    use crate::{Folders, System};

    #[test]
    fn no_folder_is_named() {
        assert_eq!(System.data_base(), None);
    }
}
