//! What every system folder and the double answer alike, so neither drifts from the contract.

use super::{
    Appearance, Arrival, Browsers, Channel, Clipboard, Dressing, Focus, Fonts, Icons, Keyboard,
    LinkSource, NO_WINDOW, OpenWith, Placing, Shortcut, Tray,
};
use interprocess::local_socket::ListenerOptions;
use linkunbound_core::Origin;
use std::path::Path;

pub fn browsers(system: &impl Browsers) {
    for browser in system.installed() {
        assert!(!browser.name.is_empty(), "{browser:?}");
    }
}

/// `dir` is the caller's to make and to sweep: whatever comes back lies inside it.
pub fn icons<S: Icons>(system: &S, dir: &Path) {
    assert!(S::SETTINGS_SCALE >= 1);
    for source in ["", "linkunbound-conformance-no-such-program"] {
        let drawn = system.icon(source, "nobody", dir, 24);
        assert!(drawn.is_none_or(|at| at.starts_with(dir)), "{source:?}");
    }
}

/// A test runs off the main thread and outside a bundle, so nothing is heard there.
pub fn arrival<S: Arrival, D: Arrival>(system: &S, double: &D) {
    for (listening, bundled) in [
        (system.listen(|_| {}).is_some(), system.is_bundled()),
        (double.listen(|_| {}).is_some(), double.is_bundled()),
    ] {
        assert!(!listening && !bundled);
    }
    assert_eq!(
        S::DECIDES_LATER_ON_A_PLAIN_LAUNCH,
        D::DECIDES_LATER_ON_A_PLAIN_LAUNCH
    );
}

pub fn channel<S: Channel>(system: &S, nobody: &str) {
    let address = system.address();
    assert!(address.ends_with(".sock"), "{address}");
    assert_eq!(system.address(), address);
    assert!(!system.hand_over_at(nobody, "https://example.test/"));
    assert!(system.room(nobody).is_some(), "{nobody}");
    assert!(system.only_this_user(ListenerOptions::new()).is_some());
    system.opened(nobody);
}

pub fn link_source<S: LinkSource>(system: &S) {
    let _watching = system.watch();
    let nobody = Origin::named("linkunbound-conformance-no-such-app");
    assert_eq!(system.program_of(&nobody), None);
    let _ = system.clicked_in();
    if !S::TOLD_BY_THE_SENDER {
        assert_eq!(
            system.sent_from(),
            None,
            "nobody asks a sender it will not believe"
        );
    }
}

pub fn keyboard<S: Keyboard>(system: &S) {
    let _ = system.shift_is_down();
    for typed in ['0', 'a', 'Z', ' '] {
        assert_eq!(system.digit_behind(typed), None, "{typed:?}");
    }
    for digit in 1..=9u32 {
        let typed = char::from_digit(digit, 10).expect("a digit");
        let behind = system.digit_behind(typed);
        assert!(
            behind.is_none_or(|found| (1..=9).contains(&found)),
            "{typed:?} is behind {behind:?}"
        );
    }
}

/// Letting go never asks anybody anything, and nothing is pressed that was never held.
pub fn shortcut(system: &impl Shortcut) {
    for asked in [false, true] {
        assert_eq!(system.claim(None, asked), super::Claim::Off);
        assert!(!system.pressed());
    }
}

pub fn clipboard_refuses(system: &impl Clipboard) {
    assert!(!system.copy_text("a link"));
    assert!(!system.copy_text(""));
}

pub fn open_with(system: &impl OpenWith) {
    let page = std::path::Path::new("linkunbound-conformance-no-such-file.pdf");
    for kind in ["pdf", "linkunbound-conformance-no-such-type"] {
        let offered = system.offered(kind);
        assert!(offered.iter().all(|app| !app.key.is_empty()), "{kind}");
        assert!(
            offered.iter().all(|app| app.package.as_deref() != Some("")),
            "{kind}"
        );
        assert!(
            !system.open("linkunbound-conformance-no-such-app", kind, page),
            "{kind}"
        );
    }
    assert!(!system.is_this_package("linkunbound-conformance-no-such-package"));
    assert_eq!(system.key_of(""), system.key_of(""));
    let key = system.key_of("linkunbound-conformance-no-such-program");
    assert_eq!(system.current_key(&key), key);
    assert_eq!(system.package_of(""), None);
}

