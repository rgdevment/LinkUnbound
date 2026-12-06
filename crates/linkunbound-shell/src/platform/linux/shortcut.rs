use crate::platform::{Claim, Current, Shortcut};

/// X11's registration for now on every session; the portal on Wayland comes in here alone.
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

#[cfg(test)]
mod tests {
    use crate::platform::{Current, conformance};

    #[test]
    fn it_keeps_the_shortcut_contract() {
        conformance::shortcut(&Current);
    }
}
