//! Linux on std alone, with the temporary data folder: this crate sits below `linkunbound_linux`.

use crate::{Facts, Folders, Launching, LocalFiles, System, unix};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

impl Facts for System {
    const EXE_SUFFIX: &'static str = "";
    const FALLBACK_FONT: &'static str = "";
    const LOCKS_OPEN_FILES: bool = false;
}

impl Folders for System {
    fn data_base(&self) -> Option<PathBuf> {
        None
    }
}

impl LocalFiles for System {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = &[];
    const BARE_DRIVE_PATHS: bool = false;

    fn on_this_machine(&self, path: &Path) -> bool {
        unix::on_this_machine(path)
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        unix::settled(path)
    }
}

impl Launching for System {
    fn spawn(&self, exe: &str, args: &[String]) -> io::Result<()> {
        let child = Command::new(exe).args(args).spawn()?;
        self.forget(child);
        Ok(())
    }

    fn forget(&self, child: Child) {
        unix::forget(child);
    }

    fn windowless(&self, _command: &mut Command) {}
}

#[cfg(test)]
mod tests {
    use crate::fake::{self, OtherLike};
    use crate::{Facts, Folders, LocalFiles, System};

    #[test]
    fn the_facts_are_those_linux_gets_today_and_those_of_its_double() {
        assert_eq!(<System as Facts>::EXE_SUFFIX, "");
        assert_eq!(<System as Facts>::FALLBACK_FONT, "");
        const { assert!(!<System as Facts>::LOCKS_OPEN_FILES) };
        assert_eq!(
            <System as Facts>::EXE_SUFFIX,
            <fake::System<OtherLike> as Facts>::EXE_SUFFIX
        );
        assert_eq!(
            <System as Facts>::FALLBACK_FONT,
            <fake::System<OtherLike> as Facts>::FALLBACK_FONT
        );
        assert_eq!(
            <System as Facts>::LOCKS_OPEN_FILES,
            <fake::System<OtherLike> as Facts>::LOCKS_OPEN_FILES
        );
    }

    #[test]
    fn no_folder_is_named_and_no_document_opens() {
        assert_eq!(System.data_base(), None);
        assert!(<System as LocalFiles>::WEB_FILE_EXTENSIONS.is_empty());
        const { assert!(!<System as LocalFiles>::BARE_DRIVE_PATHS) };
        assert_eq!(
            <System as LocalFiles>::WEB_FILE_EXTENSIONS,
            <fake::System<OtherLike> as LocalFiles>::WEB_FILE_EXTENSIONS
        );
        assert_eq!(
            <System as LocalFiles>::BARE_DRIVE_PATHS,
            <fake::System<OtherLike> as LocalFiles>::BARE_DRIVE_PATHS
        );
    }
}
