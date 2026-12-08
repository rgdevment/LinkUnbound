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
