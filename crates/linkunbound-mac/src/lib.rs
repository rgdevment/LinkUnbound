#[cfg(target_os = "macos")]
mod detect;
#[cfg(target_os = "macos")]
mod events;
#[cfg(target_os = "macos")]
mod files;
#[cfg(target_os = "macos")]
pub mod fonts;
#[cfg(target_os = "macos")]
mod glass;
#[cfg(target_os = "macos")]
mod icons;
#[cfg(target_os = "macos")]
mod legacy;
#[cfg(target_os = "macos")]
mod native;
#[cfg(target_os = "macos")]
mod registration;
#[cfg(target_os = "macos")]
mod startup;

#[cfg(target_os = "macos")]
pub(crate) const OWN_BUNDLE_IDS: [&str; 2] =
    ["dev.rgdevment.linkunbound", "com.rgdevment.linkunbound"];

#[cfg(target_os = "macos")]
pub(crate) fn is_one_of_ours(bundle_id: &str) -> bool {
    OWN_BUNDLE_IDS
        .iter()
        .any(|ours| bundle_id.eq_ignore_ascii_case(ours))
}

#[cfg(target_os = "macos")]
pub use detect::{app_named, app_path, bundle_id_named, installed_browsers};
#[cfg(target_os = "macos")]
pub use events::{Event, Listening, listen};
#[cfg(target_os = "macos")]
pub use files::{running_from, trash};
#[cfg(target_os = "macos")]
pub use glass::{liquid_glass, reduces_transparency, take_off_glass, wear_glass};
#[cfg(target_os = "macos")]
pub use icons::icon_for;
#[cfg(target_os = "macos")]
pub use legacy::{
    Legacy, installed as legacy_installed, retire as retire_legacy, reveal as reveal_legacy,
};
#[cfg(target_os = "macos")]
pub use native::{
    Watching, copy_text, cursor, digit_behind, dress_window, front_application, front_is_ours,
    is_in_front, keep_off_the_taskbar, let_whoever_opens_next_come_forward, menu_bar_is_light,
    others_running, retire, shift_is_down, source_app, take_the_keyboard, translated, tuck_beside,
    watch_activations, windows_are_light, work_area_at,
};
#[cfg(target_os = "macos")]
pub use registration::{
    association_report, is_bundled, is_default_browser, own_bundle_id, register, unregister,
};
#[cfg(target_os = "macos")]
pub use startup::{Startup, set as set_startup, state as startup_state};

#[cfg(test)]
mod audit {
    use std::fs;
    use std::path::Path;

    const AUDITED: [&str; 7] = [
        "events.rs",
        "fonts.rs",
        "glass.rs",
        "icons.rs",
        "native.rs",
        "registration.rs",
        "startup.rs",
    ];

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
