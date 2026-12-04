//! The settings app's contracts, kept on the same `Current` as the resident's and the core's.

mod contracts;

pub use contracts::{
    AppLifecycle, AppNames, Autostart, Legacy, Registration, Shop, Updates, WindowChrome,
};
pub use linkunbound_platform::Current;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(all(unix, not(target_os = "macos")))]
mod other;

#[cfg(test)]
pub mod fake;
