/// The stand-in `is_in_front` and `take_the_keyboard` get where the system names no window.
pub const NO_WINDOW: isize = 0;

pub trait Focus {
    const TAKES_THE_FRONT_BACK: bool;
    /// A constant, not a method another system would leave empty without anyone knowing.
    const YIELDS_AFTER_A_NOTICE: bool;
    /// Where the system names no window to ask about (Wayland), whether the picker's own focus is
    /// still heard: `is_in_front` then answers for `NO_WINDOW` with that focus alone.
    const HEARS_ITS_OWN_FOCUS: bool;

    fn take_the_keyboard(&self, window: isize);

    fn is_in_front(&self, window: isize) -> bool;

    fn front_is_ours(&self) -> bool;

    fn front_window(&self) -> isize;

    fn let_whoever_opens_next_come_forward(&self);

    /// The leave to take the front the short process was started with, sent on with the link.
    fn token_we_came_with(&self) -> Option<String>;

    /// The resident keeps the token that came with a link for the window it shows next.
    fn keep_for_the_next_window(&self, token: String);

    /// The leave handed to the browser chosen, so it comes up in front.
    fn token_for_whoever_opens_next(&self) -> Option<String>;

    /// Where the leave for the browser has to be asked of the window itself.
    fn picker_is_up(&self, _window: &slint::Window) {}

    /// Whether the picker just chosen from has to stay up, unseen and with the keyboard, until
    /// the browser it handed a leave to comes forward: where the compositor honours the leave
    /// only while the window it names still holds the keyboard.
    fn holds_the_picker_for_the_browser(&self) -> bool {
        false
    }

    /// The picker is held unseen, or let go: the keys it hears meanwhile choose nothing.
    fn picker_held(&self, _held: bool) {}

    /// Whether the browser a rule opens is started only once the notice holds the keyboard: where
    /// the compositor gives a new window the keyboard and honours a leave only from the window
    /// holding it, the notice takes it from the app the link came from, and that app's leave dies.
    fn the_browser_waits_for_the_notice(&self) -> bool {
        false
    }

    /// The notice holds the keyboard: the leave it lends goes to the browser started next.
    fn notice_lends_its_focus(&self, _window: &slint::Window) {}
}
