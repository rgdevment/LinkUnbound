use crate::{Settings, prefs_get, store};

/// «Confirm» and «Try again» keep the same shortcut, so only this tells the resident to ask.
#[tauri::command]
pub fn prefs_shortcut_confirm() -> Settings {
    store().ask_for_the_shortcut();
    prefs_get()
}
