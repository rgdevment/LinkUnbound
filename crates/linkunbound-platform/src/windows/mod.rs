mod launching;
mod local_files;

use crate::{Facts, Folders, System};
use std::path::PathBuf;

impl Facts for System {
    const EXE_SUFFIX: &'static str = ".exe";
    const FALLBACK_FONT: &'static str = "Segoe UI";
    const LOCKS_OPEN_FILES: bool = true;
}

impl Folders for System {
    fn data_base(&self) -> Option<PathBuf> {
        std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .map(PathBuf::from)
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, WindowsLike};
    use crate::{Facts, Folders, System};
    use std::path::PathBuf;

    #[test]
    fn the_facts_are_those_of_windows_and_of_its_double() {
        assert_eq!(<System as Facts>::EXE_SUFFIX, ".exe");
        assert_eq!(<System as Facts>::FALLBACK_FONT, "Segoe UI");
        const { assert!(<System as Facts>::LOCKS_OPEN_FILES) };
        assert_eq!(
            <System as Facts>::EXE_SUFFIX,
            <fake::System<WindowsLike> as Facts>::EXE_SUFFIX
        );
        assert_eq!(
            <System as Facts>::FALLBACK_FONT,
            <fake::System<WindowsLike> as Facts>::FALLBACK_FONT
        );
        assert_eq!(
            <System as Facts>::LOCKS_OPEN_FILES,
            <fake::System<WindowsLike> as Facts>::LOCKS_OPEN_FILES
        );
    }

    #[test]
    fn the_data_goes_under_the_local_app_data() {
        let local = std::env::var_os("LOCALAPPDATA").expect("Windows names LOCALAPPDATA");
        assert_eq!(System.data_base(), Some(PathBuf::from(local)));
    }
}
