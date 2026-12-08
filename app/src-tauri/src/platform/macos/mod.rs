//! Each contract's adapter over `linkunbound_mac` arrives here with its capability.

mod app_lifecycle;
mod app_names;
mod autostart;
mod diagnostics;
mod legacy;
mod registration;
mod shop;
mod updates;
mod window_chrome;

/// The installed browsers, until the resident's `Browsers` contract takes them.
pub fn browsers() -> Vec<linkunbound_core::Browser> {
    linkunbound_mac::installed_browsers()
}
