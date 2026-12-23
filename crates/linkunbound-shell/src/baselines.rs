//! The picker's measures and rows as they stand today, so the per-system refactor can be
//! checked against them.

use crate::{Listed, destinations, dress};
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

/// The height of one tile written out: the icon from the top, the name, the profile line and the
/// foot, all times the zoom where the text is.
fn tile_face(zoom: f32, card: f32) -> f32 {
    16.0 * card / 52.0 + 40.0 + 8.0 + (13.0 + 12.0) * zoom * 1.4 + 9.0
}

/// The body of the Tiles sheet written out: as many columns as places up to four, one to three
/// lines on screen, each a tile and a gap tall and a badges room more when it is one of the
/// `tall` lines, and ten for the margins.
pub(crate) fn tiles_body(zoom: f32, card: f32, places: usize, tall: usize) -> f32 {
    let lines = places.div_ceil(places.clamp(1, 4)).clamp(1, 3) as f32;
    lines * (tile_face(zoom, card) + 6.0) + tall as f32 * 33.0 + 10.0
}

fn near(got: f32, want: f32, what: &str) {
    assert!((got - want).abs() < 0.05, "{what}: {got} is not {want}");
}

/// The sheet is as tall as its header, a hairline, its body, a hairline and the footer: the
/// header is 56 for Classic and Tiles and 104 for Tabear, the footer 74, all times the grow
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
            56.0 * grow + 1.0 + tiles_body(zoom, card, 5, 0) + 1.0 + 74.0 * grow,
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
                    let tall_places: Vec<bool> = if together {
                        (0..cards).map(|n| n % 3 == 0).collect()
                    } else {
                        Vec::new()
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
                                56.0 + 1.0 + rows.len().min(9) as f32 * row + 11.0 + 1.0 + 104.0;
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
                            let tall = tall_shown(&tall_places, 3, 4) as f32;
                            near(
                                picker.get_wanted_height(),
                                104.0
                                    + 1.0
                                    + lines * (card + 6.0)
                                    + tall * 34.0
                                    + 10.0
                                    + 1.0
                                    + 74.0,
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
                            let tall = tall_shown(&tall_places, cards.clamp(1, 4), 3);
                            let body = tiles_body(zoom, card, cards, tall);
                            near(
                                picker.get_wanted_height(),
                                56.0 + 1.0 + body + 1.0 + 74.0,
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
                            near(picker.get_wanted_height(), 192.0, &what);
                            let icons = match rows.len() {
                                2 => 380.0,
                                8 => 508.0,
                                _ => 1132.0,
                            };
                            sheet_widths.push((
                                picker.get_wanted_width(),
                                icons,
                                f32::max(icons, 560.0),
                                what.clone(),
                            ));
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

/// How many of the first `most` lines of `columns` places hold one with profiles beside it.
fn tall_shown(tall_places: &[bool], columns: usize, most: usize) -> usize {
    tall_places
        .chunks(columns)
        .take(most)
        .filter(|line| line.contains(&true))
        .count()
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

/// The browsers of each fixture as the number of profiles each has, in order.
const FIXTURES: [(&str, &[usize]); 7] = [
    ("no browser has profiles", &[0, 0, 0, 0, 0]),
    ("only the first of five has profiles", &[3, 0, 0, 0, 0]),
    ("only two browsers", &[2, 0]),
    ("the top three have profiles", &[2, 2, 2, 0, 0, 0]),
    ("the bottom three have profiles", &[0, 0, 0, 2, 2, 2]),
    ("many profiles in one", &[6, 4, 0]),
    ("a profile in the middle of a line", &[0, 2, 0, 0]),
];

const FIXTURE_LOOKS: [crate::Look; 6] = [
    crate::Look::Bear,
    crate::Look::List,
    crate::Look::Tiles,
    crate::Look::Compact,
    crate::Look::Keys,
    crate::Look::Text,
];

fn fixture(profiles: &[usize]) -> Vec<Listed> {
    let all: Vec<Browser> = profiles
        .iter()
        .enumerate()
        .map(|(at, &count)| {
            let names: Vec<String> = (0..count).map(|n| format!("p{n}")).collect();
            let names: Vec<&str> = names.iter().map(String::as_str).collect();
            browser(&format!("b{at}"), &names, true)
        })
        .collect();
    destinations(&all)
}

/// Whether each place of a fixture has profiles beside it, gathered, or none apart.
fn tall_places(profiles: &[usize], together: bool) -> Vec<bool> {
    if together {
        profiles.iter().map(|&count| count > 1).collect()
    } else {
        Vec::new()
    }
}

/// The sheet of every fixture in every look and density, gathered and apart: its body follows
/// the lines it really has, and only those holding a card with profiles are taller.
#[test]
fn every_fixture_measures_the_lines_it_has_in_every_look_and_density() {
    let mut off: Vec<String> = Vec::new();
    for (name, profiles) in FIXTURES {
        let rows = fixture(profiles);
        for look in FIXTURE_LOOKS {
            for density in DENSITIES {
                let (row, _, card) = crate::measure::stands(density);
                for grouped in [false, true] {
                    let picker = measured(look, density, grouped, &rows);
                    let what = format!("{name}, {look:?}, {density:?}, grouped {grouped}");
                    let together = grouped
                        && profiles.len() > 1
                        && !matches!(look, crate::Look::Keys | crate::Look::Compact);
                    assert_eq!(picker.get_grouped(), together, "{what}");
                    let places = if together { profiles.len() } else { rows.len() };
                    assert_eq!(picker.get_places() as usize, places, "{what}");
                    let tall = tall_places(profiles, together);
                    let (header, body, least) = match look {
                        crate::Look::Bear => {
                            let lines = places.div_ceil(3).clamp(1, 4) as f32;
                            let tall = tall_shown(&tall, 3, 4) as f32;
                            (104.0, lines * (card + 6.0) + tall * 34.0 + 10.0, 500.0)
                        }
                        crate::Look::Tiles => {
                            let tall = tall_shown(&tall, places.clamp(1, 4), 3);
                            (56.0, tiles_body(1.0, card, places, tall), 500.0)
                        }
                        crate::Look::Keys => {
                            (56.0, rows.len().min(9) as f32 * row + 11.0 + 30.0, 380.0)
                        }
                        crate::Look::Compact => (56.0, 192.0 - 56.0 - 2.0 - 74.0, 0.0),
                        _ => (56.0, places.min(9) as f32 * row + 11.0, 380.0),
                    };
                    let wanted = header + 1.0 + body + 1.0 + 74.0;
                    if (picker.get_wanted_height() - wanted).abs() >= 0.05 {
                        off.push(format!(
                            "{what}: {} is not {wanted}",
                            picker.get_wanted_height()
                        ));
                    }
                    let width = picker.get_wanted_width();
                    let most = if least >= 500.0 { 640.0 } else { 560.0 };
                    if least > 0.0 && !(least..=most).contains(&width) {
                        off.push(format!("{what}: width {width} is not in {least}..={most}"));
                    }
                }
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// Where each drawn cell stands, as x, y, width and height, those with no size left out.
fn drawn(picker: &crate::Picker, id: &str) -> Vec<(f32, f32, f32, f32)> {
    i_slint_backend_testing::ElementHandle::find_by_element_id(picker, id)
        .filter_map(|cell| {
            let (at, size) = (cell.absolute_position(), cell.size());
            (size.width > 0.0 && size.height > 0.0).then_some((at.x, at.y, size.width, size.height))
        })
        .collect()
}

/// Every line of cards up to the last holds cells, every one but the last as many as there are
/// columns, and the cells of a line share a height that is the tall one only where a card of
/// that line has profiles beside it.
#[test]
fn no_line_and_no_column_of_cards_or_tiles_is_left_empty() {
    let mut off: Vec<String> = Vec::new();
    for (name, profiles) in FIXTURES {
        let rows = fixture(profiles);
        for look in [crate::Look::Bear, crate::Look::Tiles] {
            for density in DENSITIES {
                let (_, _, card) = crate::measure::stands(density);
                for grouped in [false, true] {
                    let picker = measured(look, density, grouped, &rows);
                    let what = format!("{name}, {look:?}, {density:?}, grouped {grouped}");
                    picker.window().set_size(slint::LogicalSize::new(
                        picker.get_wanted_width(),
                        picker.get_wanted_height(),
                    ));
                    let together = picker.get_grouped();
                    let places = if together { profiles.len() } else { rows.len() };
                    let (id, columns, short, extra) = if look == crate::Look::Bear {
                        ("CardsLook::cell", 3, card + 6.0, 34.0)
                    } else {
                        (
                            "TilesLook::place",
                            places.clamp(1, 4),
                            tile_face(1.0, card) + 6.0,
                            33.0,
                        )
                    };
                    let tall = tall_places(profiles, together);
                    let mut cells = drawn(&picker, id);
                    cells.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
                    let mut lines: Vec<Vec<(f32, f32, f32, f32)>> = Vec::new();
                    for cell in cells {
                        match lines.last_mut() {
                            Some(line) if (line[0].1 - cell.1).abs() < 0.5 => line.push(cell),
                            _ => lines.push(vec![cell]),
                        }
                    }
                    if lines.len() != places.div_ceil(columns) {
                        off.push(format!("{what}: {} lines for {places} places", lines.len()));
                        continue;
                    }
                    for (at, line) in lines.iter().enumerate() {
                        let want = if at + 1 == lines.len() {
                            places - at * columns
                        } else {
                            columns
                        };
                        if line.len() != want {
                            off.push(format!("{what}: line {at} holds {} of {want}", line.len()));
                        }
                        let holds = tall
                            .chunks(columns)
                            .nth(at)
                            .is_some_and(|l| l.contains(&true));
                        let height = short + if holds { extra } else { 0.0 };
                        if line.iter().any(|cell| (cell.3 - height).abs() >= 0.05) {
                            let found: Vec<f32> = line.iter().map(|cell| cell.3).collect();
                            off.push(format!("{what}: line {at} is {found:?}, not {height}"));
                        }
                        if let Some(next) = lines.get(at + 1)
                            && (next[0].1 - (line[0].1 + line[0].3)).abs() >= 1.0
                        {
                            off.push(format!(
                                "{what}: a gap under line {at}: {} vs {}",
                                next[0].1,
                                line[0].1 + line[0].3
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(off.is_empty(), "{off:#?}");
}

/// A browser with more profiles than its card has chips for says «+N» on it, only when gathered.
#[test]
fn a_card_or_tile_with_many_profiles_draws_a_plus_badge_only_when_gathered() {
    let rows = fixture(&[6, 4, 0]);
    for (look, id) in [
        (crate::Look::Bear, "CardsLook::plus"),
        (crate::Look::Tiles, "Tile::plus"),
    ] {
        for density in DENSITIES {
            let said = |grouped| {
                let picker = measured(look, density, grouped, &rows);
                i_slint_backend_testing::ElementHandle::find_by_element_id(&picker, id)
                    .filter_map(|badge| badge.accessible_label())
                    .filter(|label| label.starts_with('+'))
                    .count()
            };
            assert!(said(true) >= 1, "{look:?}, {density:?}");
            assert_eq!(said(false), 0, "{look:?}, {density:?} apart");
        }
    }
}

/// A picker worn at a text size and density, with the strings of a language, drawn at its wanted size.
fn worn(
    look: crate::Look,
    size: TextSize,
    density: Density,
    strings: &Strings,
    rows: &[Listed],
) -> crate::Picker {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(headless);
    let window = crate::Picker::new().expect("a window");
    crate::measure::wear(&window, size, density, false);
    window.set_look(look);
    window.set_halo(0.0);
    window.set_group_profiles(true);
    dress(&window, strings, "https://a.test/x", None, rows);
    window.window().set_size(slint::LogicalSize::new(
        window.get_wanted_width(),
        window.get_wanted_height(),
    ));
    window
}

const SIZES: [TextSize; 3] = [TextSize::Small, TextSize::Normal, TextSize::Large];

fn spanish() -> Strings {
    Language::of_code("es").expect("es is embedded").strings()
}

/// Browsers with long names and several profiles.
fn long_names() -> Vec<Listed> {
    let all = [
        browser(
            "Google Chrome",
            &[
                "Personal account",
                "Work at the office",
                "Side projects",
                "University",
                "Family",
            ],
            true,
        ),
        browser(
            "Firefox Developer Edition",
            &["Default release", "Testing"],
            true,
        ),
        browser("Chromium", &[], true),
        browser("Brave Browser", &["Only one"], true),
    ];
    destinations(&all)
}

/// The labels of the «+N» texts drawn, as the numbers they say.
fn plus_said(picker: &crate::Picker, id: &str) -> Vec<usize> {
    i_slint_backend_testing::ElementHandle::find_by_element_id(picker, id)
        .filter_map(|text| text.accessible_label())
        .filter_map(|label| label.strip_prefix('+')?.parse().ok())
        .collect()
}

/// Notes each piece that ends past the right edge of the container it starts in.
fn past_edge(
    what: &str,
    pieces: &[(f32, f32, f32, f32)],
    containers: &[(f32, f32, f32, f32)],
    off: &mut Vec<String>,
) {
    for piece in pieces {
        let holder = containers.iter().find(|c| {
            piece.0 >= c.0 - 0.5
                && piece.0 < c.0 + c.2
                && piece.1 + piece.3 / 2.0 >= c.1
                && piece.1 + piece.3 / 2.0 <= c.1 + c.3
        });
        match holder {
            Some(c) if piece.0 + piece.2 > c.0 + c.2 + 0.5 => off.push(format!(
                "{what}: a piece ends at {} past its container's {}",
                piece.0 + piece.2,
                c.0 + c.2
            )),
            None => off.push(format!("{what}: a piece at {piece:?} has no container")),
            _ => {}
        }
    }
}

/// No chip, word or «+N» box crosses its container's right edge, in two languages, at every density and size.
#[test]
fn no_chip_word_or_plus_box_crosses_the_right_edge_of_what_holds_it() {
    let rows = long_names();
    let mut off: Vec<String> = Vec::new();
    let mut seen = [0_usize; 3];
    for (language, strings) in [("en", english()), ("es", spanish())] {
        for look in [crate::Look::Text, crate::Look::Bear, crate::Look::Tiles] {
            for density in DENSITIES {
                for size in SIZES {
                    let picker = worn(look, size, density, &strings, &rows);
                    let what = format!("{language}, {look:?}, {density:?}, {size:?}");
                    match look {
                        crate::Look::Text => {
                            let narrow = 380.0 * size.zoom();
                            for width in [picker.get_wanted_width(), narrow] {
                                let height = picker.get_wanted_height();
                                picker
                                    .window()
                                    .set_size(slint::LogicalSize::new(width, height));
                                let lines = drawn(&picker, "TextLook::line-box");
                                assert!(!lines.is_empty(), "{what}: no line drawn");
                                let right = lines.iter().map(|l| l.0 + l.2).fold(0.0, f32::max);
                                for (at, id) in [
                                    "TextLook::word",
                                    "TextLook::kept-box",
                                    "TextLook::spread-word",
                                ]
                                .into_iter()
                                .enumerate()
                                {
                                    for piece in drawn(&picker, id) {
                                        seen[at.min(1)] += 1;
                                        if piece.0 + piece.2 > right + 0.5 {
                                            off.push(format!(
                                                "{what} at {width}: {id} ends at {} past {right}",
                                                piece.0 + piece.2
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                        crate::Look::Bear | crate::Look::Tiles => {
                            let (holders, chips, boxes) = if look == crate::Look::Bear {
                                ("CardsLook::cell", "CardsLook::chip", "CardsLook::more-box")
                            } else {
                                ("TilesLook::place", "Tile::chip", "Tile::more-box")
                            };
                            let gap = 6.0;
                            let cells: Vec<_> = drawn(&picker, holders)
                                .into_iter()
                                .map(|c| (c.0, c.1, c.2 - gap, c.3))
                                .collect();
                            assert!(!cells.is_empty(), "{what}: nothing drawn");
                            let (chips, boxes) = (drawn(&picker, chips), drawn(&picker, boxes));
                            seen[2] += chips.len() + boxes.len();
                            past_edge(&what, &chips, &cells, &mut off);
                            past_edge(&what, &boxes, &cells, &mut off);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
    assert!(
        seen.iter().all(|&n| n > 0),
        "something was never drawn: {seen:?}"
    );
    assert!(off.is_empty(), "{off:#?}");
}

/// Long names widen the Tabear and Tiles sheets past what short ones need, and never past 640.
#[test]
fn long_names_widen_the_tabear_and_tiles_sheets_up_to_the_cap() {
    let long = destinations(&[
        browser("Google Chrome Canary Edition", &[], true),
        browser("Firefox Developer Edition", &[], true),
        browser("Microsoft Edge Beta Channel", &[], true),
    ]);
    let short = destinations(&[browser("A", &[], true), browser("B", &[], true)]);
    for look in [crate::Look::Bear, crate::Look::Tiles] {
        for density in DENSITIES {
            let plain = worn(look, TextSize::Normal, density, &english(), &short);
            let narrow = plain.get_wanted_width();
            assert!((500.0..=560.0).contains(&narrow), "{look:?}: {narrow}");
            let wide = worn(look, TextSize::Normal, density, &english(), &long);
            let width = wide.get_wanted_width();
            assert!(
                width > narrow && width <= 640.0 + 0.05,
                "{look:?}, {density:?}: {width} against {narrow}"
            );
        }
    }
}

/// How many chips and which «+N» a browser with this many other profiles shows.
fn chips_and_plus(look: crate::Look, others: usize) -> (usize, Vec<usize>) {
    let names: Vec<String> = (0..=others).map(|n| format!("p{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let rows = destinations(&[
        browser("Chromium", &names, true),
        browser("x", &[], true),
        browser("y", &[], true),
    ]);
    let picker = worn(look, TextSize::Normal, Density::Normal, &english(), &rows);
    let (chips, plus) = if look == crate::Look::Bear {
        ("CardsLook::chip", "CardsLook::plus")
    } else {
        ("Tile::chip", "Tile::plus")
    };
    (drawn(&picker, chips).len(), plus_said(&picker, plus))
}

/// Two others show two chips, three show three where they fit, five show two and «+3».
#[test]
fn a_card_shows_two_or_three_chips_and_otherwise_two_and_the_rest() {
    for look in [crate::Look::Bear, crate::Look::Tiles] {
        assert_eq!(chips_and_plus(look, 2), (2, vec![]), "{look:?} with 2");
        assert_eq!(chips_and_plus(look, 5), (2, vec![3]), "{look:?} with 5");
    }
    assert_eq!(chips_and_plus(crate::Look::Bear, 3), (3, vec![]));
    assert_eq!(chips_and_plus(crate::Look::Tiles, 3), (3, vec![]));
}

/// Four columns at the floor: a tile with `others` other profiles, drawn and measured.
fn four_tiles(others: usize) -> crate::Picker {
    let names: Vec<String> = (0..=others).map(|n| format!("p{n}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let mut all = vec![browser("Chromium", &names, true)];
    all.extend(["x", "y", "z"].map(|n| browser(n, &[], true)));
    worn(
        crate::Look::Tiles,
        TextSize::Normal,
        Density::Normal,
        &english(),
        &destinations(&all),
    )
}

/// With four tiles in four columns at the floor, three other profiles are three avatars.
#[test]
fn tiles_in_four_columns_show_three_avatars_for_three_other_profiles() {
    let picker = four_tiles(3);
    let width = picker.get_wanted_width();
    assert!((500.0..=560.0).contains(&width), "{width}");
    assert_eq!(drawn(&picker, "Tile::chip").len(), 3);
    assert!(plus_said(&picker, "Tile::plus").is_empty());
}

/// Five other profiles are two avatars and «+3», all inside their tile.
#[test]
fn tiles_in_four_columns_show_two_avatars_and_plus_three_for_five_others() {
    let picker = four_tiles(5);
    assert_eq!(drawn(&picker, "Tile::chip").len(), 2);
    assert_eq!(plus_said(&picker, "Tile::plus"), vec![3]);
    assert_eq!(drawn(&picker, "Tile::more-box").len(), 1);
}

/// Avatars and the «+N» box stay inside the tile that holds them.
#[test]
fn tile_avatars_stay_inside_their_tile() {
    for others in [1, 3, 5] {
        let picker = four_tiles(others);
        let tiles: Vec<_> =
            i_slint_backend_testing::ElementHandle::find_by_element_type_name(&picker, "Tile")
                .map(|tile| (tile.absolute_position(), tile.size()))
                .collect();
        assert_eq!(tiles.len(), 4, "{others}");
        for (x, y, w, h) in drawn(&picker, "Tile::chip")
            .into_iter()
            .chain(drawn(&picker, "Tile::more-box"))
        {
            assert!(
                tiles.iter().any(|(at, size)| x >= at.x
                    && y >= at.y
                    && x + w <= at.x + size.width
                    && y + h <= at.y + size.height),
                "{others}: {x} {y} {w} {h} in {tiles:?}"
            );
        }
    }
}

/// The key in the corner of the first tile.
fn corner_key(picker: &crate::Picker) -> String {
    let (x, y, w, h) = drawn(picker, "Tile::corner")[0];
    i_slint_backend_testing::ElementHandle::find_by_element_type_name(picker, "Text")
        .filter(|text| {
            let at = text.absolute_position();
            at.x >= x && at.x < x + w && at.y >= y && at.y < y + h
        })
        .find_map(|text| text.accessible_label())
        .unwrap_or_default()
        .into()
}

/// A profile chosen among the avatars says its name and its key where the tile says its own.
#[test]
fn a_tile_says_the_key_of_the_profile_chosen_in_its_corner() {
    let picker = four_tiles(3);
    picker.set_chosen_at(0);
    assert_eq!(corner_key(&picker), "1");
    picker.set_chosen_at(2);
    assert_eq!(corner_key(&picker), "3");
    assert!(
        i_slint_backend_testing::ElementHandle::find_by_element_type_name(&picker, "Text")
            .filter_map(|text| text.accessible_label())
            .any(|label| label == "p2"),
        "the line under the name says the chosen profile"
    );
    picker.set_chosen_at(4);
    assert_eq!(corner_key(&picker), "1", "another tile is chosen");
}

/// Pointing at a tile avatar chooses it, and leaving it for no other destination changes nothing:
/// Enter still opens the last one pointed at.
#[test]
fn a_tile_avatar_pointed_at_stays_chosen() {
    use slint::platform::WindowEvent;
    let picker = four_tiles(3);
    let (x, y, w, h) = drawn(&picker, "Tile::chip")[1];
    for step in [0.0, 2.0] {
        let over = slint::LogicalPosition::new(x + w / 2.0 + step, y + h / 2.0);
        picker
            .window()
            .dispatch_event(WindowEvent::PointerMoved { position: over });
    }
    assert_eq!(corner_key(&picker), "3");
    picker.window().dispatch_event(WindowEvent::PointerMoved {
        position: slint::LogicalPosition::new(1.0, 1.0),
    });
    assert_eq!(corner_key(&picker), "3");
}

/// Four other profiles show two words and «+2», inside the line at the narrowest sheet.
#[test]
fn a_text_line_with_four_profiles_shows_two_words_and_plus_two_inside_the_sheet() {
    let rows = destinations(&[
        browser("Chromium", &["a", "b", "c", "d", "e"], true),
        browser("x", &[], true),
    ]);
    let picker = worn(
        crate::Look::Text,
        TextSize::Normal,
        Density::Normal,
        &english(),
        &rows,
    );
    picker
        .window()
        .set_size(slint::LogicalSize::new(380.0, picker.get_wanted_height()));
    assert_eq!(drawn(&picker, "TextLook::word").len(), 2);
    assert_eq!(plus_said(&picker, "TextLook::more"), vec![2]);
    let line = drawn(&picker, "TextLook::line-box")[0];
    for id in ["TextLook::word", "TextLook::kept-box"] {
        for piece in drawn(&picker, id) {
            assert!(
                piece.0 + piece.2 <= line.0 + line.2 + 0.5,
                "{id}: {piece:?} past {line:?}"
            );
        }
    }
}