/// A system that hears its own focus answers for the stand-in with that focus alone.
pub fn focus<S: Focus>(system: &S) {
    if S::HEARS_ITS_OWN_FOCUS {
        assert_eq!(system.is_in_front(NO_WINDOW), system.front_is_ours());
    }
}

pub fn fonts(system: &impl Fonts) {
    assert!(system.system().is_none_or(|name| !name.is_empty()));
    assert!(!system.installed(""));
    assert!(!system.installed("linkunbound-conformance-no-such-family"));
    for family in system.families() {
        assert!(!family.name.is_empty());
        assert!(system.installed(&family.name), "{}", family.name);
    }
}

pub fn placing(system: &impl Placing) {
    let mut points = vec![(0, 0), (10, 10), (-10, -10), (i32::MAX, i32::MAX)];
    points.extend(system.cursor());
    for (x, y) in points {
        if let Some((_, _, width, height)) = system.work_area_at(x, y) {
            assert!(width > 0 && height > 0, "{width}x{height} at {x},{y}");
        }
    }
}

const PNG_SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n'];

/// Whichever picture a system hands its tray, it is a PNG the tray can decode.
pub fn tray(system: &impl Tray) {
    assert!(
        system.drawing().starts_with(PNG_SIGNATURE),
        "the tray is handed something that is not a PNG"
    );
}

/// A tone that still lets the material through, and a system that blends nothing has nothing
/// to let through.
pub fn appearance(system: &impl Appearance) {
    let _ = system.light_windows();
    let tint = system.tint();
    assert!(tint > 0.0 && tint < 1.0, "a tint of {tint}");
    let _ = (system.blends(), system.see_through());
    if let Some(accent) = system.accent() {
        assert!(
            accent.iter().all(|channel| (0.0..=1.0).contains(channel)),
            "an accent of {accent:?}"
        );
    }
}

/// A system with no material wears none, and none of it reaches a window that is not there.
pub fn dressing(system: &impl Dressing) {
    if !system.native_glass() {
        assert!(!system.wear_glass(0, true, 8.0));
        assert!(!system.wear_glass(0, false, 14.0));
    }
    let _ = system.system_rounds();
    system.never_activates(0);
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{MacLike, OtherLike, Profile, System, WindowsLike};
    use crate::platform::{Current, Placing};
    use linkunbound_core::fonts::Family;

    #[test]
    fn this_system_lists_only_families_it_has_installed() {
        super::fonts(&Current);
    }

    #[test]
    fn the_double_keeps_the_fonts_contract_as_each_system() {
        let family = Family {
            name: "Inter".into(),
            local: "Inter".into(),
            symbol: false,
        };
        super::fonts(&System::<WindowsLike>::new());
        super::fonts(&System::<MacLike>::new().with_family(family.clone()));
        super::fonts(
            &System::<OtherLike>::new()
                .with_system_font("Inter")
                .with_family(family),
        );
    }

    #[test]
    fn this_system_places_what_it_finds() {
        super::placing(&Current);
    }

    fn the_double_keeps_the_contract<P: Profile>() {
        let silent = System::<P>::new();
        super::placing(&silent);
        assert_eq!(silent.cursor(), None);
        assert_eq!(silent.work_area_at(1, 1), None);
        let told = System::<P>::new()
            .with_cursor(10, 20)
            .with_work_area(0, 0, 800, 600);
        super::placing(&told);
        assert_eq!(told.cursor(), Some((10, 20)));
        assert_eq!(told.work_area_at(10, 20), Some((0, 0, 800, 600)));
    }

    #[test]
    fn the_double_keeps_the_contract_as_each_system() {
        the_double_keeps_the_contract::<WindowsLike>();
        the_double_keeps_the_contract::<MacLike>();
        the_double_keeps_the_contract::<OtherLike>();
    }
}
