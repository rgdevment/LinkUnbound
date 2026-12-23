#![cfg(target_os = "macos")]

mod access;
mod detect;
mod events;
mod files;
pub mod fonts;
mod glass;
mod icons;
mod legacy;
mod native;
mod profiles;
mod registration;
mod startup;

pub(crate) const OWN_BUNDLE_IDS: [&str; 2] =
    ["dev.rgdevment.linkunbound", "com.rgdevment.linkunbound"];

pub(crate) fn is_one_of_ours(bundle_id: &str) -> bool {
    OWN_BUNDLE_IDS
        .iter()
        .any(|ours| bundle_id.eq_ignore_ascii_case(ours))
}

pub use access::ask_to_read_profiles;
pub use detect::{app_named, app_path, bundle_id_named, installed_browsers};
pub use events::{Event, Listening, listen};
pub use files::{running_from, trash};
pub use glass::{liquid_glass, reduces_transparency, take_off_glass, wear_glass};
pub use icons::icon_for;
pub use legacy::{
    Legacy, installed as legacy_installed, retire as retire_legacy, reveal as reveal_legacy,
};
pub use native::{
    Watching, color_behind_the_page, copy_text, cursor, digit_behind, dress_window,
    front_application, front_is_ours, image_base, is_in_front, keep_off_the_taskbar,
    keep_what_is_typed, let_whoever_opens_next_come_forward, others_running, retire, shift_is_down,
    source_app, take_the_keyboard, translated, tuck_beside, watch_activations, windows_are_light,
    work_area_at,
};
pub use registration::{
    Holder, Reported, association_report, is_bundled, is_default_browser, own_bundle_id, register,
    unregister,
};
pub use startup::{Startup, set as set_startup, state as startup_state};
