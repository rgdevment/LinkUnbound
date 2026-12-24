/// On macOS some methods take the view and some the window; each adapter says which.
/// The defaults are what every Unix does today: nothing, since only DWM rounds and blends
/// a window it is told to.
pub trait Dressing {
    /// The corner the material is cut to is the picker's own, not the one the system rounds to.
    const ROUNDS_ITS_OWN_CORNER: bool;

    fn native_glass(&self) -> bool;

    fn wear_glass(&self, window: isize, dark: bool, corner: f64) -> bool;

    fn take_off_glass(&self, window: isize);

    fn wear_solid(&self, _window: isize, _dark: bool) {}

    fn system_rounds(&self) -> bool {
        false
    }

    fn keep_see_through(&self, _window: isize) {}

    fn keep_off_the_taskbar(&self, window: isize, corner: f64);

    fn never_activates(&self, _window: isize) {}

    /// Whether a window with no handle yet will have one before it shows, so it can wait for it to
    /// be dressed. Wayland makes it only on showing.
    fn makes_windows_before_showing(&self) -> bool {
        false
    }

    fn stack(&self, head: isize, paws: isize, picker: isize);

    /// The bear is windows of its own beside the picker, so it shows only where they can be placed.
    fn shows_the_bear(&self) -> bool {
        true
    }
}
