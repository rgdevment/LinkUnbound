/// On macOS some methods take the view and some the window; each adapter says which.
pub trait Dressing {
    const ROUNDS_ITS_OWN_CORNER: bool;

    fn native_glass(&self) -> bool;

    fn wear_glass(&self, window: isize, dark: bool, corner: f64) -> bool;

    fn take_off_glass(&self, window: isize);

    fn wear_solid(&self, window: isize, dark: bool);

    fn system_rounds(&self) -> bool;

    fn keep_see_through(&self, window: isize);

    fn keep_off_the_taskbar(&self, window: isize, corner: f64);

    fn never_activates(&self, window: isize);

    fn stack(&self, head: isize, paws: isize, picker: isize);
}
