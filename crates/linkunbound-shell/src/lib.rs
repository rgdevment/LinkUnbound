//! The resident half: the picker and the notice, drawn without a browser.

slint::include_modules!();

mod address;
pub mod apps_seen;
pub mod font;
mod groups;
pub mod handed;
pub mod hotkey;
pub mod leave;
pub mod measure;
pub mod opener;
pub mod orbit;
pub mod place;
pub mod platform;
mod reach;
mod row;
mod sentence;
pub mod settings_start;
pub mod shortcut;
pub mod single;
mod steps;
pub mod tray;
pub mod units;
pub mod waking;
pub mod window_events;

use std::rc::Rc;

pub use groups::{Lines, Spot, browsers, grouped, next_row, places, spots, steer};
pub use orbit::drawn_look;
pub use reach::{IN_THE_ROW, Reaches, Said, in_the_row, next_live, reaches};
pub use row::{Listed, destinations, short_name};
pub use steps::{at_the_top, edge_row, next_open_row};

use linkunbound_core::update::{Looked, Progress, ShopSaid, how_it_installs};
use linkunbound_core::{Strings, host_of, local_file_parts, looks_unresolved, site_of};

/// Both windows read the same palette, so the choice is applied once per window
/// rather than threaded through every component that draws.
pub fn paint(picker: &Picker, notice: &Notice, light: bool) {
    picker.global::<Palette>().set_light(light);
    notice.global::<Palette>().set_light(light);
}

/// What this copy is, for the update strip to compare against what settings found.
pub const HERE: &str = env!("CARGO_PKG_VERSION");

pub const INSTALLS_UNATTENDED: bool = <platform::Current as platform::Arrival>::INSTALLS_UNATTENDED;

pub const CORNER: f64 = 14.0;
pub const CLASSIC_CORNER: f64 = 10.0;

/// The sheet draws its own shadow where the system draws none for a frameless window.
pub const HALO: f32 = <platform::Current as platform::Placing>::HALO;

/// Logical side the list draws the icon at; the resident asks for it in screen pixels.
pub const ICON_SIDE: u32 = 24;

/// The strip atop the picker, worded. `None` is no strip: the copy is current, the offer was
/// put away for this session, or nothing is under way.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Strip {
    pub stage: &'static str,
    pub line: String,
    pub detail: String,
    pub button: String,
    pub far: i32,
}

/// Whether the resident may take the found version itself, or has to send the person to the
/// window: the Store's installer wants a window, a copy on a disk image cannot replace itself,
/// and a file from before the route was recorded says nothing either way — so nothing.
#[must_use]
pub fn takes_it_here(looked: &Looked) -> bool {
    !matches!(
        (looked.found_route.as_deref(), looked.found_installs),
        (None, _) | (Some("store"), _) | (_, Some(false))
    )
}

/// An install under way outranks the offer it came from; the offer stands until pressed or put
/// away; a copy that cannot take the update here is offered the door to settings instead.
#[must_use]
pub fn strip_for(
    words: &Strings,
    looked: &Looked,
    under_way: Option<&Progress>,
    here: &str,
    put_away: Option<&str>,
) -> Option<Strip> {
    let found = looked.found_version.as_deref()?;
    if !linkunbound_core::update::worth_offering(found, here, looked.candidates) {
        return None;
    }
    let here = takes_it_here(looked);
    let how = match (looked.found_route.as_deref(), looked.found_in_the_shop) {
        (Some("store"), Some(ShopSaid::Offered)) => words.update_store,
        (Some("store"), Some(ShopSaid::Landed)) => words.update_store_landed,
        (Some("store"), _) => words.update_store_coming,
        _ if here => how_it_installs(words, INSTALLS_UNATTENDED),
        _ => words.update_open_settings,
    };

    if let Some(progress) = under_way.filter(|one| one.version == found) {
        let far = i32::try_from(progress.far.min(100)).unwrap_or(0);
        return match progress.stage.as_str() {
            "starting" => Some(Strip {
                stage: "starting",
                line: words.update_starting.to_owned(),
                detail: String::new(),
                button: String::new(),
                far: 0,
            }),
            "getting" => Some(Strip {
                stage: "getting",
                line: format!("{} {far} %", words.update_getting(found)),
                detail: String::new(),
                button: String::new(),
                far,
            }),
            "installing" => Some(Strip {
                stage: "installing",
                line: words.update_installing(found),
                detail: words.update_restart.to_owned(),
                button: String::new(),
                far: 0,
            }),
            "failed" => Some(Strip {
                stage: "failed",
                line: words.update_failed.to_owned(),
                detail: how.to_owned(),
                button: words.update_again.to_owned(),
                far: 0,
            }),
            _ => None,
        };
    }

    if put_away == Some(found) {
        return None;
    }
    Some(Strip {
        stage: "offer",
        line: words.update_ready(found),
        detail: how.to_owned(),
        button: if here {
            words.update_take.to_owned()
        } else {
            words.update_open.to_owned()
        },
        far: 0,
    })
}

pub fn show_strip(window: &Picker, strip: Option<&Strip>) {
    match strip {
        Some(strip) => {
            window.set_update_stage(strip.stage.into());
            window.set_update_line(strip.line.clone().into());
            window.set_update_detail(strip.detail.clone().into());
            window.set_update_button(strip.button.clone().into());
            window.set_update_far(strip.far);
        }
        None => {
            window.set_update_stage(slint::SharedString::new());
            window.set_update_line(slint::SharedString::new());
            window.set_update_detail(slint::SharedString::new());
            window.set_update_button(slint::SharedString::new());
            window.set_update_far(0);
        }
    }
}

#[must_use]
pub fn split(url: &str) -> (String, String) {
    if let Some(parts) = local_file_parts(url) {
        return parts;
    }
    let Some(rest) = url.split_once("://").map(|(_, r)| r) else {
        return (url.to_owned(), String::new());
    };
    // `\\` too: a browser reads it as a separator, so `evil.test\\@good.test` opens evil.test.
    match rest.find(['/', '\\', '?', '#']) {
        Some(at) if rest[at..] != *"/" => (rest[..at].to_owned(), rest[at..].to_owned()),
        _ => (rest.trim_end_matches('/').to_owned(), String::new()),
    }
}

