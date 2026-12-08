use crate::platform::{Current, Focus};

/// Always in front: a picker is never dismissed for a focus loss nobody reports.
impl Focus for Current {
    const TAKES_THE_FRONT_BACK: bool = false;
    const YIELDS_AFTER_A_NOTICE: bool = false;
    const HEARS_ITS_OWN_FOCUS: bool = false;

    fn take_the_keyboard(&self, _window: isize) {}

    fn is_in_front(&self, _window: isize) -> bool {
        true
    }

    fn front_is_ours(&self) -> bool {
        true
    }

    fn front_window(&self) -> isize {
        0
    }

    fn let_whoever_opens_next_come_forward(&self) {}

    /// Nothing travels with the link: the front window says where it came from.
    fn token_we_came_with(&self) -> Option<String> {
        None
    }

    fn keep_for_the_next_window(&self, _token: String) {}

    fn token_for_whoever_opens_next(&self) -> Option<String> {
        None
    }
}
