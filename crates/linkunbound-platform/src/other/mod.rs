//! Every Unix but macOS and Linux, with what Linux got before its own folder; nothing builds it in CI.

use crate::{BarePaths, Facts, Folders, Launching, LocalFiles, System, unix};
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
    const BARE_PATHS: BarePaths = BarePaths::Never;

    fn on_this_machine(&self, path: &Path) -> bool {
        unix::on_this_machine(path)
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        unix::settled(path)
    }
}

impl Launching for System {
    fn spawn(&self, exe: &str, args: &[String], _token: Option<&str>) -> io::Result<()> {
        let child = Command::new(exe).args(args).spawn()?;
        self.forget(child);
        Ok(())
    }

    fn forget(&self, child: Child) {
        unix::forget(child);
    }

    fn windowless(&self, _command: &mut Command) {}
}