/// The key each row of the picker shows.
#[must_use]
pub fn keys_for(rows: &[Listed]) -> Vec<Option<char>> {
    linkunbound_core::assigned_keys(rows.iter().map(|row| row.key))
}

/// The row a key opens, if one shows it: the digit under the key the host read, or a letter unless
/// a modifier makes it a shortcut.
#[must_use]
pub fn row_typed(
    shown: &[slint::SharedString],
    typed: &str,
    chorded: bool,
    digit_behind: impl Fn(char) -> Option<u32>,
) -> Option<i32> {
    let typed = typed.chars().next()?;
    let wanted = digit_behind(typed)
        .and_then(|digit| char::from_digit(digit, 10))
        .or_else(|| {
            linkunbound_core::usable_key(typed).filter(|k| !chorded && k.is_ascii_uppercase())
        })?;
    let at = shown.iter().position(|key| key.chars().eq([wanted]))?;
    i32::try_from(at).ok()
}

fn image_for(path: Option<&str>) -> slint::Image {
    path.and_then(|p| slint::Image::load_from_path(std::path::Path::new(p)).ok())
        .unwrap_or_default()
}

fn color_of(hex: &str) -> slint::Color {
    let digits = hex.trim().trim_start_matches('#');
    match u32::from_str_radix(digits, 16) {
        Ok(rgb) if digits.len() == 6 => slint::Color::from_argb_encoded(0xff00_0000 | rgb),
        _ => slint::Color::default(),
    }
}

#[must_use]
pub fn draws_icons(look: Look) -> bool {
    look != Look::Text
}

/// The rows alone, leaving what the person already chose in the picker as it is.
pub fn show_rows(window: &Picker, rows: &[Listed]) {
    orbit::show(window, rows);
    let keys = keys_for(rows);
    let look = window.get_look();
    let together = grouped(rows, look, window.get_group_profiles());
    let spots = spots(rows, together);
    let lines = Lines::of(&spots, look);
    let listed: Vec<Destination> = rows
        .iter()
        .zip(keys)
        .zip(&spots)
        .map(|((row, key), spot)| Destination {
            key: key.map(String::from).unwrap_or_default().into(),
            name: row.name.clone().into(),
            short: row.shown_name().into(),
            profile: row.profile.clone().into(),
            title: row.title().into(),
            under: row.under().into(),
            initial: row.initial.clone().into(),
            color: color_of(&row.color),
            picture: image_for(row.picture.as_deref()),
            first: row.first_of_group,
            siblings: i32::try_from(row.siblings).unwrap_or(i32::MAX),
            only_browser: row.only_browser,
            icon: image_for(row.icon.as_deref()),
            can_private: row.can_private,
            card: i32::try_from(spot.card).unwrap_or(i32::MAX),
            slot: i32::try_from(spot.slot).unwrap_or(i32::MAX),
            line_tall: lines.holds_tall(*spot),
            is_app: opener::is_app(&row.browser_id),
        })
        .collect();
    window.set_grouped(together);
    window.set_tall(lines.tall.contains(&true));
    window.set_columns(i32::try_from(lines.columns).unwrap_or(1));
    window.set_lines_shown(i32::try_from(lines.shown).unwrap_or(1));
    window.set_tall_shown(i32::try_from(lines.tall_shown()).unwrap_or(0));
    window.set_places(i32::try_from(places(&spots)).unwrap_or(i32::MAX));
    window.set_card_titles(
        rows.iter()
            .zip(&spots)
            .filter(|(_, spot)| spot.slot == 0)
            .map(|(row, _)| row.title())
            .collect::<Vec<_>>()
            .join("\n")
            .into(),
    );
    window.set_browsers(i32::try_from(browsers(rows)).unwrap_or(i32::MAX));
    window.set_rows(Rc::new(slint::VecModel::from(listed)).into());
}

pub fn dress(window: &Picker, words: &Strings, url: &str, source: Option<&str>, rows: &[Listed]) {
    window.set_icon_side(f32::from(u16::try_from(ICON_SIDE).unwrap_or(24)));
    let (host, trail) = split(url);
    // The header shows the address as written; the reaches judge the host a rule would match,
    // without the port, the user or a closing dot.
    let matched = host_of(url).unwrap_or_else(|| host.clone());
    let site = site_of(&matched);

    let (before, domain, after) = address::around_the_domain(url, &host);
    window.set_host_before(before.into());
    window.set_domain(domain.into());
    window.set_host_after(after.into());
    window.set_host(host.clone().into());
    window.set_trail(trail.into());
    window.set_source_line(
        source
            .map(|from| words.picker_from(from))
            .unwrap_or_default()
            .into(),
    );
    window.set_remember_label(words.picker_remember.into());
    window.set_private_label(words.picker_private.into());
    window.set_private_line(words.picker_private_short.into());
    let said = window.global::<Words>();
    said.set_more_profiles(words.picker_more_profiles.into());
    said.set_shift_key(words.picker_key_shift.into());
    said.set_copy_key(
        if window.get_on_mac() {
            "⌘ C"
        } else {
            "Ctrl C"
        }
        .into(),
    );
    window.set_remember_short(words.picker_remember_short.into());
    window.set_ask(words.picker_ask.into());
    window.set_ask_private(words.picker_ask_private.into());
    window.set_motto(words.picker_motto.into());
    window.set_add(words.picker_add.into());
    window.set_add_more(words.picker_add_more.into());
    // The first destination waits chosen, for Enter alone to open it.
    window.set_chosen_at(if rows.is_empty() { -1 } else { 0 });
    window.set_strip_at(-1);
    window.set_cards_listing(-1);
    window.invoke_forget_the_pointer();
    sentence::follow(window, *words);
    window.set_preview(false);
    window.set_copy_label(words.picker_copy.into());
    window.set_close_label(words.picker_close.into());
    window.set_hint_move(words.picker_hint_move.into());
    window.set_hint_open(words.picker_hint_open.into());
    window.set_hint_private(words.picker_hint_private.into());
    window.set_hint_close(words.picker_hint_close.into());
    window.set_update_later(words.update_later.into());
    window.set_private_on(false);
    // Unheard on Wayland once hidden: a Shift+Tab's Shift let go there would keep the next
    // picker's Shift from opening privately.
    window.set_shift_spent(false);
    // Pinned for a link, not for the day: left set, every later picker opened privately.
    window.set_pinned_private(false);
    window.set_more_open(false);
    window.set_copied(false);
    window.set_reach_index(0);
    let wrapped = looks_unresolved(url);
    window.set_alarming(!wrapped);
    window.set_problem(if wrapped {
        words.wrapper_unresolved.into()
    } else {
        slint::SharedString::new()
    });

    show_rows(window, rows);

    let said = reaches(words, url, &matched, &site, source);
    let all: Vec<Reach> = said
        .into_iter()
        .zip(0..)
        .map(|(one, at)| Reach {
            label: one.label.into(),
            full: one.full.into(),
            keeps: one.keeps,
            dead: one.dead,
            index: at,
            covers: sentence::covers(words, Reaches::at(at), url, &matched, &site, source).into(),
            covers_for_app: sentence::covers_for_app(words, Reaches::at(at), url, source).into(),
        })
        .collect();
    window.set_all_reaches(Rc::new(slint::VecModel::from(all.clone())).into());

    window.set_reach_labels(
        Rc::new(slint::VecModel::from(
            all.iter().map(|one| one.label.clone()).collect::<Vec<_>>(),
        ))
        .into(),
    );
    window.set_in_the_row(
        Rc::new(slint::VecModel::from(
            all.iter()
                .map(|one| in_the_row(one.index))
                .collect::<Vec<_>>(),
        ))
        .into(),
    );
    window.set_reach_more_label(words.reach_more.into());

    // What the row draws, so the window can be measured against the words it will actually show
    // rather than against every reach there is.
    let row: Vec<Reach> = IN_THE_ROW
        .iter()
        .filter_map(|&at| all.iter().find(|one| one.index == at).cloned())
        .collect();
    window.set_reaches_line(
        row.iter()
            .map(|one| one.label.to_string())
            .chain(std::iter::once(words.reach_more.to_owned()))
            .collect::<Vec<_>>()
            .join(" · ")
            .into(),
    );

    let rest: Vec<Reach> = all
        .into_iter()
        .filter(|one| !in_the_row(one.index) && !one.dead)
        .collect();
    // Measured with the dead ones, so the sheet keeps its width; drawn without them.
    let row: Vec<Reach> = row.into_iter().filter(|one| !one.dead).collect();
    window.set_reaches(Rc::new(slint::VecModel::from(row)).into());
    window.set_reaches_more(Rc::new(slint::VecModel::from(rest)).into());
}

