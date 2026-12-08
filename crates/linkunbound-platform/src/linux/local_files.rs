use crate::{BarePaths, LINUX_WEB_FILE_EXTENSIONS, LocalFiles, System, unix};
use std::path::{Path, PathBuf};

impl LocalFiles for System {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = LINUX_WEB_FILE_EXTENSIONS;
    /// `xdg-open ~/page.html` reaches the `.desktop`'s `%u` as `/home/…/page.html`, not a URL.
    const BARE_PATHS: BarePaths = BarePaths::Posix;

    fn on_this_machine(&self, path: &Path) -> bool {
        unix::on_this_machine(path)
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        unix::settled(path)
    }
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, LinuxLike};
    use crate::{BarePaths, LocalFiles, System};

    #[test]
    fn the_web_file_extensions_are_the_ones_linux_opens_in_a_browser() {
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            ["html", "htm", "xhtml", "shtml", "svg", "mht", "mhtml"]
        );
    }

    #[test]
    fn the_desktop_hands_over_an_absolute_path_and_the_double_says_the_same() {
        assert_eq!(<System as LocalFiles>::BARE_PATHS, BarePaths::Posix);
        assert_eq!(
            <System as LocalFiles>::BARE_PATHS,
            <fake::System<LinuxLike> as LocalFiles>::BARE_PATHS
        );
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            <fake::System<LinuxLike> as LocalFiles>::WEB_FILE_EXTENSIONS
        );
    }
}
