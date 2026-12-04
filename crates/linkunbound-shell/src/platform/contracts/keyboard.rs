pub trait Keyboard {
    /// What feeds `on-mac` today.
    const COMMAND_IS_META: bool;

    fn shift_is_down(&self) -> bool;

    fn digit_behind(&self, typed: char) -> Option<u32>;
}
