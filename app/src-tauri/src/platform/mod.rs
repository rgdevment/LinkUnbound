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
pub use windows::browsers;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::browsers;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::browsers;

#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
mod other;
#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
pub use other::browsers;

#[cfg(test)]
pub mod fake;