#[cfg(test)]
mod baselines;
#[cfg(test)]
mod foot;
#[cfg(test)]
mod keyboard;
#[cfg(test)]
mod read_aloud;

#[cfg(test)]
mod tests {
    use super::ShopSaid;
    use super::dress;
    use super::{Listed, Palette, Reaches, image_for, in_the_row, paint, reaches, split};
    use linkunbound_core::{Language, Scope, Strings, looks_unresolved};
    use slint::ComponentHandle;
    use std::sync::LazyLock;

    static SPOKEN: LazyLock<Strings> =
        LazyLock::new(|| Language::of_code("es").expect("es is embedded").strings());

    fn english() -> Strings {
        Language::of_code("en").expect("en is embedded").strings()
    }

    const PLAIN: &str = "https://github.com/a";

    fn dressed() -> Vec<Listed> {
        vec![
            Listed {
                browser_id: "firefox".to_owned(),
                profile_id: None,
                name: "Mozilla Firefox".to_owned(),
                profile: String::new(),
                icon: None,
                can_private: true,
                key: None,
                ..Default::default()
            },
            Listed {
                browser_id: "chrome".to_owned(),
                profile_id: Some("Default".to_owned()),
                name: "Google Chrome".to_owned(),
                profile: "Personal".to_owned(),
                icon: None,
                can_private: false,
                key: None,
                ..Default::default()
            },
        ]
    }

    /// The reaches used to grow the window: five labels needed more room than the rows do, and
    /// the fifth carries an app name no fixed width can be drawn for. Two live in the row now and
    /// the rest behind «More», so the window is the same size whatever the link or its origin.
    #[test]
    fn the_window_is_the_same_width_whatever_the_link_came_from() {
        headless();
        let window = crate::Picker::new().expect("a window");
        let words = *SPOKEN;
        let rows = dressed();
        window.set_look(crate::Look::List);

        dress(&window, &words, "https://docs.google.com/a", None, &rows);
        let alone = window.get_wanted_width();
        assert!(alone >= 380.0, "{alone}");

        for from in ["ms-teams", "Microsoft Teams Classic"] {
            dress(
                &window,
                &words,
                "https://docs.google.com/a",
                Some(from),
                &rows,
            );
            assert_eq!(
                window.get_wanted_width(),
                alone,
                "«{from}» moved the window's width"
            );
        }
    }

    /// Tiles are as wide as the bear's cards but ask for their own height, four to a line and
    /// three lines at most. The halo is room for the shadow and is counted, since the window is
    /// what gets placed beside the pointer.
    #[test]
    fn tiles_share_the_bear_width_and_count_their_halo() {
        headless();
        let window = crate::Picker::new().expect("a window");
        let words = *SPOKEN;
        let two = dressed();
        let mut eight = two.clone();
        for _ in 0..3 {
            eight.extend(two.iter().cloned());
        }

        for rows in [&two, &eight] {
            dress(
                &window,
                &words,
                "https://docs.google.com/a",
                Some("ms-teams"),
                rows,
            );
            window.set_look(crate::Look::Bear);
            dress(
                &window,
                &words,
                "https://docs.google.com/a",
                Some("ms-teams"),
                rows,
            );
            let bear = (window.get_wanted_width(), window.get_wanted_height());
            assert_eq!(window.get_drawn_icon_side(), 32.0);
            window.set_look(crate::Look::Tiles);
            dress(
                &window,
                &words,
                "https://docs.google.com/a",
                Some("ms-teams"),
                rows,
            );
            let tiles = (window.get_wanted_width(), window.get_wanted_height());
            assert_eq!(tiles.0, bear.0, "{} browsers", rows.len());
            assert!(tiles.0 >= 500.0, "{}", tiles.0);
            assert_eq!(
                window.get_tall_shown(),
                0,
                "no browser here has a second profile"
            );
            let tall = 0;
            let wanted = 56.0
                + 1.0
                + crate::baselines::tiles_body(1.0, 52.0, window.get_places() as usize, tall)
                + 1.0
                + 74.0;
            assert!((tiles.1 - wanted).abs() < 0.05, "{} vs {wanted}", tiles.1);
            assert_eq!(window.get_drawn_icon_side(), 40.0);
        }

        let plain = window.get_wanted_width();
        window.set_halo(18.0);
        assert_eq!(window.get_wanted_width(), plain + 36.0);

        window.set_halo(0.0);
        window.set_look(crate::Look::List);
        assert!(
            window.get_wanted_width() >= 380.0,
            "the list keeps its own floor"
        );
    }

