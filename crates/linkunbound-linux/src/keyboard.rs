//! What the keyboard says beyond the text, with no layout asked.

pub fn shift_is_down() -> bool {
    false
}

/// The digit printed on the key, one to nine, with no layout asked.
pub fn digit_behind(typed: char) -> Option<u32> {
    typed.to_digit(10).filter(|d| (1..=9).contains(d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shift_is_never_down() {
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
}
