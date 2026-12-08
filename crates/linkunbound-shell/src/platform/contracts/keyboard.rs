pub trait Keyboard {
    /// What feeds `on-mac` today.
    const COMMAND_IS_META: bool;

    fn shift_is_down(&self) -> bool;

    fn digit_behind(&self, typed: char) -> Option<u32>;

    /// The picker went away: what was heard of the keys held is no longer known. Where
    /// `shift_is_down` asks the system each time there is nothing to forget.
    fn keys_let_go(&self) {}
}
