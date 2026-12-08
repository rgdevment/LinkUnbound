mod contracts;

pub use contracts::{BarePaths, Facts, Folders, Launching, LocalFiles};
pub use contracts::{
    LINUX_WEB_FILE_EXTENSIONS, MAC_WEB_FILE_EXTENSIONS, WINDOWS_WEB_FILE_EXTENSIONS,
};

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
mod other;

#[cfg(unix)]
mod unix;

#[cfg(any(test, feature = "testing"))]
pub mod fake;

#[cfg(any(test, feature = "testing"))]
pub mod conformance;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct System;

/// A `use` rather than a `type`, so `Current` is a value too.
pub use System as Current;
