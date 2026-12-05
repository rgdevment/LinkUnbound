use crate::platform::Keyboard;
use linkunbound_platform::System;

impl Keyboard for System {
    const COMMAND_IS_META: bool = false;

    fn shift_is_down(&self) -> bool {
        false
    }

    fn digit_behind(&self, typed: char) -> Option<u32> {
        typed.to_digit(10).filter(|d| (1..=9).contains(d))
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Keyboard, conformance};
    use linkunbound_platform::System;

    #[test]
    fn no_shift_and_a_plain_digit_where_no_machine_is_asked() {
        conformance::keyboard(&System);
        const { assert!(!<System as Keyboard>::COMMAND_IS_META) };
        assert!(!System.shift_is_down());
        assert_eq!(System.digit_behind('!'), None);
        for digit in 1..=9u32 {
            let typed = char::from_digit(digit, 10).expect("a digit");
            assert_eq!(System.digit_behind(typed), Some(digit));
        }
    }
}
