use crate::platform::{Current, Dressing};

/// Vibrancy is there on every macOS the app runs on, Liquid Glass from 26; only the person
/// asking for less transparency sends the picker back to its painted sheet. Every method takes
/// the view.
impl Dressing for Current {
    const ROUNDS_ITS_OWN_CORNER: bool = true;

    fn native_glass(&self) -> bool {
        !linkunbound_mac::reduces_transparency()
    }

    fn wear_glass(&self, view: isize, dark: bool, corner: f64) -> bool {
        linkunbound_mac::wear_glass(view, dark, corner)
    }

    fn take_off_glass(&self, view: isize) {
        linkunbound_mac::take_off_glass(view);
    }

    fn keep_off_the_taskbar(&self, view: isize, corner: f64) {
        linkunbound_mac::keep_off_the_taskbar(view, corner);
    }

    fn stack(&self, head: isize, paws: isize, picker: isize) {
        linkunbound_mac::tuck_beside(head, picker, true);
        linkunbound_mac::tuck_beside(paws, picker, false);
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, MacLike};
    use crate::platform::{Current, Dressing};

    #[test]
    fn macos_cuts_the_material_to_the_pickers_own_corner_like_its_double() {
        const { assert!(<Current as Dressing>::ROUNDS_ITS_OWN_CORNER) };
        assert_eq!(
            <Current as Dressing>::ROUNDS_ITS_OWN_CORNER,
            <fake::System<MacLike> as Dressing>::ROUNDS_ITS_OWN_CORNER
        );
    }

    /// The system never rounds nor paints a window for the picker, and a view that is not there
    /// is left alone.
    #[test]
    fn macos_leaves_what_only_windows_does_and_a_missing_view_alone() {
        assert!(!Current.system_rounds());
        assert_eq!(
            Current.native_glass(),
            !linkunbound_mac::reduces_transparency()
        );
        Current.wear_solid(0, true);
        Current.keep_see_through(0);
        Current.never_activates(0);
        Current.take_off_glass(0);
        Current.keep_off_the_taskbar(0, 14.0);
        Current.stack(0, 0, 0);
        assert!(!Current.wear_glass(0, true, 14.0));
    }
}
