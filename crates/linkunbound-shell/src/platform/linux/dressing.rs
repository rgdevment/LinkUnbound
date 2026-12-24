use crate::platform::{Current, Dressing};

/// No material: the painted sheet with its own shadow; X11 alone lets a window be kept off the taskbar or stacked.
impl Dressing for Current {
    const ROUNDS_ITS_OWN_CORNER: bool = false;

    fn native_glass(&self) -> bool {
        false
    }

    fn wear_glass(&self, window: isize, dark: bool, corner: f64) -> bool {
        linkunbound_linux::wear_glass(window, dark, corner)
    }

    fn take_off_glass(&self, window: isize) {
        linkunbound_linux::take_off_glass(window);
    }

    fn keep_off_the_taskbar(&self, window: isize, corner: f64) {
        linkunbound_linux::keep_off_the_taskbar(window, corner);
    }

    fn never_activates(&self, window: isize) {
        linkunbound_linux::dressing::never_activates(window);
    }

    fn makes_windows_before_showing(&self) -> bool {
        linkunbound_linux::session::current().x11_only_features()
    }

    fn stack(&self, head: isize, paws: isize, picker: isize) {
        linkunbound_linux::tuck_beside(head, picker, true);
        linkunbound_linux::tuck_beside(paws, picker, false);
    }

    fn shows_the_bear(&self) -> bool {
        linkunbound_linux::dressing::shows_the_bear()
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, Dressing};

    #[test]
    fn a_system_with_no_material_wears_none_and_leaves_windows_alone_like_its_double() {
        const { assert!(!<Current as Dressing>::ROUNDS_ITS_OWN_CORNER) };
        assert_eq!(
            <Current as Dressing>::ROUNDS_ITS_OWN_CORNER,
            <fake::System<OtherLike> as Dressing>::ROUNDS_ITS_OWN_CORNER
        );
        let double = fake::System::<OtherLike>::new();
        assert!(!Current.native_glass());
        assert_eq!(Current.native_glass(), double.native_glass());
        assert!(!Current.system_rounds());
        assert!(!Current.wear_glass(1, true, 14.0));
        Current.take_off_glass(1);
        Current.wear_solid(1, true);
        Current.keep_see_through(1);
        Current.keep_off_the_taskbar(1, 14.0);
        Current.never_activates(1);
        Current.stack(1, 2, 3);
    }

    #[test]
    fn only_x11_makes_a_window_before_it_shows() {
        assert_eq!(
            Current.makes_windows_before_showing(),
            linkunbound_linux::session::current().x11_only_features()
        );
    }

    #[test]
    fn the_bear_shows_exactly_where_the_linux_session_allows_x11_features() {
        assert_eq!(
            Current.shows_the_bear(),
            linkunbound_linux::session::current().x11_only_features()
        );
        assert_eq!(
            Current.shows_the_bear(),
            linkunbound_linux::dressing::shows_the_bear()
        );
    }

    #[test]
    fn a_double_with_no_x11_limits_always_shows_the_bear() {
        assert!(fake::System::<OtherLike>::new().shows_the_bear());
    }
}
