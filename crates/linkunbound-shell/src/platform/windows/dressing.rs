use crate::platform::{Current, Dressing};

/// The one adapter with conditions of its own: Windows 10, with no Acrylic and no rounded
/// corners, must not be asked to take off or paint what it never had.
impl Dressing for Current {
    const ROUNDS_ITS_OWN_CORNER: bool = false;

    fn native_glass(&self) -> bool {
        // A debug build can be told to paint, to see on Windows 11 what Windows 10 shows.
        let painted = linkunbound_core::debug_switch("NO_ACRYLIC");
        linkunbound_win::acrylic_is_available() && !painted
    }

    fn wear_glass(&self, window: isize, dark: bool, _corner: f64) -> bool {
        linkunbound_win::wear_acrylic(window, dark)
    }

    fn take_off_glass(&self, window: isize) {
        if self.native_glass() {
            linkunbound_win::take_off_acrylic(window);
        }
    }

    fn wear_solid(&self, window: isize, dark: bool) {
        if self.system_rounds() {
            linkunbound_win::wear_solid(window, dark);
        }
    }

    fn system_rounds(&self) -> bool {
        linkunbound_win::dwm_rounds_corners()
    }

    fn keep_see_through(&self, window: isize) {
        linkunbound_win::keep_see_through(window);
    }

    fn keep_off_the_taskbar(&self, window: isize, _corner: f64) {
        linkunbound_win::keep_off_the_taskbar(window);
        linkunbound_win::follow_the_scale(window);
    }

    fn never_activates(&self, window: isize) {
        linkunbound_win::never_activates(window);
    }

    fn stack(&self, head: isize, paws: isize, picker: isize) {
        for window in [head, paws] {
            linkunbound_win::keep_see_through(window);
            linkunbound_win::keep_off_the_taskbar(window);
            linkunbound_win::never_activates(window);
            linkunbound_win::follow_the_scale(window);
        }
        linkunbound_win::tuck_under(head, picker);
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, WindowsLike};
    use crate::platform::{Current, Dressing};

    #[test]
    fn windows_cuts_the_material_to_the_corner_dwm_rounds_like_its_double() {
        const { assert!(!<Current as Dressing>::ROUNDS_ITS_OWN_CORNER) };
        assert_eq!(
            <Current as Dressing>::ROUNDS_ITS_OWN_CORNER,
            <fake::System<WindowsLike> as Dressing>::ROUNDS_ITS_OWN_CORNER
        );
    }

    /// The conditions are the machine's own: Acrylic where it is there and not switched off,
    /// rounded corners where DWM draws them. With no window behind the handle, taking off and
    /// painting ask nothing of a machine that lacks them, and nothing breaks on one that has them.
    #[test]
    fn the_material_and_the_corners_are_what_the_machine_has() {
        assert_eq!(
            Current.native_glass(),
            linkunbound_win::acrylic_is_available()
                && !linkunbound_core::debug_switch("NO_ACRYLIC")
        );
        assert_eq!(
            Current.system_rounds(),
            linkunbound_win::dwm_rounds_corners()
        );
        Current.take_off_glass(0);
        Current.wear_solid(0, true);
        Current.wear_solid(0, false);
        Current.keep_see_through(0);
        Current.keep_off_the_taskbar(0, 14.0);
        Current.never_activates(0);
        Current.stack(0, 0, 0);
        assert!(!Current.wear_glass(0, true, 8.0), "no window, no material");
    }
}
