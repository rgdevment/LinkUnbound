pub trait Focus {
    const TAKES_THE_FRONT_BACK: bool;
    /// A constant, not a method another system would leave empty without anyone knowing.
    const YIELDS_AFTER_A_NOTICE: bool;

    fn take_the_keyboard(&self, window: isize);

    fn is_in_front(&self, window: isize) -> bool;

    fn front_is_ours(&self) -> bool;

    fn front_window(&self) -> isize;

    fn let_whoever_opens_next_come_forward(&self);
}
