use crate::platform::Keyboard;
use linkunbound_platform::System;
use slint::winit_030::winit::event::WindowEvent;

pub(super) fn heard(_event: &WindowEvent) {}

impl Keyboard for System {
    const COMMAND_IS_META: bool = false;

    fn shift_is_down(&self) -> bool {
        linkunbound_linux::shift_is_down()
    }

    fn digit_behind(&self, typed: char) -> Option<u32> {
        linkunbound_linux::digit_behind(typed)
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