    /// Two browsers with several profiles each pass nine rows easily, and the window used to grow
    /// past the screen while offering keys no digit can press.
    #[test]
    fn the_classic_look_stops_growing_at_nine_rows_and_the_keys_stop_with_it() {
        headless();
        let window = crate::Picker::new().expect("a window");
        window.set_look(crate::Look::List);
        let words = *SPOKEN;
        let two = dressed();
        let mut many: Vec<Listed> = Vec::new();
        for _ in 0..6 {
            many.extend(two.iter().cloned());
        }
        assert_eq!(many.len(), 12);

        dress(&window, &words, "https://docs.google.com/a", None, &two);
        let with_two = window.get_wanted_height();
        let mut nine = many.clone();
        nine.truncate(9);
        dress(&window, &words, "https://docs.google.com/a", None, &nine);
        let with_nine = window.get_wanted_height();
        assert_eq!(with_nine - with_two, 7.0 * 45.0);

        dress(&window, &words, "https://docs.google.com/a", None, &many);
        assert_eq!(window.get_wanted_height(), with_nine, "the rest scroll");
        use slint::Model;
        let rows = window.get_rows();
        assert_eq!(rows.row_data(8).expect("ninth").key, "9");
        assert_eq!(rows.row_data(9).expect("tenth").key, "Q");
        assert_eq!(rows.row_data(11).expect("twelfth").key, "E");
    }

    fn chose(key: Option<char>) -> Listed {
        Listed {
            browser_id: "chrome".to_owned(),
            profile_id: None,
            name: "Chrome".to_owned(),
            profile: String::new(),
            icon: None,
            can_private: true,
            key,
            ..Default::default()
        }
    }

    /// A key chosen in settings is kept, the first row to claim it wins, and the rest take the
    /// defaults nobody holds, in order; past the twenty-seven defaults a row has none.
    #[test]
    fn a_chosen_key_stands_and_the_others_take_what_is_left() {
        use super::keys_for;
        let rows = [
            chose(None),
            chose(Some('1')),
            chose(Some('p')),
            chose(Some('P')),
            chose(Some('0')),
        ];
        assert_eq!(
            keys_for(&rows),
            [Some('2'), Some('1'), Some('P'), Some('3'), Some('4')],
            "a second P and a zero fall back to the defaults"
        );

        let many: Vec<Listed> = (0..28).map(|_| chose(None)).collect();
        let given = keys_for(&many);
        assert_eq!(given[9], Some('Q'));
        assert_eq!(given[26], Some('N'));
        assert_eq!(given[27], None);
    }

    /// A letter opens the row that shows it whether Shift is held or not; a digit is the one the
    /// host read under the key; Alt, Ctrl or Cmd with a letter is a shortcut, with a digit it still
    /// opens.
    #[test]
    fn a_key_opens_the_row_that_shows_it() {
        let shown: Vec<slint::SharedString> = ["2", "1", "P", "Q", ""].map(Into::into).to_vec();
        let digit = |c: char| c.to_digit(10).filter(|d| (1..=9).contains(d));
        let typed = |text: &str, chorded: bool| super::row_typed(&shown, text, chorded, digit);
        assert_eq!(typed("1", false), Some(1));
        assert_eq!(typed("2", true), Some(0), "Ctrl+2 still opens");
        assert_eq!(typed("p", false), Some(2));
        assert_eq!(typed("Q", false), Some(3));
        assert_eq!(typed("q", true), None, "Alt+Q is a shortcut");
        assert_eq!(typed("w", false), None, "no row shows it");
        assert_eq!(typed("é", false), None);
        assert_eq!(typed("", false), None);
    }

    /// The pill says the consequence in full once a reach is chosen: «Todo el sitio» in a menu is
    /// an option, «Recordar todo el sitio» on its own says what the click is about to do.
    #[test]
    fn the_pill_says_what_the_chosen_reach_will_do() {
        headless();
        let window = crate::Picker::new().expect("a window");
        let words = *SPOKEN;

        dress(
            &window,
            &words,
            "https://docs.google.com/a",
            Some("Slack"),
            &dressed(),
        );
        assert_eq!(window.get_reach_said(), words.reach_once);

        window.set_reach_index(3);
        assert_eq!(window.get_reach_said(), words.remember_site);

        window.set_reach_index(7);
        assert_eq!(window.get_reach_said(), "Recordar desde Slack");
    }

    fn found(version: &str, route: &str) -> linkunbound_core::update::Looked {
        linkunbound_core::update::Looked {
            checked_at: Some(1),
            found_version: Some(version.to_owned()),
            found_route: Some(route.to_owned()),
            found_installs: Some(route != "store"),
            candidates: None,
            found_in_the_shop: (route == "store").then_some(ShopSaid::Offered),
        }
    }

    /// The button says «Actualizar» only where pressing it can install: a copy on a disk image,
    /// a Store copy, or a file from before the route was written all get the door to settings.
    #[test]
    fn only_a_copy_that_can_install_here_is_offered_the_install() {
        use crate::{strip_for, takes_it_here};
        let words = *SPOKEN;

        assert!(takes_it_here(&found("2.0.1", "download")));
        assert!(!takes_it_here(&found("2.0.1", "store")));

        let mounted = linkunbound_core::update::Looked {
            found_installs: Some(false),
            ..found("2.0.1", "download")
        };
        assert!(!takes_it_here(&mounted));
        let strip = strip_for(&words, &mounted, None, "2.0.0", None).expect("still offered");
        assert_eq!(
            strip.button, words.update_open,
            "a door, not a button that only fails"
        );
        assert_eq!(strip.detail, words.update_open_settings);

        let older = linkunbound_core::update::Looked {
            found_route: None,
            found_installs: None,
            ..found("2.0.1", "download")
        };
        assert!(
            !takes_it_here(&older),
            "a file that never said how is not a promise"
        );
        assert_eq!(
            strip_for(&words, &older, None, "2.0.0", None)
                .expect("offered")
                .button,
            words.update_open
        );
    }

