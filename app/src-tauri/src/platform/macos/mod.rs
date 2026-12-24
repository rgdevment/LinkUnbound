//! Each contract's adapter over `linkunbound_mac` arrives here with its capability.

mod app_lifecycle;
mod app_names;
mod autostart;
mod diagnostics;
mod legacy;
mod one_copy;
mod registration;
mod shop;
mod updates;
mod window_chrome;

/// The installed browsers, until the resident's `Browsers` contract takes them.
pub fn browsers() -> Vec<linkunbound_core::Browser> {
    linkunbound_mac::installed_browsers()
}

pub fn ask_to_read_profiles(exe: &str) -> bool {
    linkunbound_mac::ask_to_read_profiles(exe)
}

const FILES_AND_FOLDERS: &str =
    "x-apple.systempreferences:com.apple.preference.security?Privacy_FilesAndFolders";

pub fn open_files_and_folders() -> Result<(), String> {
    linkunbound_core::spawn_and_forget(
        std::process::Command::new("/usr/bin/open").arg(FILES_AND_FOLDERS),
    )
    .map_err(|e| e.to_string())
}
