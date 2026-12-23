//! A browser's profiles gathered on its card: where each row is drawn and where the arrows lead.
//!
//! The rows stay flat, in the order of their keys; only where they are drawn changes.

use slint::{ComponentHandle, Model};

use crate::{Listed, Look, Picker, at_the_top, edge_row, next_open_row};

/// Where a row is drawn: the card or line it shares with its browser, and its place there,
/// 0 for the browser's own and 1 on for the profiles it offers beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Spot {
    pub card: usize,
    pub slot: usize,
}

/// The person's choice, but never where each profile is a key of its own (Keys), an icon of its
/// own (Compact), or where one browser alone shows each profile on top of it. Orbit is drawn as a
/// list one row per profile until its disc is connected.
#[must_use]
pub fn grouped(rows: &[Listed], look: Look, wanted: bool) -> bool {
    wanted
        && !matches!(look, Look::Keys | Look::Compact | Look::Orbit)
        && !rows.iter().any(|row| row.only_browser)
}

#[must_use]
pub fn spots(rows: &[Listed], grouped: bool) -> Vec<Spot> {
    if !grouped {
        return (0..rows.len()).map(|card| Spot { card, slot: 0 }).collect();
    }
    let mut spots = Vec::with_capacity(rows.len());
    let mut at: Option<Spot> = None;
    let mut browser: Option<&str> = None;
    for row in rows {
        let same = browser == Some(row.browser_id.as_str()) && !row.first_of_group;
        browser = Some(row.browser_id.as_str());
        let next = match at {
            Some(Spot { card, slot }) if same => Spot {
                card,
                slot: slot + 1,
            },
            Some(Spot { card, .. }) => Spot {
                card: card + 1,
                slot: 0,
            },
            None => Spot { card: 0, slot: 0 },
        };
        spots.push(next);
        at = Some(next);
    }
    spots
}

/// How many browsers the rows come from, whether their profiles are gathered or not.
#[must_use]
pub fn browsers(rows: &[Listed]) -> usize {
    places(&spots(rows, true))
}

/// How many cards or lines the rows take.
#[must_use]
pub fn places(spots: &[Spot]) -> usize {
    spots.last().map_or(0, |spot| spot.card + 1)
}

/// Only a line holding a card with profiles beside it grows, never the whole sheet.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lines {
    pub columns: usize,
    pub tall: Vec<bool>,
    pub shown: usize,
}

impl Lines {
    #[must_use]
    pub fn of(spots: &[Spot], look: Look) -> Self {
        let places = places(spots);
        let (columns, most) = match look {
            Look::Tiles => (places.clamp(1, TILE_COLUMNS), TILE_LINES),
            _ => (CARD_COLUMNS, CARD_LINES),
        };
        let mut tall = vec![false; places.div_ceil(columns).max(1)];
        for spot in spots.iter().filter(|spot| spot.slot > 0) {
            tall[spot.card / columns] = true;
        }
        let shown = tall.len().min(most);
        Self {
            columns,
            tall,
            shown,
        }
    }

    #[must_use]
    pub fn tall_shown(&self) -> usize {
        self.tall[..self.shown].iter().filter(|&&tall| tall).count()
    }

    #[must_use]
    pub fn holds_tall(&self, spot: Spot) -> bool {
        self.tall[spot.card / self.columns]
    }
}

const CARD_COLUMNS: usize = 3;
const CARD_LINES: usize = 4;
const TILE_COLUMNS: usize = 4;
const TILE_LINES: usize = 3;

/// The row the arrows land on, `by` rows along the flat order, profiles included, or `by` cards
/// with `by_card`, onto the card's first row. Both wrap, and with nothing chosen yet the first
/// step forwards lands on the first row and the first one back on the last.
#[must_use]
pub fn next_row(cards: &[usize], at: i32, by: i32, by_card: bool) -> i32 {
    let Ok(count) = i32::try_from(cards.len()) else {
        return at;
    };
    if count == 0 {
        return -1;
    }
    let Some(from) = usize::try_from(at).ok().filter(|&i| i < cards.len()) else {
        return if by > 0 {
            0
        } else if by_card {
            first_of(cards, cards[cards.len() - 1])
        } else {
            count - 1
        };
    };
    if !by_card {
        return (at + by).rem_euclid(count);
    }
    let Ok(places) = i32::try_from(cards[cards.len() - 1] + 1) else {
        return at;
    };
    let Ok(card) = i32::try_from(cards[from]) else {
        return at;
    };
    let wanted = usize::try_from((card + by).rem_euclid(places)).unwrap_or(0);
    first_of(cards, wanted)
}

