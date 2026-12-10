use crate::platform::{Autostart, Current, Legacy as Left, Registration};
use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct SystemState {
    /// Whether the app is offered by the shell as a browser at all.
    pub registered: bool,
    /// Whether the user actually picked it. Windows owns this and no
    /// application may write it, so it is only ever read.
    pub is_default: bool,
    pub associations: Vec<Association>,
    pub starts_with_system: bool,
    /// False when the startup task was disabled outside the app, which cannot be
    /// undone from here: the toggle has to explain rather than pretend.
    pub startup_is_ours: bool,
    pub health: Health,
    /// What the shell would actually run. Shown as-is so a registration left by
    /// a build tree or another install names itself instead of hiding behind a
    /// verdict.
    pub registered_path: Option<String>,
    /// Present when the machine has Edge, which is what makes Teams and Outlook
    /// bypass the default browser.
    pub edge_installed: bool,
}

/// Why the app might not be receiving links even though it looks registered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Health {
    Fine,
    /// The registration points somewhere this executable no longer lives.
    Stale,
    /// Running from a build tree, which cannot own the registration at all.
    BuildTree,
    /// Registered to our own settings window, which cannot open a link.
    WrongBinary,
    /// The command names the resident, and the resident is not there. A package that shipped
    /// without it reads as healthy otherwise, while every link runs nothing.
    NoResident,
    /// Running from the disk image it was downloaded as: the registration dies when it is ejected.
    Mounted,
    NotRegistered,
}

#[derive(Debug, Clone, Serialize)]
pub struct Association {
    pub scheme: String,
    pub held: bool,
    pub owner: Option<Owner>,
    pub optional: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct Owner {
    pub name: String,
    pub icon: Option<String>,
}

const COUNTED_FOR_RECEIVES_EVERYTHING: [&str; 5] = ["http", "https", ".htm", ".html", ".xhtml"];

impl Association {
    pub fn new(scheme: String, held: bool) -> Self {
        let optional = !COUNTED_FOR_RECEIVES_EVERYTHING
            .iter()
            .any(|counted| counted.eq_ignore_ascii_case(&scheme));
        Self {
            scheme,
            held,
            owner: None,
            optional,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Legacy {
    pub path: String,
    pub version: Option<String>,
}

pub use crate::platform::{ask_to_read_profiles, browsers};

/// Off the main thread: it resolves the owners' pictures, and the window asks on every focus.
#[tauri::command(async)]
pub fn system_state() -> SystemState {
    Current.state()
}

/// Only the one answer, off the main thread: the welcome asks it every second while it waits.
#[tauri::command(async)]
pub fn system_is_default() -> bool {
    Current.is_default()
}

#[tauri::command]
pub fn system_legacy() -> Option<Legacy> {
    Left::found(&Current)
}

#[tauri::command(async)]
pub fn system_retire_legacy() -> Result<(), String> {
    Left::retire(&Current)
}

#[tauri::command]
pub fn system_reveal_legacy() {
    Left::reveal(&Current);
}

#[tauri::command(async)]
pub fn system_set_registered(enabled: bool) -> Result<SystemState, String> {
    Current.set_registered(enabled)
}

#[tauri::command(async)]
pub fn system_set_startup(enabled: bool) -> Result<SystemState, String> {
    Current.set_starts_with_system(enabled)
}

/// Re-registers against this executable, which is the only repair there is: the
/// command pointed somewhere this binary no longer lives.
#[tauri::command(async)]
pub fn system_repair() -> Result<SystemState, String> {
    Current.set_registered(true)
}

#[tauri::command(async)]
pub fn system_register_anyway() -> Result<SystemState, String> {
    Current.register_anyway()
}

#[tauri::command]
pub fn system_open_default_apps() -> Result<(), String> {
    Current.open_default_apps()
}

#[tauri::command]
pub fn system_open_files_and_folders() -> Result<(), String> {
    crate::platform::open_files_and_folders()
}

#[cfg(test)]
mod tests {
    use super::Association;

    #[test]
    fn only_the_web_schemes_and_pages_count_and_every_other_type_is_optional() {
        for counted in ["http", "https", ".htm", ".html", ".xhtml", ".HTML"] {
            assert!(
                !Association::new(counted.to_owned(), true).optional,
                "{counted}"
            );
        }
        for optional in [
            ".pdf", ".svg", ".webp", ".avif", ".mht", ".mhtml", ".shtml", ".xht",
        ] {
            assert!(
                Association::new(optional.to_owned(), true).optional,
                "{optional}"
            );
        }
    }

    #[test]
    fn no_platform_names_an_owner_yet() {
        assert!(Association::new("https".to_owned(), false).owner.is_none());
    }
}
