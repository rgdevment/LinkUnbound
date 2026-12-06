use crate::{LocalFiles, System, unix};
use std::path::{Path, PathBuf};

impl LocalFiles for System {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] =
        &["html", "htm", "xhtml", "shtml", "svg", "mht", "mhtml"];
    const BARE_DRIVE_PATHS: bool = false;

    fn on_this_machine(&self, path: &Path) -> bool {
        unix::on_this_machine(path)
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        unix::settled(path)
    }
}

#[cfg(test)]
mod tests {
    use crate::{LocalFiles, System, WINDOWS_WEB_FILE_EXTENSIONS};

    #[test]
    fn the_web_file_extensions_are_the_ones_linux_opens_in_a_browser() {
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            ["html", "htm", "xhtml", "shtml", "svg", "mht", "mhtml"]
        );
    }

    #[test]
    fn bare_drive_paths_are_not_a_thing_on_linux() {
        const { assert!(!<System as LocalFiles>::BARE_DRIVE_PATHS) };
    }

    #[test]
    fn every_linux_web_file_extension_is_one_windows_opens_too() {
        for extension in <System as LocalFiles>::WEB_FILE_EXTENSIONS {
            assert!(
                WINDOWS_WEB_FILE_EXTENSIONS.contains(extension),
                "{extension} is not a Windows web file extension"
            );
        }
    }
}
