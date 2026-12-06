//! What the picker's window heard of the keyboard, kept on the thread that runs Slint and asks.

use std::cell::Cell;

thread_local! {
    static SHIFT: Cell<bool> = const { Cell::new(false) };
    static DIGIT_KEY: Cell<Option<u32>> = const { Cell::new(None) };
}

pub fn shift_is_down() -> bool {
    SHIFT.get()
}

/// The physical key wins, so `&` on AZERTY is a one; with none down, a plain digit is a digit.
pub fn digit_behind(typed: char) -> Option<u32> {
    DIGIT_KEY
        .get()
        .or_else(|| typed.to_digit(10).filter(|d| (1..=9).contains(d)))
}

pub fn shift_changed(down: bool) {
    SHIFT.set(down);
}

pub fn key_pressed(digit: Option<u32>) {
    DIGIT_KEY.set(digit.filter(|d| (1..=9).contains(d)));
}

pub fn key_released(digit: Option<u32>) {
    if digit.is_some() && DIGIT_KEY.get() == digit {
        DIGIT_KEY.set(None);
    }
}

pub fn keyboard_lost() {
    SHIFT.set(false);
    DIGIT_KEY.set(None);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_is_up_until_heard() {
        assert!(!shift_is_down());
    }

    #[test]
    fn only_the_digits_one_to_nine_pick_a_browser() {
        for digit in 1..=9u32 {
            let typed = char::from_digit(digit, 10).expect("a digit");
            assert_eq!(digit_behind(typed), Some(digit));
        }
        for typed in ['0', '!', 'a', '١'] {
            assert_eq!(digit_behind(typed), None);
        }
    }

    #[test]
    fn the_physical_key_wins_over_the_typed_character_on_azerty() {
        key_pressed(Some(1));
        assert_eq!(digit_behind('&'), Some(1));
        assert_eq!(digit_behind('7'), Some(1));
    }

    #[test]
    fn releasing_another_key_keeps_the_digit() {
        key_pressed(Some(3));
        key_released(Some(4));
        key_released(None);
        assert_eq!(digit_behind('x'), Some(3));
    }

    #[test]
    fn releasing_the_same_key_forgets_the_digit() {
        key_pressed(Some(3));
        key_released(Some(3));
        assert_eq!(digit_behind('x'), None);
    }

    #[test]
    fn pressing_a_key_that_is_no_digit_forgets_the_digit() {
        key_pressed(Some(5));
        key_pressed(None);
        assert_eq!(digit_behind('x'), None);
        assert_eq!(digit_behind('2'), Some(2));
    }

    #[test]
    fn losing_the_keyboard_clears_shift_and_the_digit() {
        shift_changed(true);
        key_pressed(Some(6));
        keyboard_lost();
        assert!(!shift_is_down());
        assert_eq!(digit_behind('x'), None);
    }

    #[test]
    fn a_physical_zero_or_ten_is_not_a_digit_key() {
        for out_of_range in [0, 10, u32::MAX] {
            key_pressed(Some(out_of_range));
            assert_eq!(digit_behind('x'), None, "{out_of_range}");
            assert_eq!(digit_behind('4'), Some(4), "{out_of_range}");
        }
    }

    #[test]
    fn shift_follows_what_was_last_heard() {
        shift_changed(true);
        assert!(shift_is_down());
        shift_changed(true);
        assert!(shift_is_down());
        shift_changed(false);
        assert!(!shift_is_down());
    }

    #[test]
    fn shift_and_the_digit_are_kept_apart() {
        shift_changed(true);
        key_pressed(Some(2));
        key_released(Some(2));
        assert!(shift_is_down());
        key_pressed(Some(2));
        shift_changed(false);
        assert_eq!(digit_behind('x'), Some(2));
    }
}
