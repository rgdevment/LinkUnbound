//! The resident's contracts, kept on the same `Current` as those below the core.

mod contracts;

pub use contracts::{
    Appearance, Arrival, Browsers, Channel, Clipboard, Dressing, Event, Focus, Fonts, Icons,
    Keyboard, LinkSource, OpenWith, Placing, Tray,
};
pub use linkunbound_platform::Current;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(all(unix, not(target_os = "macos")))]
mod other;

#[cfg(unix)]
mod unix;

#[cfg(any(test, feature = "testing"))]
pub mod conformance;

#[cfg(any(test, feature = "testing"))]
pub mod fake;