fn first_of(cards: &[usize], card: usize) -> i32 {
    cards
        .iter()
        .position(|&c| c == card)
        .and_then(|at| i32::try_from(at).ok())
        .unwrap_or(0)
}

/// The arrows walk the rows and the reaches through Rust, where the dead reaches and the cards
/// are known.
pub fn steer(picker: &Picker) {
    let handle = picker.as_weak();
    picker.on_step_reach(move |delta| {
        let Some(window) = handle.upgrade() else {
            return 0;
        };
        let dead: Vec<bool> = window.get_all_reaches().iter().map(|r| r.dead).collect();
        crate::next_live(&dead, window.get_reach_index(), delta)
    });
    let handle = picker.as_weak();
    picker.on_step_row(move |by, by_card| {
        let Some(window) = handle.upgrade() else {
            return -1;
        };
        let (cards, open) = stops(&window);
        next_open_row(&cards, &open, window.get_chosen_at(), by, by_card)
    });
    let handle = picker.as_weak();
    picker.on_edge_row(move |last| {
        let Some(window) = handle.upgrade() else {
            return -1;
        };
        let (_, mut open) = stops(&window);
        open.truncate(window.get_rows().row_count());
        edge_row(&open, last, window.get_chosen_at())
    });
    let handle = picker.as_weak();
    picker.on_at_the_top(move |across| {
        let Some(window) = handle.upgrade() else {
            return false;
        };
        let (cards, open) = stops(&window);
        let across = usize::try_from(across).unwrap_or(0);
        at_the_top(&cards, &open, window.get_chosen_at(), across)
    });
}

/// Where the keys may land: each row on its card, and whether it can be chosen now. The card to
/// add a browser comes last, where it is drawn.
fn stops(window: &Picker) -> (Vec<usize>, Vec<bool>) {
    let private = window.get_private_on();
    let (mut cards, mut open): (Vec<usize>, Vec<bool>) = window
        .get_rows()
        .iter()
        .map(|row| {
            (
                usize::try_from(row.card).unwrap_or(0),
                !private || row.can_private,
            )
        })
        .unzip();
    if window.get_can_add() {
        cards.push(cards.last().map_or(0, |card| card + 1));
        open.push(true);
    }
    (cards, open)
}

#[cfg(test)]
mod tests {
    use super::{Lines, Spot, browsers, grouped, next_row, places, spots, steer};
    use crate::{Listed, Look, Picker, destinations, dress, show_rows};
    use linkunbound_core::{Browser, Language, Profile, Strings};
    use slint::Model;

    fn headless() {
        i_slint_backend_testing::init_no_event_loop();
    }

    fn english() -> Strings {
        Language::of_code("en").expect("en is embedded").strings()
    }

