//! The double: answers what the test tells it and remembers what it was asked.

use crate::{
    BarePaths, Facts, Folders, LINUX_WEB_FILE_EXTENSIONS, Launching, LocalFiles,
    MAC_WEB_FILE_EXTENSIONS, WINDOWS_WEB_FILE_EXTENSIONS,
};
use std::cell::{Cell, RefCell};
use std::io;
use std::marker::PhantomData;
use std::path::{Path, PathBuf};
use std::process::{Child, Command};

/// Constants belong to a type, not to a value, so each set of them is a profile of its own.
pub trait Profile {
    const EXE_SUFFIX: &'static str;
    const FALLBACK_FONT: &'static str;
    const LOCKS_OPEN_FILES: bool;
    const WEB_FILE_EXTENSIONS: &'static [&'static str];
    const BARE_PATHS: BarePaths;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct WindowsLike;

#[derive(Debug, Clone, Copy, Default)]
pub struct MacLike;

#[derive(Debug, Clone, Copy, Default)]
pub struct LinuxLike;

#[derive(Debug, Clone, Copy, Default)]
pub struct OtherLike;

impl Profile for WindowsLike {
    const EXE_SUFFIX: &'static str = ".exe";
    const FALLBACK_FONT: &'static str = "Segoe UI";
    const LOCKS_OPEN_FILES: bool = true;
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = WINDOWS_WEB_FILE_EXTENSIONS;
    const BARE_PATHS: BarePaths = BarePaths::Drive;
}

impl Profile for MacLike {
    const EXE_SUFFIX: &'static str = "";
    const FALLBACK_FONT: &'static str = ".SF NS";
    const LOCKS_OPEN_FILES: bool = false;
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = MAC_WEB_FILE_EXTENSIONS;
    const BARE_PATHS: BarePaths = BarePaths::Never;
}

impl Profile for LinuxLike {
    const EXE_SUFFIX: &'static str = "";
    const FALLBACK_FONT: &'static str = "";
    const LOCKS_OPEN_FILES: bool = false;
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = LINUX_WEB_FILE_EXTENSIONS;
    const BARE_PATHS: BarePaths = BarePaths::Posix;
}

impl Profile for OtherLike {
    const EXE_SUFFIX: &'static str = "";
    const FALLBACK_FONT: &'static str = "";
    const LOCKS_OPEN_FILES: bool = false;
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = &[];
    const BARE_PATHS: BarePaths = BarePaths::Never;
}

#[derive(Debug)]
pub struct System<P = OtherLike> {
    data_base: Option<PathBuf>,
    local_roots: Vec<PathBuf>,
    installed: Vec<String>,
    only_links: Vec<String>,
    spawned: RefCell<Vec<(String, Vec<String>)>>,
    tokens: RefCell<Vec<Option<String>>>,
    forgotten: Cell<usize>,
    made_windowless: Cell<usize>,
    profile: PhantomData<P>,
}

impl<P> Default for System<P> {
    fn default() -> Self {
        Self {
            data_base: None,
            local_roots: Vec::new(),
            installed: Vec::new(),
            only_links: Vec::new(),
            spawned: RefCell::new(Vec::new()),
            tokens: RefCell::new(Vec::new()),
            forgotten: Cell::new(0),
            made_windowless: Cell::new(0),
            profile: PhantomData,
        }
    }
}

impl<P> System<P> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_data_base(mut self, base: impl Into<PathBuf>) -> Self {
        self.data_base = Some(base.into());
        self
    }

    #[must_use]
    pub fn with_local_root(mut self, root: impl Into<PathBuf>) -> Self {
        self.local_roots.push(root.into());
        self
    }

    #[must_use]
    pub fn with_only_links(mut self, exe: impl Into<String>) -> Self {
        self.only_links.push(exe.into());
        self
    }

    #[must_use]
    pub fn with_installed(mut self, exe: impl Into<String>) -> Self {
        self.installed.push(exe.into());
        self
    }

    #[must_use]
    pub fn spawned(&self) -> Vec<(String, Vec<String>)> {
        self.spawned.borrow().clone()
    }

    /// The token each spawn was handed, in the same order as `spawned`.
    #[must_use]
    pub fn tokens(&self) -> Vec<Option<String>> {
        self.tokens.borrow().clone()
    }

    #[must_use]
    pub fn forgotten(&self) -> usize {
        self.forgotten.get()
    }

    #[must_use]
    pub fn made_windowless(&self) -> usize {
        self.made_windowless.get()
    }
}

impl<P: Profile> Facts for System<P> {
    const EXE_SUFFIX: &'static str = P::EXE_SUFFIX;
    const FALLBACK_FONT: &'static str = P::FALLBACK_FONT;
    const LOCKS_OPEN_FILES: bool = P::LOCKS_OPEN_FILES;
}

impl<P> Folders for System<P> {
    fn data_base(&self) -> Option<PathBuf> {
        self.data_base.clone()
    }
}

impl<P: Profile> LocalFiles for System<P> {
    const WEB_FILE_EXTENSIONS: &'static [&'static str] = P::WEB_FILE_EXTENSIONS;
    const BARE_PATHS: BarePaths = P::BARE_PATHS;

    fn on_this_machine(&self, path: &Path) -> bool {
        let spelled = path.to_string_lossy();
        let elsewhere = spelled.starts_with("//") || spelled.starts_with(r"\\");
        !elsewhere && self.local_roots.iter().any(|root| path.starts_with(root))
    }

    fn settled(&self, path: &Path) -> Option<PathBuf> {
        self.on_this_machine(path).then(|| path.to_path_buf())
    }
}

impl<P> Launching for System<P> {
    fn spawn(&self, exe: &str, args: &[String], token: Option<&str>) -> io::Result<()> {
        self.spawned
            .borrow_mut()
            .push((exe.to_owned(), args.to_vec()));
        self.tokens.borrow_mut().push(token.map(str::to_owned));
        if self.installed.iter().any(|one| one == exe) {
            Ok(())
        } else {
            Err(io::Error::new(io::ErrorKind::NotFound, exe.to_owned()))
        }
    }

    fn takes_only_links(&self, exe: &str) -> bool {
        self.only_links.iter().any(|one| one == exe)
    }

    fn forget(&self, mut child: Child) {
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        self.forgotten.set(self.forgotten.get() + 1);
    }

    fn windowless(&self, _command: &mut Command) {
        self.made_windowless.set(self.made_windowless.get() + 1);
    }
}
