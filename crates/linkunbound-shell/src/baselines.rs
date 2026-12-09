//! The picker's measures and rows as they stand today, so the per-system refactor can be
//! checked against them.

use crate::{destinations, dress};
use linkunbound_core::{Browser, Language, Profile, Strings};
use slint::ComponentHandle;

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
                ..Default::default()
            })
            .collect(),
        private_flag: private.then(|| "--incognito".to_owned()),
        ..Default::default()
    }
}

/// The numbers the look is built on, pinned per system: the shadow margin is the one that
/// differs, because the Mac draws the shadow itself.
#[test]
fn the_measures_of_the_look_are_the_ones_each_system_has_always_had() {
    assert_eq!(
        crate::HALO,
        <crate::platform::Current as crate::platform::Placing>::HALO
    );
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

/// Five rows in a fixed catalogue, so the body of the sheet is the same in every check below.
fn five_rows() -> Vec<crate::Listed> {
    let listed = destinations(&[
        browser("chrome", &["Default", "Work"], true),
        browser("firefox", &[], true),
        browser("edge", &[], true),
        browser("opera", &[], false),
    ]);
    assert_eq!(listed.len(), 5);
    listed
}

/// A picker dressed with the fixed catalogue apart, no halo and the given look and zoom.
fn sized(look: crate::Look, zoom: f32) -> crate::Picker {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(headless);
    let window = crate::Picker::new().expect("a window");
    window.global::<crate::Measures>().set_zoom(zoom);
    window.set_look(look);
    window.set_halo(0.0);
    window.set_group_profiles(false);
    dress(&window, &english(), "https://a.test/x", None, &five_rows());
    window
}

/// The body of the Tiles sheet written out: four tiles to a line, one to three lines, each line
/// a tile and a gap tall, the tile taller by its badges when tall, and ten for the margins.
pub(crate) fn tiles_body(zoom: f32, card: f32, count: usize, tall: bool) -> f32 {
    let face = 16.0 * card / 52.0 + 40.0 + 8.0 + (13.0 + 12.0) * zoom * 1.4 + 9.0;
    let pitch = face + if tall { 33.0 } else { 0.0 } + 6.0;
    let lines = count.div_ceil(4).clamp(1, 3) as f32;
    lines * pitch + 10.0
}

fn near(got: f32, want: f32, what: &str) {
    assert!((got - want).abs() < 0.05, "{what}: {got} is not {want}");
}

/// The sheet is as tall as its header, a hairline, its body, a hairline and the footer: the
/// header is 56 for Classic and 104 for Tabear and Tiles, the footer 74, all times the grow
/// factor (the zoom less four percent, never under one). The numbers are written out here on
/// purpose, so a header or footer that drifts fails this test.
#[test]
fn the_sheet_is_as_tall_as_its_header_body_and_footer_at_every_zoom() {
    for zoom in [1.0_f32, 1.5] {
        let grow = (zoom * 0.96).max(1.0);
        let list = sized(crate::Look::List, zoom);
        let measures = list.global::<crate::Measures>();
        let row = measures.get_row();
        let card = measures.get_card();

        let list_body = 5.0 * row + 11.0;
        near(
            list.get_wanted_height(),
            56.0 * grow + 1.0 + list_body + 1.0 + 74.0 * grow,
            &format!("List at zoom {zoom}"),
        );

        let bear = sized(crate::Look::Bear, zoom);
        let cards_body = 2.0 * (card + 6.0) + 10.0;
        near(
            bear.get_wanted_height(),
            104.0 * grow + 1.0 + cards_body + 1.0 + 74.0 * grow,
            &format!("Bear at zoom {zoom}"),
        );

        let tiles = sized(crate::Look::Tiles, zoom);
        near(
            tiles.get_wanted_height(),
            104.0 * grow + 1.0 + tiles_body(zoom, card, 5, false) + 1.0 + 74.0 * grow,
            &format!("Tiles at zoom {zoom}, five tiles in two lines of four"),
        );
        near(
            tiles.get_wanted_width(),
            bear.get_wanted_width(),
            &format!("Tiles keep the width of Bear at zoom {zoom}"),
        );
    }
}

/// The halo is added on both sides of the sheet and nothing else changes with it.
#[test]
fn the_halo_adds_two_margins_to_the_height() {
    let window = sized(crate::Look::List, 1.0);
    let bare = window.get_wanted_height();
    window.set_halo(18.0);
    near(window.get_wanted_height(), bare + 36.0, "halo of 18");
}

/// The header keeps its height whatever the line at the end of the address says: nothing,
/// where the link came from, that it opens privately, or a problem of either weight.
#[test]
fn the_header_does_not_change_height_with_the_status_line() {
    for zoom in [1.0_f32, 1.5] {
        for look in [crate::Look::List, crate::Look::Bear, crate::Look::Tiles] {
            let window = sized(look, zoom);
            let empty = window.get_wanted_height();

            window.set_source_line("From Slack".into());
            near(window.get_wanted_height(), empty, "an origin");

            window.set_private_line("Opens privately".into());
            window.set_private_on(true);
            near(window.get_wanted_height(), empty, "the private line");
            window.set_private_on(false);

            window.set_problem("Something went wrong".into());
            window.set_alarming(true);
            near(window.get_wanted_height(), empty, "an alarming problem");
            window.set_alarming(false);
            near(window.get_wanted_height(), empty, "a cautious problem");

            window.set_problem("".into());
            window.set_source_line("".into());
            near(window.get_wanted_height(), empty, "back to empty");
        }
    }
}
