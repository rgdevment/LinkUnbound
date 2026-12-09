//! The resident's contracts, kept on the same `Current` as those below the core.

mod contracts;

pub use contracts::{
    Appearance, Arrival, Asked, Browsers, COLOUR, Channel, Claim, Clipboard, Dressing, Event,
    Focus, Fonts, Icons, Keyboard, LinkSource, MENU_BAR_TEMPLATE, NO_WINDOW, NoTray, OpenWith,
    Placing, Shape, Shortcut, Tray, TrayHost, WindowEvents,
};
pub use linkunbound_platform::Current;

#[cfg(any(windows, target_os = "macos"))]
mod tray_events;

#[cfg(any(windows, target_os = "macos"))]
mod tray_icon;

#[cfg(windows)]
mod windows;

#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
mod linux;

#[cfg(all(unix, not(any(target_os = "macos", target_os = "linux"))))]
mod other;

#[cfg(unix)]
mod unix;

#[cfg(all(test, windows))]
pub(crate) use windows::channel::scratch;

#[cfg(all(test, unix))]
pub(crate) use unix::channel::scratch;

#[cfg(any(test, feature = "testing"))]
pub mod fake;

#[cfg(any(test, feature = "testing"))]
pub mod conformance;

#[cfg(test)]
mod conformance_tests {
    use super::{Browsers, Current, Tray as _, conformance, fake};

    #[test]
    fn the_system_and_the_double_keep_the_link_source_contract() {
        conformance::link_source(&Current);
        conformance::link_source(&fake::System::<fake::OtherLike>::new());
    }

    #[test]
    fn the_system_and_the_double_keep_the_shortcut_contract() {
        conformance::shortcut(&Current);
        conformance::shortcut(&fake::System::<fake::WindowsLike>::new());
        conformance::shortcut(
            &fake::System::<fake::OtherLike>::new().answering_claims([super::Claim::Refused]),
        );
    }

    #[test]
    fn the_system_and_the_double_keep_the_browsers_contract() {
        conformance::browsers(&Current);
        conformance::browsers(&fake::System::<fake::WindowsLike>::new());
        let told = Current.installed().into_iter().fold(
            fake::System::<fake::MacLike>::new(),
            fake::System::with_browser,
        );
        conformance::browsers(&told);
    }

    #[test]
    fn the_system_and_the_double_keep_the_icons_contract() {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-conformance-icons-{}",
            std::process::id()
        ));
        conformance::icons(&Current, &dir);
        conformance::icons(&fake::System::<fake::WindowsLike>::new(), &dir);
        conformance::icons(&fake::System::<fake::MacLike>::new(), &dir);
        conformance::icons(
            &fake::System::<fake::OtherLike>::new().with_icon_for("nobody"),
            &dir,
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_system_and_the_double_keep_the_channel_contract() {
        conformance::channel(&Current, &super::scratch("conformance"));
        let double = fake::System::<fake::OtherLike>::new().at_address("tabear.sock", true);
        conformance::channel(&double, "nobody.sock");
    }

    #[test]
    fn the_system_and_the_double_keep_the_appearance_and_dressing_contracts() {
        conformance::appearance(&Current);
        conformance::dressing(&Current);
        conformance::appearance(&fake::System::<fake::WindowsLike>::new());
        conformance::appearance(&fake::System::<fake::MacLike>::new());
        conformance::appearance(&fake::System::<fake::OtherLike>::new());
        conformance::dressing(&fake::System::<fake::WindowsLike>::new().with_glass(true, true));
        conformance::dressing(&fake::System::<fake::MacLike>::new().with_glass(true, false));
        conformance::dressing(&fake::System::<fake::OtherLike>::new());
    }

    #[test]
    fn the_system_and_the_double_keep_the_open_with_contract() {
        conformance::open_with(&Current);
        conformance::open_with(&fake::System::<fake::WindowsLike>::new());
        conformance::open_with(&fake::System::<fake::MacLike>::new());
        conformance::open_with(&fake::System::<fake::OtherLike>::new());
    }

    #[test]
    fn the_system_and_the_double_keep_the_tray_contract() {
        conformance::tray(&Current);
        conformance::tray(&fake::System::<fake::MacLike>::new().drawn_as(super::MENU_BAR_TEMPLATE));
        conformance::tray(&fake::System::<fake::WindowsLike>::new().drawn_as(super::COLOUR));
        conformance::tray(&fake::System::<fake::OtherLike>::new().drawn_as(super::COLOUR));
        let words = linkunbound_core::Language::of_code("en")
            .expect("en is embedded")
            .strings();
        assert!(fake::System::<fake::MacLike>::new().host(&words).is_none());
    }
}
