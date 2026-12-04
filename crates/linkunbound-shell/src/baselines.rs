//! The picker's measures and rows as they stand today, so the per-system refactor can be
//! checked against them.

use crate::{destinations, dress};
use linkunbound_core::{Browser, Language, Profile, Strings};

fn english() -> Strings {
    Language::of_code("en").expect("en is embedded").strings()
}

fn headless() {
    i_slint_backend_testing::init_no_event_loop();
}

fn browser(id: &str, profiles: &[&str], private: bool) -> Browser {
    Browser {
        id: id.to_owned(),
        name: id.to_owned(),
        exe: format!("{id}.exe"),
        profiles: profiles
            .iter()
            .map(|p| Profile {
                id: (*p).to_owned(),
                name: (*p).to_owned(),
                args: Vec::new(),
            })
            .collect(),
        extra_args: Vec::new(),
        private_flag: private.then(|| "--incognito".to_owned()),
        icon_path: None,
        custom: false,
        hidden: false,
        keys: Default::default(),
        hidden_profiles: Default::default(),
        profile_order: Default::default(),
    }
}

/// The numbers the look is built on, pinned per system: the shadow margin is the one that
/// differs, because the Mac draws the shadow itself.
#[test]
fn the_measures_of_the_look_are_the_ones_each_system_has_always_had() {
    #[cfg(target_os = "macos")]
    assert_eq!(crate::HALO, 0.0);
    #[cfg(not(target_os = "macos"))]
    assert_eq!(crate::HALO, 18.0);
    assert_eq!(crate::CORNER, 14.0);
    assert_eq!(crate::CLASSIC_CORNER, 10.0);
    assert_eq!(crate::ICON_SIDE, 24);
}

/// With a fixed catalogue the picker shows, in this order, these names, profiles and keys:
/// a hidden browser is absent, a profile is a row of its own, a key chosen in settings
/// stays on its row and the others count up from one around it.
#[test]
fn a_fixed_catalogue_shows_the_same_rows_in_the_same_order_with_the_same_keys() {
    use slint::Model;
    headless();
    let mut chrome = browser("chrome", &["Default", "Work"], true);
    chrome.name = "Google Chrome".to_owned();
    chrome.profiles[0].name = "Personal".to_owned();
    let mut firefox = browser("firefox", &[], true);
    firefox.name = "Mozilla Firefox".to_owned();
    let mut brave = browser("brave", &[], true);
    brave.name = "Brave Browser".to_owned();
    brave.hidden = true;
    let mut edge = browser("edge", &[], true);
    edge.name = "Microsoft Edge".to_owned();
    edge.keys.insert(String::new(), 'E');
    let mut opera = browser("opera", &[], false);
    opera.name = "Opera GX".to_owned();

    let listed = destinations(&[chrome, firefox, brave, edge, opera]);
    assert_eq!(
        listed
            .iter()
            .map(|row| (row.browser_id.as_str(), row.profile_id.as_deref()))
            .collect::<Vec<_>>(),
        [
            ("chrome", Some("Default")),
            ("chrome", Some("Work")),
            ("firefox", None),
            ("edge", None),
            ("opera", None),
        ]
    );

    for look in [crate::Look::List, crate::Look::Tiles] {
        let window = crate::Picker::new().expect("a window");
        window.set_look(look);
        dress(&window, &english(), "https://a.test/x", None, &listed);
        let shown: Vec<_> = window
            .get_rows()
            .iter()
            .map(|row| {
                (
                    row.key.to_string(),
                    row.name.to_string(),
                    row.short.to_string(),
                    row.profile.to_string(),
                    row.can_private,
                )
            })
            .collect();
        let row = |key: &str, name: &str, short: &str, profile: &str, private: bool| {
            (
                key.to_owned(),
                name.to_owned(),
                short.to_owned(),
                profile.to_owned(),
                private,
            )
        };
        assert_eq!(
            shown,
            [
                row("1", "Google Chrome", "Chrome", "Personal", true),
                row("2", "Google Chrome", "Chrome", "Work", true),
                row("3", "Mozilla Firefox", "Firefox", "", true),
                row("E", "Microsoft Edge", "Edge", "", true),
                row("4", "Opera GX", "Opera GX", "", false),
            ],
            "{look:?}"
        );
    }
}
