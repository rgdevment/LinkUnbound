#![cfg(target_os = "linux")]

//! What the adapters ask Linux for, one module per contract, each answer still the one every
//! other Unix gets until its task fills it.

pub mod activation;
pub mod appearance;
pub mod clipboard;
mod detect;
pub mod dressing;
pub mod focus;
pub mod fonts;
pub mod icons;
mod image;
pub mod keyboard;
mod launchers;
pub mod link_source;
pub mod placing;
pub mod portal;
mod profiles;
mod registration;
pub mod resident;
pub mod session;
pub mod settings_app;
mod settings_notice;
pub mod shortcut;
pub mod startup;
pub mod tray;

pub use appearance::{reduces_transparency, windows_are_light};
pub use clipboard::copy_text;
pub use detect::installed_browsers;
pub use dressing::{keep_off_the_taskbar, take_off_glass, tuck_beside, wear_glass};
pub use focus::{
    front_application, front_is_ours, is_in_front, let_whoever_opens_next_come_forward,
    take_the_keyboard,
};
pub use icons::icon_for;
pub use image::image_base;
pub use keyboard::{digit_behind, shift_is_down};
pub use link_source::source_app;
pub use placing::{cursor, work_area_at};
pub use registration::{
    Holder, association_report, desktop_id, is_bundled, is_default_browser, open_default_apps,
    register, unregister,
};
pub use startup::set as set_startup;
