#![cfg(windows)]

mod app_key;
mod detect;
pub mod fonts;
mod home;
mod icons;
mod native;
mod origin;
mod owners;
mod packaged;
mod registration;
mod startup;
mod system;

pub use app_key::{app_key, current_key};
pub use detect::installed_browsers;
pub use home::{bring_the_data_home, tuck_the_home};
pub use icons::cached_or_extract as icon_for;
pub use native::desktop;
pub use native::{
    FileApp, apps_for, attach_parent_console, blends_windows, copy_text, current_session,
    current_user_sid, cursor, digit_behind, follow_the_scale, foreground_process_path,
    front_is_ours, front_window, is_in_front, keep_off_the_taskbar, keep_see_through,
    let_whoever_opens_next_come_forward, never_activates, notify_associations_changed,
    on_session_end, open_with, reopened_with, runs_where_most_do, shift_is_down, something_to_read,
    started_over_on_the_desktop, strip_title_icon, take_off_acrylic, take_the_keyboard, tuck_under,
    wear_acrylic, wear_solid, work_area_at, write_line_to_pipe,
};
pub use origin::source_app;
pub use owners::{Association, Owner, association_report};
pub use packaged::package_of;
pub use registration::{
    Registration, acrylic_is_available, default_apps_page, dwm_rounds_corners, is_build_tree,
    is_default_browser, is_this_package, sweep_legacy_edge_capture, transparency_is_on,
    windows_are_light,
};
pub use startup::{
    Startup, packaged, reclaim as reclaim_startup, set as set_startup, state as startup_state,
};
pub use system::system_name;

#[derive(Debug, thiserror::Error)]
pub enum RegistrationError {
    #[error("the registry refused the write: {0}")]
    Registry(#[from] std::io::Error),
    #[error("a build tree must not own the shell registration")]
    BuildTree,
}
