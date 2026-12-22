//! Where the keys land among the destinations, stepping over what cannot be chosen now: in
//! private, a browser that opens no private windows.

use crate::next_row;

/// The next row that can be chosen, `by` rows along or `by` cards with `by_card`. A line of cards
/// with none to give is stepped over whole. Stays put when nothing else can be chosen.
#[must_use]
pub fn next_open_row(cards: &[usize], open: &[bool], at: i32, by: i32, by_card: bool) -> i32 {
    let is_open = |row: i32| {
        usize::try_from(row)
            .ok()
            .and_then(|row| open.get(row))
            .copied()
            .unwrap_or(false)
    };
    let mut landed = at;
    for _ in 0..cards.len() {
        landed = next_row(cards, landed, by, by_card);
        if is_open(landed) {
            return landed;
        }
        if by_card && let Some(beside) = nearest_on_the_line(cards, open, landed, by) {
            return beside;
        }
    }
    at
}

fn nearest_on_the_line(cards: &[usize], open: &[bool], landed: i32, by: i32) -> Option<i32> {
    let columns = usize::try_from(by.unsigned_abs()).ok().filter(|&c| c > 0)?;
    let wanted = *cards.get(usize::try_from(landed).ok()?)?;
    let mut last = None;
    cards
        .iter()
        .zip(open)
        .enumerate()
        .filter(|&(_, (&card, &open))| {
            let heads = last.replace(card) != Some(card);
            heads && open && card / columns == wanted / columns
        })
        .min_by_key(|&(_, (&card, _))| card.abs_diff(wanted))
        .and_then(|(row, _)| i32::try_from(row).ok())
}

/// The first destination that can be chosen, or the last. `at` when there is none.
#[must_use]
pub fn edge_row(open: &[bool], last: bool, at: i32) -> i32 {
    let found = if last {
        open.iter().rposition(|&open| open)
    } else {
        open.iter().position(|&open| open)
    };
    found.and_then(|row| i32::try_from(row).ok()).unwrap_or(at)
}

/// Whether a step up has no destination above to land on: `across` is how many cards lie side by
/// side, or 0 where the rows are walked one by one.
#[must_use]
pub fn at_the_top(cards: &[usize], open: &[bool], at: i32, across: usize) -> bool {
    let Ok(row) = usize::try_from(at) else {
        return true;
    };
    let above = match cards.get(row) {
        Some(&card) if across > 0 => cards
            .iter()
            .take_while(|&&other| other / across < card / across)
            .count(),
        _ => row,
    };
    !open.iter().take(above).any(|&open| open)
}

#[cfg(test)]
mod tests {
    use super::{at_the_top, edge_row, next_open_row};
    use crate::next_row;

    const CARDS: [usize; 9] = [0, 0, 1, 2, 3, 3, 4, 5, 6];

    #[test]
    fn with_everything_open_the_steps_are_the_ones_of_always() {
        let open = [true; 9];
        for at in -1..9 {
            for (by, by_card) in [(1, false), (-1, false), (3, true), (-3, true)] {
                assert_eq!(
                    next_open_row(&CARDS, &open, at, by, by_card),
                    next_row(&CARDS, at, by, by_card),
                    "{at} by {by}, cards {by_card}"
                );
            }
        }
    }

    #[test]
    fn a_step_skips_what_cannot_be_chosen_both_ways_and_around() {
        let cards = [0, 1, 2, 3];
        let open = [false, true, false, true];
        assert_eq!(next_open_row(&cards, &open, 1, 1, false), 3);
        assert_eq!(next_open_row(&cards, &open, 3, 1, false), 1);
        assert_eq!(next_open_row(&cards, &open, 3, -1, false), 1);
        assert_eq!(next_open_row(&cards, &open, 1, -1, false), 3);
        assert_eq!(next_open_row(&cards, &open, 0, 1, false), 1);
    }

    #[test]
    fn a_step_by_line_lands_beside_the_card_that_cannot_be_chosen() {
        let cards = [0, 1, 2, 3, 4, 5];
        let open = [true, true, true, false, false, true];
        assert_eq!(next_open_row(&cards, &open, 0, 3, true), 5);
        let none_below = [true, true, true, false, false, false];
        assert_eq!(next_open_row(&cards, &none_below, 1, 3, true), 1);
    }

    #[test]
    fn with_nothing_to_choose_the_keys_stay_where_they_are() {
        assert_eq!(next_open_row(&[0, 1], &[false, false], 0, 1, false), 0);
        assert_eq!(next_open_row(&[0, 1], &[false, false], 1, 3, true), 1);
        assert_eq!(next_open_row(&[], &[], -1, 1, false), -1);
        assert_eq!(edge_row(&[false, false], true, 1), 1);
    }

    #[test]
    fn the_edges_are_the_first_and_the_last_that_can_be_chosen() {
        assert_eq!(edge_row(&[true, true, true], false, 1), 0);
        assert_eq!(edge_row(&[true, true, true], true, 1), 2);
        assert_eq!(edge_row(&[false, true, true, false], false, 2), 1);
        assert_eq!(edge_row(&[false, true, true, false], true, 1), 2);
    }

    #[test]
    fn the_top_is_the_first_row_or_any_card_of_the_first_line() {
        let open = [true; 9];
        assert!(at_the_top(&CARDS, &open, 0, 0));
        assert!(!at_the_top(&CARDS, &open, 1, 0));
        for at in 0..4 {
            assert!(at_the_top(&CARDS, &open, at, 3), "{at}");
        }
        assert!(!at_the_top(&CARDS, &open, 4, 3));
        assert!(at_the_top(&[], &[], -1, 0));
    }

    #[test]
    fn what_cannot_be_chosen_above_does_not_hide_the_top() {
        assert!(at_the_top(&[0, 1, 2], &[false, true, true], 1, 0));
        assert!(!at_the_top(&[0, 1, 2], &[false, true, true], 2, 0));
        let open = [false, false, false, true];
        assert!(at_the_top(&[0, 1, 2, 3], &open, 3, 3));
    }
}
