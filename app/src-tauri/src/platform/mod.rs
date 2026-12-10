//! The settings app's contracts, kept on the same `Current` as the resident's and the core's.

mod contracts;

pub use contracts::{
    AppLifecycle, AppNames, Autostart, Diagnostics, Legacy, Registration, Shop, Updates,
    WindowChrome,
};
pub use linkunbound_platform::Current;

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::{ask_to_read_profiles, browsers, open_files_and_folders};

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::{ask_to_read_profiles, browsers, open_files_and_folders};

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::{ask_to_read_profiles, browsers, open_files_and_folders};

#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
mod other;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
pub use other::{ask_to_read_profiles, browsers, open_files_and_folders};

#[cfg(test)]
pub mod fake;
