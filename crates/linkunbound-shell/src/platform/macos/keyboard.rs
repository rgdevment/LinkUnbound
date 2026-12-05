use crate::platform::Keyboard;
use linkunbound_platform::System;

impl Keyboard for System {
    const COMMAND_IS_META: bool = true;

    fn shift_is_down(&self) -> bool {
        linkunbound_mac::shift_is_down()
    }

    fn digit_behind(&self, typed: char) -> Option<u32> {
        linkunbound_mac::digit_behind(typed)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Keyboard, conformance};
    use linkunbound_platform::System;

    #[test]
    fn the_keyboard_answers_as_the_contract_says() {
        conformance::keyboard(&System);
        const { assert!(<System as Keyboard>::COMMAND_IS_META) };
    }

    /// With no key event in flight only a plain digit maps; a shifted one is left to the key code.
    #[test]
    fn a_digit_typed_without_a_key_event_is_still_a_digit() {
        for (typed, digit) in [
            ('1', Some(1)),
            ('9', Some(9)),
            ('0', None),
            ('a', None),
            ('!', None),
        ] {
            assert_eq!(System.digit_behind(typed), digit, "{typed}");
        }
    }
}
