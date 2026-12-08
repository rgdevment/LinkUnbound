use crate::{BarePaths, LocalFiles, System, WINDOWS_WEB_FILE_EXTENSIONS};
use std::path::{Component, Path, PathBuf, Prefix};

impl LocalFiles for System {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = WINDOWS_WEB_FILE_EXTENSIONS;
    const BARE_PATHS: BarePaths = BarePaths::Drive;

    fn on_this_machine(&self, path: &Path) -> bool {
        matches!(
            path.components().next(),
            Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_))
        )
    }

    /// Canonicalising resolves a mapped drive to its `\\?\UNC\` origin, a host in the URL.
    fn settled(&self, path: &Path) -> Option<PathBuf> {
        Some(path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, WindowsLike};
    use crate::{BarePaths, LocalFiles, System, WINDOWS_WEB_FILE_EXTENSIONS};
    use std::path::Path;

    #[test]
    fn the_lists_are_those_windows_is_registered_for() {
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            WINDOWS_WEB_FILE_EXTENSIONS
        );
        assert_eq!(<System as LocalFiles>::BARE_PATHS, BarePaths::Drive);
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            <fake::System<WindowsLike> as LocalFiles>::WEB_FILE_EXTENSIONS
        );
        assert_eq!(
            <System as LocalFiles>::BARE_PATHS,
            <fake::System<WindowsLike> as LocalFiles>::BARE_PATHS
        );
    }

    #[test]
    fn only_a_drive_letter_is_this_machine() {
        assert!(System.on_this_machine(Path::new(r"C:\Users\ana\page.html")));
        assert!(System.on_this_machine(Path::new("Z:/mapped/page.html")));
        for elsewhere in [
            r"\\host\share\page.html",
            "//host/share/page.html",
            r"\\?\UNC\host\share\page.html",
            r"\page.html",
            "page.html",
        ] {
            assert!(!System.on_this_machine(Path::new(elsewhere)), "{elsewhere}");
        }
    }

    #[test]
    fn a_mapped_drive_is_taken_as_given() {
        let mapped = Path::new(r"Z:\nowhere\page.html");
        assert_eq!(System.settled(mapped).as_deref(), Some(mapped));
    }
}