    fn under_way(version: &str, stage: &str, far: u64) -> linkunbound_core::update::Progress {
        linkunbound_core::update::Progress {
            version: version.to_owned(),
            stage: stage.to_owned(),
            far,
        }
    }

    /// The strip only appears for a version newer than this copy, says what pressing does, and
    /// goes away for the session once put aside — until a newer version than that one turns up.
    #[test]
    fn the_strip_offers_what_is_newer_and_stays_put_away() {
        use crate::strip_for;
        let words = *SPOKEN;

        assert!(strip_for(&words, &found("2.0.0", "download"), None, "2.0.0", None).is_none());
        assert!(strip_for(&words, &found("1.9.0", "download"), None, "2.0.0", None).is_none());

        let offer = strip_for(&words, &found("2.0.1", "download"), None, "2.0.0", None)
            .expect("newer is offered");
        assert_eq!(offer.stage, "offer");
        assert_eq!(offer.line, "Versión 2.0.1 lista");
        assert_eq!(
            offer.detail,
            super::how_it_installs(&words, crate::INSTALLS_UNATTENDED)
        );
        assert_eq!(offer.button, words.update_take);

        assert!(
            strip_for(
                &words,
                &found("2.0.1", "download"),
                None,
                "2.0.0",
                Some("2.0.1")
            )
            .is_none(),
            "put away for the session"
        );
        assert!(
            strip_for(
                &words,
                &found("2.0.2", "download"),
                None,
                "2.0.0",
                Some("2.0.1")
            )
            .is_some(),
            "a newer one than the one put away is news again"
        );
    }

    /// A Store copy cannot be updated from here: the button opens settings, and the line says so.
    #[test]
    fn a_store_copy_is_offered_the_door_to_settings() {
        use crate::strip_for;
        let words = english();
        let offer =
            strip_for(&words, &found("2.0.1", "store"), None, "2.0.0", None).expect("offered");
        assert_eq!(offer.button, words.update_open);
        assert_eq!(offer.detail, words.update_store);
    }

    #[test]
    fn a_store_copy_is_told_only_an_offer_installs_from_settings() {
        use crate::strip_for;
        let words = *SPOKEN;
        let said = |shop: Option<ShopSaid>| {
            let looked = linkunbound_core::update::Looked {
                found_in_the_shop: shop,
                ..found("2.0.1", "store")
            };
            strip_for(&words, &looked, None, "2.0.0", None)
                .expect("offered")
                .detail
        };

        assert_eq!(said(Some(ShopSaid::Landed)), words.update_store_landed);
        for waiting in [
            Some(ShopSaid::Queued),
            Some(ShopSaid::Paused),
            Some(ShopSaid::NotYet),
            None,
        ] {
            assert_eq!(said(waiting), words.update_store_coming, "{waiting:?}");
        }
    }

    /// While settings downloads, the strip follows its file: the bar while getting, the restart
    /// notice while installing, and the button back when it failed.
    #[test]
    fn the_strip_follows_the_install_under_way() {
        use crate::strip_for;
        let words = *SPOKEN;
        let looked = found("2.0.1", "download");

        let starting = strip_for(
            &words,
            &looked,
            Some(&under_way("2.0.1", "starting", 0)),
            "2.0.0",
            None,
        )
        .expect("starting");
        assert_eq!(starting.stage, "starting");
        assert!(
            starting.button.is_empty(),
            "nothing to press while it prepares"
        );

        let getting = strip_for(
            &words,
            &looked,
            Some(&under_way("2.0.1", "getting", 42)),
            "2.0.0",
            None,
        )
        .expect("getting");
        assert_eq!(getting.line, "Descargando la 2.0.1… 42 %");
        assert_eq!(getting.far, 42);

        let installing = strip_for(
            &words,
            &looked,
            Some(&under_way("2.0.1", "installing", 100)),
            "2.0.0",
            None,
        )
        .expect("installing");
        assert_eq!(installing.detail, words.update_restart);

        let failed = strip_for(
            &words,
            &looked,
            Some(&under_way("2.0.1", "failed", 0)),
            "2.0.0",
            None,
        )
        .expect("failed");
        assert_eq!(failed.line, words.update_failed);
        assert_eq!(failed.button, words.update_again);

        let other = strip_for(
            &words,
            &looked,
            Some(&under_way("2.0.0", "getting", 10)),
            "2.0.0",
            None,
        )
        .expect("an install of some other version does not hide the offer");
        assert_eq!(other.stage, "offer");
    }

    /// Both looks make room for the strip, and only while it is there.
    #[test]
    fn the_window_grows_by_the_strip_in_both_looks() {
        use crate::{Strip, show_strip};
        headless();
        let window = crate::Picker::new().expect("a window");
        dress(
            &window,
            &SPOKEN,
            "https://docs.google.com/a",
            None,
            &dressed(),
        );

        for look in [
            crate::Look::List,
            crate::Look::Tiles,
            crate::Look::Compact,
            crate::Look::Bear,
        ] {
            window.set_look(look);
            let plain = window.get_wanted_height();
            show_strip(
                &window,
                Some(&Strip {
                    stage: "offer",
                    line: "Versión 2.0.1 lista".to_owned(),
                    detail: String::new(),
                    button: "Actualizar".to_owned(),
                    far: 0,
                }),
            );
            assert_eq!(window.get_wanted_height(), plain + 46.0, "{look:?}");
            show_strip(&window, None);
            assert_eq!(window.get_wanted_height(), plain);
        }
    }

    /// The arrows step through this list rather than through the row, and the row is now two
    /// entries long. Were the walk bounded by the row, the three reaches behind the opener would
    /// be out of the keyboard's reach entirely.
    #[test]
    fn the_keyboard_still_has_every_reach_to_walk() {
        use slint::Model;

        headless();
        let window = crate::Picker::new().expect("a window");
        let words = *SPOKEN;
        let rows = dressed();

        dress(
            &window,
            &words,
            "https://docs.google.com/a",
            Some("ms-teams"),
            &rows,
        );
        assert_eq!(
            window.get_reach_labels().row_count(),
            8,
            "the arrows walk all eight, not the two on show"
        );

        dress(&window, &words, "https://docs.google.com/a", None, &rows);
        assert_eq!(window.get_reach_labels().row_count(), 7);
    }

