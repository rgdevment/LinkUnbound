#[cfg(windows)]
mod detect;
#[cfg(windows)]
pub mod fonts;
#[cfg(windows)]
mod icons;
#[cfg(windows)]
mod native;
#[cfg(windows)]
mod packaged;
#[cfg(windows)]
mod registration;
#[cfg(windows)]
mod startup;

#[cfg(windows)]
pub use detect::installed_browsers;
#[cfg(windows)]
pub use icons::cached_or_extract as icon_for;
#[cfg(windows)]
pub use native::{
    FileApp, app_key, apps_for, attach_parent_console, blends_windows, copy_text, current_session,
    current_user_sid, cursor, digit_behind, foreground_process_path, front_is_ours, front_window,
    is_in_front, keep_off_the_taskbar, keep_see_through, let_whoever_opens_next_come_forward,
    never_activates, notify_associations_changed, open_with, reopened_with, shift_is_down,
    source_app, strip_title_icon, take_off_acrylic, take_the_keyboard, tuck_under, wear_acrylic,
    wear_solid, work_area_at, write_line_to_pipe,
};
#[cfg(windows)]
pub use registration::{
    Registration, acrylic_is_available, association_report, default_apps_page, dwm_rounds_corners,
    is_build_tree, is_default_browser, is_this_package, sweep_legacy_edge_capture,
    taskbar_is_light, transparency_is_on, windows_are_light,
};
#[cfg(windows)]
pub use startup::{
    Startup, packaged, reclaim as reclaim_startup, set as set_startup, state as startup_state,
};

#[derive(Debug, thiserror::Error)]
pub enum RegistrationError {
    #[error("the registry refused the write: {0}")]
    Registry(#[from] std::io::Error),
    #[error("a build tree must not own the shell registration")]
    BuildTree,
}

#[cfg(test)]
mod audit {
    use std::fs;
    use std::path::Path;

    /// `native.rs` and the DirectWrite calls in `fonts.rs` are the audited exceptions. Anything
    /// else reaching for `unsafe` has to be reviewed and added here deliberately, never by accident.
    const AUDITED: [&str; 2] = ["fonts.rs", "native.rs"];

    /// Split so this file does not match its own search.
    const NEEDLE: &str = concat!("allow(unsafe", "_code)");

    fn rust_files(dir: &Path, found: &mut Vec<String>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                rust_files(&path, found);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let Ok(body) = fs::read_to_string(&path) else {
                    continue;
                };
                if body.contains(NEEDLE) {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or_default()
                        .to_owned();
                    found.push(name);
                }
            }
        }
    }

    #[test]
    fn unsafe_stays_in_the_places_it_was_audited() {
        let mut found = Vec::new();
        rust_files(
            Path::new(env!("CARGO_MANIFEST_DIR")).join("src").as_path(),
            &mut found,
        );
        found.sort();
        assert_eq!(
            found, AUDITED,
            "unsafe is allowed somewhere new; audit it and update this list"
        );
    }
}