    fn browser(id: &str, profiles: &[&str]) -> Browser {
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
            ..Default::default()
        }
    }

    fn catalogue() -> Vec<Listed> {
        destinations(&[
            browser("chrome", &["a", "b", "c"]),
            browser("firefox", &[]),
            browser("edge", &["x", "y"]),
        ])
    }

    fn picker() -> Picker {
        headless();
        Picker::new().expect("the software renderer must build a window")
    }

    fn cards_of(rows: &[Listed], together: bool) -> (Vec<usize>, Vec<usize>) {
        let found = spots(rows, together);
        (
            found.iter().map(|s| s.card).collect(),
            found.iter().map(|s| s.slot).collect(),
        )
    }

    #[test]
    fn the_profiles_of_a_browser_share_its_card() {
        let rows = catalogue();
        let found = spots(&rows, true);
        let (cards, slots) = cards_of(&rows, true);
        assert_eq!(cards, [0, 0, 0, 1, 2, 2]);
        assert_eq!(slots, [0, 1, 2, 0, 0, 1]);
        assert_eq!(places(&found), 3);
        assert_eq!(found[1], Spot { card: 0, slot: 1 });
    }

    #[test]
    fn every_row_has_a_card_of_its_own_when_not_grouped() {
        let rows = catalogue();
        let found = spots(&rows, false);
        let (cards, slots) = cards_of(&rows, false);
        assert_eq!(cards, [0, 1, 2, 3, 4, 5]);
        assert_eq!(slots, [0; 6]);
        assert_eq!(places(&found), 6);
        assert_eq!(places(&[]), 0);
        assert!(spots(&[], true).is_empty());
    }

    #[test]
    fn grouping_is_refused_where_each_profile_stands_alone() {
        let rows = catalogue();
        assert!(!grouped(&rows, Look::Keys, true));
        assert!(!grouped(&rows, Look::Compact, true));
        assert!(!grouped(&rows, Look::Orbit, true));
        assert!(!grouped(&rows, Look::Bear, false));
        for look in [Look::Bear, Look::List, Look::Tiles, Look::Text] {
            assert!(grouped(&rows, look, true), "{look:?}");
        }
    }

    #[test]
    fn browsers_are_counted_whether_grouped_or_not() {
        assert_eq!(browsers(&catalogue()), 3);
        assert_eq!(
            browsers(&destinations(&[browser("chrome", &["a", "b"])])),
            1
        );
        assert_eq!(browsers(&[]), 0);
    }

    #[test]
    fn a_lone_browser_is_never_grouped() {
        let rows = destinations(&[browser("chrome", &["a", "b"])]);
        assert!(rows.iter().all(|row| row.only_browser));
        assert!(!grouped(&rows, Look::Bear, true));
    }

    fn keys_of(window: &Picker) -> Vec<String> {
        window
            .get_rows()
            .iter()
            .map(|r| r.key.to_string())
            .collect()
    }

    #[test]
    fn keys_stay_in_flat_order_whether_grouped_or_not() {
        let window = picker();
        let words = english();
        let rows = catalogue();
        let mut seen = Vec::new();
        for (look, group) in [
            (Look::Bear, true),
            (Look::Bear, false),
            (Look::Keys, true),
            (Look::Keys, false),
        ] {
            window.set_look(look);
            window.set_group_profiles(group);
            dress(&window, &words, "https://example.com", None, &rows);
            seen.push(keys_of(&window));
        }
        assert_eq!(seen[0], ["1", "2", "3", "4", "5", "6"]);
        assert!(seen.iter().all(|keys| *keys == seen[0]));
    }

    #[test]
    fn flat_steps_wrap_both_ways_and_visit_the_chips() {
        let cards = [0, 0, 0, 1, 2, 2];
        assert_eq!(next_row(&cards, 0, 1, false), 1);
        assert_eq!(next_row(&cards, 1, 1, false), 2);
        assert_eq!(next_row(&cards, 5, 1, false), 0);
        assert_eq!(next_row(&cards, 0, -1, false), 5);
        assert_eq!(next_row(&cards, -1, 1, false), 0);
        assert_eq!(next_row(&cards, -1, -1, false), 5);
        assert_eq!(next_row(&[], 0, 1, false), -1);
    }

    #[test]
    fn card_steps_land_on_the_first_row_of_a_card() {
        let cards = [0, 0, 0, 1, 2, 2];
        assert_eq!(next_row(&cards, 2, 1, true), 3);
        assert_eq!(next_row(&cards, 1, 1, true), 3);
        assert_eq!(next_row(&cards, 3, 1, true), 4);
        assert_eq!(next_row(&cards, 5, 1, true), 0);
        assert_eq!(next_row(&cards, 0, -1, true), 4);
        assert_eq!(next_row(&cards, -1, -1, true), 4);
        assert_eq!(next_row(&cards, -1, 1, true), 0);
        assert_eq!(next_row(&[], -1, 1, true), -1);
        assert_eq!(next_row(&[], 0, -1, true), -1);
    }

    #[test]
    fn a_row_of_three_cards_is_a_step_of_three_cards() {
        let cards = [0, 0, 1, 2, 3, 3, 4, 5, 6];
        assert_eq!(next_row(&cards, 0, 3, true), 4);
        assert_eq!(next_row(&cards, 1, 3, true), 4);
        assert_eq!(next_row(&cards, 4, 3, true), 8);
        assert_eq!(next_row(&cards, 8, 3, true), 3);
        assert_eq!(next_row(&cards, 0, -3, true), 6);
        assert_eq!(next_row(&cards, 5, -3, true), 0);
    }

    #[test]
    fn showing_grouped_rows_tells_the_window_its_cards() {
        let window = picker();
        window.set_look(Look::Bear);
        show_rows(&window, &catalogue());
        assert!(window.get_grouped());
        assert!(window.get_tall());
        assert_eq!(window.get_places(), 3);
        assert_eq!(window.get_browsers(), 3);
        let rows = window.get_rows();
        let found: Vec<(i32, i32)> = rows.iter().map(|r| (r.card, r.slot)).collect();
        assert_eq!(found, [(0, 0), (0, 1), (0, 2), (1, 0), (2, 0), (2, 1)]);
    }

    #[test]
    fn showing_rows_in_compact_gives_each_its_own_place() {
        let window = picker();
        window.set_look(Look::Compact);
        show_rows(&window, &catalogue());
        assert!(!window.get_grouped());
        assert!(!window.get_tall());
        assert_eq!(window.get_places(), 6);
        assert_eq!(window.get_browsers(), 3);
        assert!(window.get_rows().iter().all(|r| r.slot == 0));
    }

    #[test]
    fn dressing_tells_the_window_how_many_browsers() {
        let window = picker();
        window.set_look(Look::Bear);
        dress(
            &window,
            &english(),
            "https://example.com",
            None,
            &catalogue(),
        );
        assert_eq!(window.get_browsers(), 3);
        window.set_look(Look::Keys);
        dress(
            &window,
            &english(),
            "https://example.com",
            None,
            &catalogue(),
        );
        assert_eq!(window.get_browsers(), 3);
    }

    #[test]
    fn showing_rows_in_keys_gives_each_its_own_place() {
        let window = picker();
        window.set_look(Look::Keys);
        show_rows(&window, &catalogue());
        assert!(!window.get_grouped());
        assert!(!window.get_tall());
        assert_eq!(window.get_places(), 6);
        assert!(window.get_rows().iter().all(|r| r.slot == 0));
    }

    #[test]
    fn showing_one_browser_alone_does_not_group() {
        let window = picker();
        window.set_look(Look::Bear);
        show_rows(&window, &destinations(&[browser("chrome", &["a", "b"])]));
        assert!(!window.get_grouped());
        assert!(!window.get_tall());
        assert_eq!(window.get_places(), 2);
    }

    #[test]
    fn showing_rows_without_profiles_is_not_tall() {
        let window = picker();
        window.set_look(Look::Bear);
        show_rows(
            &window,
            &destinations(&[browser("chrome", &[]), browser("edge", &[])]),
        );
        assert!(window.get_grouped());
        assert!(!window.get_tall());
        assert_eq!(window.get_places(), 2);
    }

    #[test]
    fn every_look_waits_with_its_first_row_chosen_and_none_without_rows() {
        let window = picker();
        let words = english();
        let rows = catalogue();
        for look in [
            Look::Bear,
            Look::List,
            Look::Tiles,
            Look::Compact,
            Look::Keys,
            Look::Text,
            Look::Orbit,
        ] {
            window.set_look(look);
            window.set_chosen_at(3);
            dress(&window, &words, "https://example.com", None, &rows);
            assert_eq!(window.get_chosen_at(), 0, "{look:?}");
            dress(&window, &words, "https://example.com", None, &[]);
            assert_eq!(window.get_chosen_at(), -1, "{look:?} with nothing to offer");
        }
    }

    #[test]
    fn the_window_steps_by_card_or_by_row_through_steer() {
        let window = picker();
        let words = english();
        steer(&window);
        window.set_look(Look::Bear);
        dress(&window, &words, "https://example.com", None, &catalogue());
        window.set_chosen_at(0);
        assert_eq!(window.invoke_step_row(1, true), 3);
        assert_eq!(window.invoke_step_row(1, false), 1);
        assert_eq!(window.invoke_step_row(-1, true), 4);
    }

    /// The window dressed with the rows in a look, the profiles gathered or apart, and no halo.
    fn sheet(look: Look, group: bool, rows: &[Listed]) -> Picker {
        static ONCE: std::sync::Once = std::sync::Once::new();
        ONCE.call_once(headless);
        let window = Picker::new().expect("a window");
        window.set_look(look);
        window.set_group_profiles(group);
        window.set_halo(0.0);
        dress(&window, &english(), "https://example.com", None, rows);
        window
    }

    fn near(got: f32, want: f32, what: &str) {
        assert!((got - want).abs() < 0.05, "{what}: {got} is not {want}");
    }

    /// One browser with the given profiles followed by this many without any.
    fn plain_and(profiles: &[&str], plain: usize) -> Vec<Listed> {
        let mut all = vec![browser("chrome", profiles)];
        all.extend((0..plain).map(|at| browser(&format!("plain{at}"), &[])));
        destinations(&all)
    }

    #[test]
    fn tabear_makes_taller_only_the_line_holding_a_card_with_profiles() {
        let rows = plain_and(&["a", "b"], 5);
        let together = sheet(Look::Bear, true, &rows);
        assert!(together.get_tall());
        assert_eq!((together.get_columns(), together.get_lines_shown()), (3, 2));
        assert_eq!(together.get_tall_shown(), 1);
        near(
            together.get_wanted_height(),
            104.0 + 1.0 + (2.0 * (52.0 + 6.0) + 34.0 + 10.0) + 1.0 + 74.0,
            "two lines, the first with room for the chips",
        );

        let apart = sheet(Look::Bear, false, &rows);
        assert!(!apart.get_tall());
        assert_eq!(apart.get_tall_shown(), 0);
        near(
            apart.get_wanted_height(),
            104.0 + 1.0 + (3.0 * (52.0 + 6.0) + 10.0) + 1.0 + 74.0,
            "seven cards in three lines of three",
        );

        let below = destinations(&[
            browser("a", &[]),
            browser("b", &[]),
            browser("c", &[]),
            browser("chrome", &["x", "y"]),
        ]);
        let low = sheet(Look::Bear, true, &below);
        assert_eq!(low.get_tall_shown(), 1);
        let heights: Vec<bool> = low.get_rows().iter().map(|row| row.line_tall).collect();
        assert_eq!(heights, [false, false, false, true, true]);
    }

    #[test]
    fn classic_draws_a_browser_with_profiles_on_one_line_when_grouped() {
        let rows = destinations(&[
            browser("chrome", &["a", "b", "c"]),
            browser("firefox", &[]),
            browser("edge", &[]),
        ]);
        let together = sheet(Look::List, true, &rows);
        assert_eq!(together.get_places(), 3);
        near(
            together.get_wanted_height(),
            56.0 + 1.0 + (3.0 * 45.0 + 11.0) + 1.0 + 74.0,
            "three lines grouped",
        );

        let apart = sheet(Look::List, false, &rows);
        assert_eq!(apart.get_places(), 5);
        near(
            apart.get_wanted_height(),
            56.0 + 1.0 + (5.0 * 45.0 + 11.0) + 1.0 + 74.0,
            "five rows apart",
        );
    }

    #[test]
    fn compact_grows_twelve_pixels_for_every_browser_beyond_the_first() {
        let profiles: Vec<String> = (0..10).map(|at| format!("p{at}")).collect();
        let names: Vec<&str> = profiles.iter().map(String::as_str).collect();
        let one = destinations(&[browser("chrome", &names)]);
        let three = destinations(&[
            browser("chrome", &names[..4]),
            browser("firefox", &names[..3]),
            browser("edge", &names[..3]),
        ]);
        assert_eq!((one.len(), three.len()), (10, 10));

        let alone = sheet(Look::Compact, true, &one);
        let apart = sheet(Look::Compact, true, &three);
        assert_eq!((alone.get_browsers(), apart.get_browsers()), (1, 3));
        near(
            alone.get_wanted_width(),
            10.0 * 54.0 - 4.0 + 20.0,
            "one browser",
        );
        near(
            apart.get_wanted_width() - alone.get_wanted_width(),
            2.0 * 12.0,
            "two more browsers",
        );
    }

    #[test]
    fn the_keys_sheet_is_the_list_with_its_shortcuts_under_it() {
        let rows = catalogue();
        let keys = sheet(Look::Keys, false, &rows);
        let list = sheet(Look::List, false, &rows);
        near(
            keys.get_wanted_height(),
            list.get_wanted_height() + 30.0,
            "Keys against the list",
        );
        near(
            keys.get_wanted_height(),
            56.0 + 1.0 + (6.0 * 45.0 + 11.0) + 1.0 + 104.0,
            "six rows",
        );
    }

    #[test]
    fn tiles_with_their_profiles_gathered_ask_a_badges_room_only_on_their_line() {
        let rows = destinations(&[browser("chrome", &["a", "b"]), browser("edge", &[])]);
        let together = sheet(Look::Tiles, true, &rows);
        let apart = sheet(Look::Tiles, false, &rows);
        assert!(together.get_tall());
        assert!(!apart.get_tall());
        assert_eq!((together.get_columns(), apart.get_columns()), (2, 3));
        near(
            together.get_wanted_height()
                - sheet(Look::Tiles, true, &plain_and(&[], 1)).get_wanted_height(),
            33.0,
            "the badges room of the one line",
        );
        near(
            apart.get_wanted_height(),
            56.0 + 1.0 + crate::baselines::tiles_body(1.0, 52.0, 3, 0) + 1.0 + 74.0,
            "one line of tiles",
        );
        near(
            together.get_wanted_height(),
            56.0 + 1.0 + crate::baselines::tiles_body(1.0, 52.0, 2, 1) + 1.0 + 74.0,
            "one line of two tiles, the first with badges",
        );
    }

    #[test]
    fn tiles_gathered_with_no_profiles_ask_the_same_height_as_apart() {
        let rows = destinations(&[browser("chrome", &[]), browser("edge", &[])]);
        let together = sheet(Look::Tiles, true, &rows);
        let apart = sheet(Look::Tiles, false, &rows);
        assert!(together.get_grouped());
        assert!(!together.get_tall());
        near(
            together.get_wanted_height(),
            apart.get_wanted_height(),
            "no badges room without profiles",
        );
    }

    fn flat(places: usize) -> Vec<Spot> {
        (0..places).map(|card| Spot { card, slot: 0 }).collect()
    }

    /// The places, one spot each, and these places with a profile after them.
    fn with_profiles_at(places: usize, at: &[usize]) -> Vec<Spot> {
        let mut found = flat(places);
        found.extend(at.iter().map(|&card| Spot { card, slot: 1 }));
        found.sort_by_key(|spot| (spot.card, spot.slot));
        found
    }

    #[test]
    fn tabear_always_has_three_columns() {
        for places in [0, 1, 2, 3, 7] {
            assert_eq!(Lines::of(&flat(places), Look::Bear).columns, 3, "{places}");
        }
    }

    #[test]
    fn tiles_have_as_many_columns_as_places_up_to_four() {
        let columns = |places| Lines::of(&flat(places), Look::Tiles).columns;
        assert_eq!([0, 1, 2, 3, 4, 7].map(columns), [1, 1, 2, 3, 4, 4]);
    }

    #[test]
    fn a_line_without_profiles_stays_short() {
        for look in [Look::Bear, Look::Tiles] {
            let lines = Lines::of(&flat(7), look);
            assert!(lines.tall.iter().all(|&tall| !tall), "{look:?}");
            assert_eq!(lines.tall_shown(), 0);
        }
    }

    #[test]
    fn only_the_lines_holding_a_card_with_profiles_are_tall() {
        let bear = Lines::of(&with_profiles_at(8, &[1, 7]), Look::Bear);
        assert_eq!(bear.tall, [true, false, true]);
        assert!(bear.holds_tall(Spot { card: 2, slot: 0 }));
        assert!(!bear.holds_tall(Spot { card: 4, slot: 0 }));
        assert!(bear.holds_tall(Spot { card: 6, slot: 0 }));

        let tiles = Lines::of(&with_profiles_at(7, &[5]), Look::Tiles);
        assert_eq!(tiles.tall, [false, true]);
        assert!(!tiles.holds_tall(Spot { card: 3, slot: 0 }));
        assert!(tiles.holds_tall(Spot { card: 4, slot: 0 }));
    }

    #[test]
    fn a_sheet_shows_at_most_four_lines_of_cards_and_three_of_tiles() {
        let bear = |places| Lines::of(&flat(places), Look::Bear).shown;
        assert_eq!([0, 1, 3, 4, 12, 13, 40].map(bear), [1, 1, 1, 2, 4, 4, 4]);
        let tiles = |places| Lines::of(&flat(places), Look::Tiles).shown;
        assert_eq!([0, 1, 4, 5, 12, 13, 40].map(tiles), [1, 1, 1, 2, 3, 3, 3]);
    }

    #[test]
    fn only_the_tall_lines_on_screen_are_counted() {
        let bear = Lines::of(&with_profiles_at(18, &[0, 4, 9, 15, 17]), Look::Bear);
        assert_eq!(bear.tall.len(), 6);
        assert_eq!(bear.shown, 4);
        assert_eq!(bear.tall_shown(), 3);

        let tiles = Lines::of(&with_profiles_at(16, &[0, 14]), Look::Tiles);
        assert_eq!(tiles.shown, 3);
        assert_eq!(tiles.tall_shown(), 1);
    }
}
