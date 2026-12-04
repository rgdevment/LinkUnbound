use crate::platform::Keyboard;
use linkunbound_platform::System;

impl Keyboard for System {
    const COMMAND_IS_META: bool = false;

    fn shift_is_down(&self) -> bool {
        linkunbound_win::shift_is_down()
    }

    fn digit_behind(&self, typed: char) -> Option<u32> {
        linkunbound_win::digit_behind(typed)
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{Keyboard, conformance};
    use linkunbound_platform::System;

    #[test]
    fn the_keyboard_answers_as_the_contract_says() {
        conformance::keyboard(&System);
        const { assert!(!<System as Keyboard>::COMMAND_IS_META) };
    }
}
