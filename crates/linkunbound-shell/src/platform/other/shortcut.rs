use crate::platform::{Claim, Current, Shortcut};

impl Shortcut for Current {
    fn claim(&self, wanted: Option<&str>, _asked: bool) -> Claim {
        if wanted.is_some() {
            Claim::Unsupported
        } else {
            Claim::Off
        }
    }

    fn settled(&self) -> Option<Claim> {
        None
    }

    fn pressed(&self) -> bool {
        false
    }
}
