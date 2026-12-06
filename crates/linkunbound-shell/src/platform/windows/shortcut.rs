use crate::platform::{Claim, Current, Shortcut};

impl Shortcut for Current {
    fn claim(&self, wanted: Option<&str>, _asked: bool) -> Claim {
        crate::hotkey::claim(wanted)
    }

    fn settled(&self) -> Option<Claim> {
        None
    }

    fn pressed(&self) -> bool {
        crate::hotkey::pressed()
    }
}
