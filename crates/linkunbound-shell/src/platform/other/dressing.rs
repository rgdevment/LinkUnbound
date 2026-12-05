use crate::platform::{Current, Dressing};

/// No material: the painted sheet with its own shadow, and windows left as they are.
impl Dressing for Current {
    const ROUNDS_ITS_OWN_CORNER: bool = false;

    fn native_glass(&self) -> bool {
        false
    }

    fn wear_glass(&self, _window: isize, _dark: bool, _corner: f64) -> bool {
        false
    }

    fn take_off_glass(&self, _window: isize) {}

    fn keep_off_the_taskbar(&self, _window: isize, _corner: f64) {}

    fn stack(&self, _head: isize, _paws: isize, _picker: isize) {}
}
