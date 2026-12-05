//! The window, the pointer and the keyboard, with no compositor asked: every answer keeps the picker open.

use linkunbound_core::Origin;

pub fn windows_are_light() -> bool {
    false
}

pub fn reduces_transparency() -> bool {
    false
}

pub fn wear_glass(_view: isize, _dark: bool, _corner: f64) -> bool {
    false
}

pub fn take_off_glass(_view: isize) {}

pub fn keep_off_the_taskbar(_view: isize, _corner: f64) {}

pub fn tuck_beside(_view: isize, _picker: isize, _under: bool) {}

pub fn take_the_keyboard(_view: isize) {}

/// Always in front: a picker is never dismissed for a focus loss nobody reports.
pub fn is_in_front(_view: isize) -> bool {
    true
}

pub fn front_is_ours() -> bool {
    true
}

pub fn front_application() -> isize {
    0
}

pub fn let_whoever_opens_next_come_forward() {}

pub fn cursor() -> Option<(i32, i32)> {
    None
}

pub fn work_area_at(_x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
    None
}

pub fn shift_is_down() -> bool {
    false
}

/// The digit printed on the key, one to nine, with no layout asked.
pub fn digit_behind(typed: char) -> Option<u32> {
    typed.to_digit(10).filter(|d| (1..=9).contains(d))
}

pub fn source_app() -> Option<Origin> {
    None
}

pub fn copy_text(_text: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_look_is_dark_and_see_through_and_no_glass_is_worn() {
        assert!(!windows_are_light());
        assert!(!reduces_transparency());
        assert!(!wear_glass(1, true, 14.0));
        take_off_glass(1);
        keep_off_the_taskbar(1, 14.0);
        tuck_beside(1, 2, true);
    }

    #[test]
    fn the_picker_holds_the_front_over_no_application() {
        take_the_keyboard(1);
        let_whoever_opens_next_come_forward();
        for view in [0, 1, 7] {
            assert!(is_in_front(view));
        }
        assert!(front_is_ours());
        assert_eq!(front_application(), 0);
    }

    #[test]
    fn nothing_is_placed_copied_or_traced_and_shift_is_never_down() {
        assert_eq!(cursor(), None);
        assert_eq!(work_area_at(10, 10), None);
        assert!(!shift_is_down());
        assert_eq!(source_app(), None);
        assert!(!copy_text("a"));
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
}
