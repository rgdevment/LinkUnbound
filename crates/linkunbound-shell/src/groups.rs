//! A browser's profiles gathered on its card: where each row is drawn and where the arrows lead.
//!
//! The rows stay flat, in the order of their keys; only where they are drawn changes.

use slint::{ComponentHandle, Model};

use crate::{Listed, Look, Picker};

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
        let cards: Vec<usize> = window
            .get_rows()
            .iter()
            .map(|row| usize::try_from(row.card).unwrap_or(0))
            .collect();
        next_row(&cards, window.get_chosen_at(), by, by_card)
    });
}

#[cfg(test)]
mod tests {
    use super::{Spot, browsers, grouped, next_row, places, spots, steer};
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
    fn keys_waits_with_its_first_row_chosen_and_the_others_with_none() {
        let window = picker();
        let words = english();
        let rows = catalogue();
        window.set_look(Look::Keys);
        dress(&window, &words, "https://example.com", None, &rows);
        assert_eq!(window.get_chosen_at(), 0);
        window.set_look(Look::Bear);
        dress(&window, &words, "https://example.com", None, &rows);
        assert_eq!(window.get_chosen_at(), -1);
        window.set_look(Look::Keys);
        dress(&window, &words, "https://example.com", None, &[]);
        assert_eq!(window.get_chosen_at(), -1);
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
}
