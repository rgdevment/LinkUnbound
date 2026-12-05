#![cfg(target_os = "linux")]

//! What the adapters ask Linux for, each answer still the one every other Unix gets.

mod detect;
pub mod fonts;
mod native;
mod registration;
mod startup;

pub use detect::{icon_for, installed_browsers};
pub use native::{
    copy_text, cursor, digit_behind, front_application, front_is_ours, is_in_front,
    keep_off_the_taskbar, let_whoever_opens_next_come_forward, reduces_transparency, shift_is_down,
    source_app, take_off_glass, take_the_keyboard, tuck_beside, wear_glass, windows_are_light,
    work_area_at,
};
pub use registration::{association_report, is_bundled, is_default_browser, register, unregister};
pub use startup::set as set_startup;
