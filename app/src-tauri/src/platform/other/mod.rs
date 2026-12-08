//! What every Unix but macOS gets today, branch by branch, arrives here with each capability.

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
    Vec::new()
}
