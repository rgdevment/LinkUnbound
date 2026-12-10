//! Each contract's adapter over `linkunbound_linux` arrives here with its capability.

mod app_lifecycle;
mod app_names;
mod autostart;
mod diagnostics;
mod legacy;
mod registration;
mod shop;
mod updates;
mod webkit;
mod window_chrome;

/// The installed browsers, until the resident's `Browsers` contract takes them.
pub fn browsers() -> Vec<linkunbound_core::Browser> {
    linkunbound_linux::installed_browsers()
}

/// Only macOS guards a browser's profiles from other apps.
pub fn ask_to_read_profiles(_exe: &str) -> bool {
    false
}

pub fn open_files_and_folders() -> Result<(), String> {
    Err("notOnThisPlatform".to_owned())
}
