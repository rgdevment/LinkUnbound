mod launching;
mod local_files;

use crate::{Facts, Folders, System};
use std::path::PathBuf;

impl Facts for System {
    const EXE_SUFFIX: &'static str = "";
    const FALLBACK_FONT: &'static str = ".SF NS";
    const LOCKS_OPEN_FILES: bool = false;
}

impl Folders for System {
    fn data_base(&self) -> Option<PathBuf> {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library")
                .join("Application Support")
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, MacLike};
    use crate::{Facts, Folders, System};
    use std::path::PathBuf;

    #[test]
    fn the_facts_are_those_of_macos_and_of_its_double() {
        assert_eq!(<System as Facts>::EXE_SUFFIX, "");
        assert_eq!(<System as Facts>::FALLBACK_FONT, ".SF NS");
        const { assert!(!<System as Facts>::LOCKS_OPEN_FILES) };
        assert_eq!(
            <System as Facts>::EXE_SUFFIX,
            <fake::System<MacLike> as Facts>::EXE_SUFFIX
        );
        assert_eq!(
            <System as Facts>::FALLBACK_FONT,
            <fake::System<MacLike> as Facts>::FALLBACK_FONT
        );
        assert_eq!(
            <System as Facts>::LOCKS_OPEN_FILES,
            <fake::System<MacLike> as Facts>::LOCKS_OPEN_FILES
        );
    }

    #[test]
    fn the_data_goes_under_the_application_support_of_home() {
        let home = std::env::var_os("HOME").expect("a home");
        assert_eq!(
            System.data_base(),
            Some(PathBuf::from(home).join("Library/Application Support"))
        );
    }
}