    /// The index is the whole contract between the window and the rule that gets written: the row
    /// hands one back and `Reaches::at` turns it into a scope. Splitting the reaches into a row
    /// and a menu must not renumber them, or choosing «the whole site» writes something else.
    #[test]
    fn splitting_the_reaches_leaves_every_index_where_it_was() {
        use slint::Model;

        headless();
        let window = crate::Picker::new().expect("a window");
        let words = *SPOKEN;
        let rows = dressed();

        dress(
            &window,
            &words,
            "https://docs.google.com/a",
            Some("ms-teams"),
            &rows,
        );

        let row = window.get_reaches();
        let menu = window.get_reaches_more();
        assert_eq!(row.row_count(), 4);
        assert_eq!(menu.row_count(), 2, "what this link cannot do is not drawn");
        let order: Vec<i32> = row.iter().map(|one| one.index).collect();
        assert_eq!(
            order,
            vec![0, 3, 1, 2],
            "once, the whole site, this URL, the subdomain"
        );

        let mut seen: Vec<(i32, String)> = row
            .iter()
            .chain(menu.iter())
            .map(|one| (one.index, one.label.to_string()))
            .collect();
        seen.sort_by_key(|(at, _)| *at);

        assert_eq!(
            seen,
            vec![
                (0, words.reach_once.to_owned()),
                (1, words.reach_url.to_owned()),
                (2, words.reach_subdomain.to_owned()),
                (3, words.reach_site.to_owned()),
                (4, words.reach_prefix("docs.google.com/a")),
                (7, "Desde ms-teams".to_owned()),
            ],
            "every reach kept the number Reaches::at reads"
        );
    }

    /// With a reach the row does not show, the opener has to name it: left saying «More», the
    /// choice is made and nothing on screen says what it was.
    #[test]
    fn the_opener_names_the_reach_when_it_is_one_the_row_hides() {
        headless();
        let window = crate::Picker::new().expect("a window");
        let words = *SPOKEN;
        let rows = dressed();

        dress(
            &window,
            &words,
            "https://docs.google.com/a",
            Some("ms-teams"),
            &rows,
        );

        for at in [0, 1, 2, 3] {
            window.set_reach_index(at);
            assert!(!window.get_more_holds(), "{at} is drawn in the row");
        }
        window.set_reach_index(4);
        assert!(
            window.get_more_holds(),
            "the origin is only behind the opener"
        );
    }

    /// Slint's testing backend, so the window needs neither a screen nor the main thread: winit
    /// wants both, and a runner has neither.
    fn headless() {
        i_slint_backend_testing::init_no_event_loop();
    }

    #[test]
    fn what_the_window_is_told_about_a_link() {
        use slint::Model;

        headless();
        let window = crate::Picker::new().expect("the software renderer must build a window");
        let words = *SPOKEN;
        let rows = dressed();

        dress(
            &window,
            &words,
            "https://docs.google.com/d/1a9F/edit",
            None,
            &rows,
        );

        assert_eq!(window.get_host(), "docs.google.com");
        assert_eq!(window.get_trail(), "/d/1a9F/edit");

        let listed = window.get_rows();
        assert_eq!(listed.row_count(), 2);
        assert_eq!(
            listed.row_data(0).expect("first row").key,
            "1",
            "the keys are what the user presses, counted from one"
        );
        assert_eq!(listed.row_data(1).expect("second row").key, "2");
        assert!(listed.row_data(0).expect("firefox").can_private);
        assert!(
            !listed.row_data(1).expect("chrome").can_private,
            "a browser with no private switch says so, or the row lies"
        );
        assert_eq!(listed.row_data(1).expect("chrome").profile, "Personal");

        let offered = window.get_reaches();
        assert_eq!(
            offered.row_count(),
            4,
            "the row shows four and keeps the origin behind More"
        );
        assert_eq!(offered.row_data(0).expect("first").label, words.reach_once);
        assert_eq!(
            window.get_reaches_more().row_count(),
            1,
            "the prefix reach, but no origin reach without an origin"
        );
        assert_eq!(window.get_problem(), "", "an ordinary link raises nothing");
        assert_eq!(window.get_source_line(), "");

        dress(&window, &words, PLAIN, Some("teams"), &rows);
        assert!(
            window.get_source_line().contains("teams"),
            "it names the app: {}",
            window.get_source_line()
        );
        let drawn: Vec<i32> = window
            .get_reaches()
            .iter()
            .chain(window.get_reaches_more().iter())
            .map(|one| one.index)
            .collect();
        assert_eq!(
            drawn,
            [0, 3, 1, 4, 7],
            "no subdomain where there is none, and the origin behind the opener"
        );

        dress(
            &window,
            &words,
            "https://eu01.safelinks.protection.outlook.com/?whatever=1",
            None,
            &rows,
        );
        assert_eq!(window.get_problem(), words.wrapper_unresolved);
        assert!(!window.get_alarming(), "a wrapper is not a failure");

        window.set_private_on(true);
        window.set_copied(true);
        window.set_reach_index(3);
        dress(&window, &words, "https://gitlab.com/b", None, &rows);
        assert!(!window.get_private_on(), "private must not carry over");
        assert!(!window.get_copied(), "nor the copied tick");
        assert_eq!(window.get_reach_index(), 0, "nor the reach that was chosen");
        assert_eq!(window.get_problem(), "", "nor the previous link's notice");
    }

    #[test]
    fn the_subdomain_reach_is_dead_when_the_host_is_already_its_site() {
        let same = reaches(&SPOKEN, PLAIN, "github.com", "github.com", None);
        assert!(same[2].dead);
        let sub = reaches(&SPOKEN, PLAIN, "docs.google.com", "google.com", None);
        assert!(!sub[2].dead);
    }

    #[test]
    fn the_header_shows_the_host_the_browser_will_open() {
        let (host, trail) = split(r"https://evil.test\@accounts.google.com/");
        assert_eq!(host, "evil.test");
        assert_eq!(trail, r"\@accounts.google.com/");
    }

