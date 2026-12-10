//! The picker's measures and rows as they stand today, so the per-system refactor can be
//! checked against them.

use crate::{destinations, dress};
use linkunbound_core::{Browser, Density, Language, Profile, Strings, TextSize};
use slint::ComponentHandle;

const LOOKS: [crate::Look; 7] = [
    crate::Look::Bear,
    crate::Look::List,
    crate::Look::Tiles,
    crate::Look::Compact,
    crate::Look::Keys,
    crate::Look::Orbit,
    crate::Look::Text,
];

const DENSITIES: [Density; 3] = [Density::Compact, Density::Normal, Density::Comfortable];

fn every_look_grouped_or_not() -> impl Iterator<Item = (crate::Look, bool)> {
    LOOKS
        .into_iter()
        .flat_map(|look| [(look, false), (look, true)])
}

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

    for (look, group) in every_look_grouped_or_not() {
        let window = crate::Picker::new().expect("a window");
        window.set_look(look);
        window.set_group_profiles(group);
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
            "{look:?}, grouped {group}"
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

/// The corner of the sheet is the one the Slint look starts from, the halo of each system is
/// the one its placing says, and the halo adds a margin on both sides of every look.
#[test]
fn the_corner_and_the_halo_are_the_same_for_every_look() {
    let window = sized(crate::Look::List, 1.0);
    assert_eq!(
        f64::from(window.global::<crate::Measures>().get_r_win()),
        crate::CORNER,
        "the sheet starts from the corner the shell names"
    );
    assert_eq!(
        crate::HALO,
        <crate::platform::Current as crate::platform::Placing>::HALO
    );
    for look in LOOKS {
        let window = sized(look, 1.0);
        let bare = window.get_wanted_height();
        let bare_width = window.get_wanted_width();
        window.set_halo(crate::HALO);
        near(
            window.get_wanted_height(),
            bare + 2.0 * crate::HALO,
            &format!("{look:?} height"),
        );
        near(
            window.get_wanted_width(),
            bare_width + 2.0 * crate::HALO,
            &format!("{look:?} width"),
        );
    }
}

/// Browsers numbered from zero, every third with two profiles: six browsers make eight rows
/// in six cards.
fn catalogue(browsers: usize) -> Vec<crate::Listed> {
    let all: Vec<Browser> = (0..browsers)
        .map(|n| {
            let profiles: &[&str] = if n % 3 == 0 { &["A", "B"] } else { &[] };
            browser(&format!("b{n}"), profiles, true)
        })
        .collect();
    destinations(&all)
}

/// A picker with the person's density, the catalogue, a look and grouping or not.
fn measured(
    look: crate::Look,
    density: Density,
    grouped: bool,
    rows: &[crate::Listed],
) -> crate::Picker {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(headless);
    let window = crate::Picker::new().expect("a window");
    crate::measure::wear(&window, TextSize::Normal, density, false);
    window.set_look(look);
    window.set_halo(0.0);
    window.set_group_profiles(grouped);
    dress(&window, &english(), "https://a.test/x", None, rows);
    window
}

/// The sheet of every look at every density, grouped and not, for a lone browser with profiles
/// (two rows), eight rows in six cards, and eighteen rows in thirteen cards. The List, Keys and
/// Text sheets share their measures; Tiles and the cards grow with the cards and the profiles
/// under them; Compact is a strip of icons that only widens; Orbit is a disk of the same size at
/// every density, drawn as Tabear past nine destinations as the resident draws it.
#[test]
fn every_look_measures_what_it_has_always_measured_at_every_density() {
    // Every mismatch is gathered, so one run shows all the numbers that drifted.
    let mut off: Vec<String> = Vec::new();
    let mut near = |got: f32, want: f32, what: &str| {
        if (got - want).abs() >= 0.05 {
            off.push(format!("{what}: {got} is not {want}"));
        }
    };
    // The width of a sheet that holds text follows the system's own font, so it is held between
    // the least the look asks for and what a sheet may grow to, never to an exact number.
    let mut sheet_widths: Vec<(f32, f32, f32, String)> = Vec::new();
    let (lone, some, many) = (catalogue(1), catalogue(6), catalogue(13));
    assert_eq!((lone.len(), some.len(), many.len()), (2, 8, 18));

    for look in LOOKS {
        for density in DENSITIES {
            let (row, _, card) = crate::measure::stands(density);
            let zoom = 1.0_f32;
            for (rows, cards_when_grouped) in [(&lone, 2), (&some, 6), (&many, 13)] {
                for grouped in [false, true] {
                    let drawn = crate::drawn_look(look, rows, grouped);
                    if look == crate::Look::Orbit {
                        let past_nine_destinations = rows.len() == many.len();
                        let want = if past_nine_destinations {
                            crate::Look::Bear
                        } else {
                            crate::Look::Orbit
                        };
                        assert_eq!(drawn, want, "Orbit, {} rows", rows.len());
                    }
                    let picker = measured(drawn, density, grouped, rows);
                    let what = format!(
                        "{look:?} drawn as {drawn:?}, {density:?}, {} rows, grouped {grouped}",
                        rows.len()
                    );
                    // A lone browser shows each profile on top of it, never in cards.
                    let draws_cards = matches!(
                        drawn,
                        crate::Look::List
                            | crate::Look::Text
                            | crate::Look::Bear
                            | crate::Look::Tiles
                    );
                    let together = grouped && draws_cards && rows.len() != 2;
                    assert_eq!(picker.get_grouped(), together, "{what}");
                    let cards = if together {
                        cards_when_grouped
                    } else {
                        rows.len()
                    };
                    let list_like = 56.0 + 1.0 + cards.min(9) as f32 * row + 11.0 + 1.0 + 74.0;
                    match drawn {
                        crate::Look::List | crate::Look::Text => {
                            near(picker.get_wanted_height(), list_like, &what);
                            sheet_widths.push((
                                picker.get_wanted_width(),
                                380.0,
                                560.0,
                                what.clone(),
                            ));
                            near(picker.get_drawn_icon_side(), icon_of(density), &what);
                        }
                        crate::Look::Keys => {
                            let flat =
                                56.0 + 1.0 + rows.len().min(9) as f32 * row + 11.0 + 1.0 + 74.0;
                            near(picker.get_wanted_height(), flat, &what);
                            sheet_widths.push((
                                picker.get_wanted_width(),
                                380.0,
                                560.0,
                                what.clone(),
                            ));
                            near(picker.get_drawn_icon_side(), icon_of(density), &what);
                            assert!(!picker.get_grouped(), "{what}");
                        }
                        crate::Look::Orbit => {
                            // Density never changes the disk nor its icons.
                            near(picker.get_wanted_height(), crate::orbit::DISK + 52.0, &what);
                            near(picker.get_wanted_width(), crate::orbit::DISK, &what);
                            near(picker.get_drawn_icon_side(), 38.0, &what);
                            assert!(!picker.get_grouped(), "{what}");
                        }
                        crate::Look::Bear => {
                            let lines = cards.div_ceil(3).clamp(1, 4) as f32;
                            let pitch = card + 6.0 + if picker.get_grouped() { 34.0 } else { 0.0 };
                            near(
                                picker.get_wanted_height(),
                                104.0 + 1.0 + lines * pitch + 10.0 + 1.0 + 74.0,
                                &what,
                            );
                            sheet_widths.push((
                                picker.get_wanted_width(),
                                500.0,
                                560.0,
                                what.clone(),
                            ));
                            near(picker.get_drawn_icon_side(), 32.0, &what);
                        }
                        crate::Look::Tiles => {
                            let body = tiles_body(zoom, card, cards, picker.get_grouped());
                            near(
                                picker.get_wanted_height(),
                                104.0 + 1.0 + body + 1.0 + 74.0,
                                &what,
                            );
                            sheet_widths.push((
                                picker.get_wanted_width(),
                                500.0,
                                560.0,
                                what.clone(),
                            ));
                            near(picker.get_drawn_icon_side(), 40.0, &what);
                        }
                        crate::Look::Compact => {
                            near(picker.get_wanted_height(), 186.0, &what);
                            let width = match rows.len() {
                                2 => 321.0,
                                8 => 508.0,
                                _ => 1132.0,
                            };
                            near(picker.get_wanted_width(), width, &what);
                            near(picker.get_drawn_icon_side(), 32.0, &what);
                            assert!(!picker.get_grouped(), "{what}");
                        }
                    }
                }
            }
        }
    }
    for (width, least, most, what) in sheet_widths {
        if !(least..=most).contains(&width) {
            off.push(format!("{what}: width {width} is not in {least}..={most}"));
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

fn icon_of(density: Density) -> f32 {
    crate::measure::stands(density).1
}

/// Which looks draw their rows in cards of a browser with its profiles inside, and which keep
/// one row per profile whatever the setting says.
#[test]
fn only_the_looks_with_cards_group_the_profiles() {
    let some = catalogue(6);
    for look in LOOKS {
        let picker = measured(look, Density::Normal, true, &some);
        let groups = matches!(
            look,
            crate::Look::List | crate::Look::Text | crate::Look::Bear | crate::Look::Tiles
        );
        assert_eq!(picker.get_grouped(), groups, "{look:?}");
        let apart = measured(look, Density::Normal, false, &some);
        assert!(!apart.get_grouped(), "{look:?} apart");
    }
}