    /// `netlify.app` has no registrable domain, so the site would be the suffix itself and the
    /// rule would answer for every site anyone hosts there.
    #[test]
    fn the_site_reach_is_dead_when_the_site_would_be_an_ending_many_share() {
        let shared = reaches(
            &SPOKEN,
            "https://netlify.app/",
            "netlify.app",
            "netlify.app",
            None,
        );
        assert!(shared[3].dead);
        assert!(
            !shared[2].dead,
            "the host itself is still a host to remember"
        );
        let own = reaches(&SPOKEN, PLAIN, "me.netlify.app", "me.netlify.app", None);
        assert!(!own[3].dead);
    }

    /// A wrapper nobody could unwrap leaves three reaches dead; the arrows used to land on them
    /// anyway, and «1» then wrote a rule for everything the wrapper serves.
    #[test]
    fn the_keys_step_over_the_dead_reaches_and_stay_put_at_the_ends() {
        use super::next_live;
        let wrapped = [false, true, true, true, false];
        assert_eq!(next_live(&wrapped, 0, 1), 4, "straight to the origin reach");
        assert_eq!(next_live(&wrapped, 4, -1), 0);
        assert_eq!(next_live(&wrapped, 4, 1), 4, "nothing beyond");
        assert_eq!(next_live(&wrapped, 0, -1), 0);
        let no_origin = [false, true, true, true];
        assert_eq!(next_live(&no_origin, 0, 1), 0, "every other reach is dead");
        let plain = [false, false, true, false, false];
        assert_eq!(next_live(&plain, 0, 1), 3, "the site is drawn beside once");
        assert_eq!(next_live(&plain, 3, 1), 1);
        assert_eq!(next_live(&plain, 1, 1), 4, "the same-site reach is skipped");
        assert_eq!(next_live(&plain, 4, -1), 1);
        assert_eq!(next_live(&[], 0, 1), 0);
    }

    #[test]
    fn the_reaches_are_worded_in_the_language_they_are_asked_for() {
        let spanish = reaches(&SPOKEN, PLAIN, "github.com", "github.com", None);
        let english = reaches(&english(), PLAIN, "github.com", "github.com", None);
        assert_eq!(spanish[0].label, "Solo esta vez");
        assert_eq!(english[0].label, "Just this time");
        assert_eq!(english[3].label, "The whole site");
    }

    /// What the user means by ticking it on a link that came from Slack: every
    /// link from that app, whatever the address. 1.x built exactly this rule.
    #[test]
    fn the_origin_reach_covers_any_address_and_only_that_app() {
        assert_eq!(
            Reaches::at(7).scope("https://github.com/a", "github.com"),
            Some(Scope::Any)
        );
        assert!(Reaches::at(7).binds_to_the_source());
        for other in [0, 1, 2, 3, 4, 5, 6] {
            assert!(
                !Reaches::at(other).binds_to_the_source(),
                "reach {other} must answer whatever app produced the link"
            );
        }
    }

    /// A wrapper we could not unwrap is fine for this one: the rule keys off the
    /// app, not the address. Without a known origin there is nothing to key on.
    #[test]
    fn the_origin_reach_appears_only_when_the_origin_is_known() {
        let wrapped = "https://eu01.safelinks.protection.outlook.com/?whatever=1";
        let known = reaches(
            &SPOKEN,
            wrapped,
            "outlook.com",
            "outlook.com",
            Some("teams"),
        );
        assert_eq!(known.len(), 8);
        assert!(
            !known[7].dead,
            "a wrapper does not disable the origin reach"
        );
        assert!(
            known[7].label.contains("teams"),
            "it names the app: {}",
            known[7].label
        );

        let unknown = reaches(&SPOKEN, PLAIN, "github.com", "github.com", None);
        assert_eq!(
            unknown.len(),
            7,
            "with no origin the origin reach is left out"
        );
    }

    /// Greying the reaches without a word leaves the user with no reason why.
    #[test]
    fn a_wrapped_link_is_named_as_such_and_not_as_a_failure() {
        let wrapped = "https://eu01.safelinks.protection.outlook.com/?whatever=1";
        assert!(looks_unresolved(wrapped));
        assert!(!looks_unresolved(PLAIN));

        let spanish = *SPOKEN;
        assert!(spanish.wrapper_unresolved.contains("envuelto"));
        assert!(
            !spanish.wrapper_unresolved.is_empty(),
            "the picker shows this in place of nothing"
        );
    }

    #[test]
    fn a_wrapper_that_stayed_wrapped_cannot_be_remembered() {
        let wrapped = "https://eu01.safelinks.protection.outlook.com/?whatever=1";
        let offered = reaches(
            &SPOKEN,
            wrapped,
            "eu01.safelinks.protection.outlook.com",
            "outlook.com",
            None,
        );
        assert!(!offered[0].dead, "solo esta vez sigue disponible");
        assert!(offered[1].dead && offered[2].dead && offered[3].dead);
    }

    #[test]
    fn the_header_shows_the_host_apart_from_where_it_leads() {
        assert_eq!(
            split("https://docs.google.com/document/d/1a9F/edit"),
            (
                "docs.google.com".to_owned(),
                "/document/d/1a9F/edit".to_owned()
            )
        );
        assert_eq!(
            split("https://example.test/"),
            ("example.test".to_owned(), String::new())
        );
        assert_eq!(
            split("https://example.test"),
            ("example.test".to_owned(), String::new())
        );
    }

    /// A document has no address to remember, only its type and the app it came from.
    #[test]
    fn a_local_file_is_headed_by_its_name_and_remembered_by_its_type_or_its_app() {
        let document = "file:///Users/ana/Documents/My%20Page.HTML";
        assert_eq!(
            split(document),
            ("My Page.HTML".to_owned(), "…/Documents".to_owned())
        );
        let offered = reaches(&SPOKEN, document, "", "", Some("finder"));
        assert!(!offered[0].dead && !offered[3].dead && !offered[7].dead);
        for dead in [1, 2, 4, 5, 6] {
            assert!(offered[dead].dead, "reach {dead} has no address to keep");
        }
        assert_eq!(offered[3].full, "Recordar todos los .html");
        let kept = Reaches::Site.scope(document, "");
        assert_eq!(kept, Some(Scope::FileType("html".to_owned())));
    }

    #[test]
    fn a_query_belongs_to_the_trail_not_the_host() {
        let (host, trail) = split("https://intranet.corp/x?f=a|b");
        assert_eq!(host, "intranet.corp");
        assert_eq!(trail, "/x?f=a|b");
    }

    #[test]
    fn choosing_once_writes_no_rule_at_all() {
        assert!(Reaches::at(0).scope("https://x.test/", "x.test").is_none());
    }

    #[test]
    fn each_reach_saves_what_its_label_promises() {
        let url = "https://docs.google.com/a";
        assert_eq!(
            Reaches::at(1).scope(url, "docs.google.com"),
            Some(Scope::Url(url.to_owned()))
        );
        assert_eq!(
            Reaches::at(2).scope(url, "docs.google.com"),
            Some(Scope::Host("docs.google.com".to_owned()))
        );
        assert_eq!(
            Reaches::at(3).scope(url, "docs.google.com"),
            Some(Scope::Site("google.com".to_owned()))
        );
    }

    #[test]
    fn the_prefix_reach_names_the_first_folder_without_its_scheme() {
        let offered = reaches(
            &SPOKEN,
            "https://github.com/enterprise1/repo",
            "github.com",
            "github.com",
            None,
        );
        assert!(!offered[4].dead);
        assert_eq!(
            offered[4].label,
            SPOKEN.reach_prefix("github.com/enterprise1")
        );
        assert_eq!(
            offered[4].full,
            SPOKEN.remember_prefix("github.com/enterprise1")
        );
    }

    #[test]
    fn the_prefix_reach_is_dead_for_a_root_link_a_document_and_a_wrapper() {
        let root = reaches(
            &SPOKEN,
            "https://github.com/",
            "github.com",
            "github.com",
            None,
        );
        assert!(root[4].dead);
        let document = reaches(&SPOKEN, "file:///Users/ana/a.html", "", "", None);
        assert!(document[4].dead);
        let wrapped = "https://eu01.safelinks.protection.outlook.com/x/y";
        let offered = reaches(&SPOKEN, wrapped, "outlook.com", "outlook.com", None);
        assert!(offered[4].dead);
    }

    #[test]
    fn the_prefix_reach_sits_behind_more_and_the_origin_follows_it() {
        assert_eq!(Reaches::at(4), Reaches::Prefix);
        assert_eq!(Reaches::at(5), Reaches::Suffix);
        assert_eq!(Reaches::at(6), Reaches::Contains);
        assert_eq!(Reaches::at(7), Reaches::FromApp);
        for behind in 4..=7 {
            assert!(!in_the_row(behind));
        }
        assert!(!Reaches::Prefix.binds_to_the_source());
    }

    #[test]
    fn the_prefix_reach_saves_the_canonical_first_folder() {
        assert_eq!(
            Reaches::Prefix.scope("https://GitHub.com/enterprise1/repo?x#y", "github.com"),
            Some(Scope::Prefix("https://github.com/enterprise1".to_owned()))
        );
        assert_eq!(
            Reaches::Prefix.scope("https://github.com/", "github.com"),
            None
        );
    }

    #[test]
    fn the_suffix_and_contains_reaches_offer_the_extension_and_the_first_folder_name() {
        let url = "https://github.com/Enterprise1/Report.PDF?dl=1";
        let offered = reaches(&SPOKEN, url, "github.com", "github.com", None);
        assert_eq!(offered[5].label, "Termina con .pdf");
        assert_eq!(offered[6].label, "Contiene enterprise1");
        assert!(!offered[5].dead && !offered[6].dead);
        assert_eq!(
            Reaches::Suffix.scope(url, "github.com"),
            Some(Scope::Suffix(".pdf".to_owned()))
        );
        assert_eq!(
            Reaches::Contains.scope(url, "github.com"),
            Some(Scope::Contains("enterprise1".to_owned()))
        );
    }

    #[test]
    fn the_suffix_and_contains_reaches_are_dead_without_something_to_offer() {
        let root = reaches(
            &SPOKEN,
            "https://github.com/",
            "github.com",
            "github.com",
            None,
        );
        assert!(root[5].dead && root[6].dead);
        let plain = reaches(
            &SPOKEN,
            "https://github.com/enterprise1/repo",
            "github.com",
            "github.com",
            None,
        );
        assert!(plain[5].dead, "no extension to end with");
        assert!(!plain[6].dead);
        let document = reaches(&SPOKEN, "file:///Users/ana/a.html", "", "", None);
        assert!(document[4].dead && document[5].dead && document[6].dead);
        let wrapped = "https://eu01.safelinks.protection.outlook.com/x/y.pdf";
        let offered = reaches(&SPOKEN, wrapped, "outlook.com", "outlook.com", None);
        assert!(offered[4].dead && offered[5].dead && offered[6].dead);
        assert_eq!(
            Reaches::Suffix.scope("https://github.com/", "github.com"),
            None
        );
        assert_eq!(
            Reaches::Contains.scope("https://github.com/", "github.com"),
            None
        );
    }

    #[test]
    fn an_index_out_of_range_falls_back_to_writing_nothing() {
        assert!(Reaches::at(99).scope("https://x.test/", "x.test").is_none());
        assert!(Reaches::at(-1).scope("https://x.test/", "x.test").is_none());
    }

    /// Both windows are told once, and each has its own copy of the palette: telling only the
    /// picker leaves the notice painted in the other theme.
    #[test]
    fn both_windows_are_told_which_palette_to_paint() {
        headless();
        let picker = crate::Picker::new().expect("a picker");
        let notice = crate::Notice::new().expect("a notice");

        paint(&picker, &notice, true);
        assert!(picker.global::<Palette>().get_light());
        assert!(notice.global::<Palette>().get_light());

        paint(&picker, &notice, false);
        assert!(!picker.global::<Palette>().get_light());
        assert!(!notice.global::<Palette>().get_light());
    }

    /// An icon that fails to load leaves a blank square rather than stopping the picker, so
    /// nothing complains when loading quietly stops working — only the rows go empty.
    #[test]
    fn an_icon_on_disk_is_loaded_and_a_missing_one_is_not_fatal() {
        headless();
        let real = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../app/src-tauri/icons/32x32.png");

        let loaded = image_for(real.to_str());
        assert!(
            loaded.size().width > 0,
            "an icon that is there has to reach the row"
        );

        assert_eq!(image_for(None).size().width, 0);
        assert_eq!(image_for(Some("nothing/like/it.png")).size().width, 0);
    }
}
