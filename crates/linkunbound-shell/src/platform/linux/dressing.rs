use crate::platform::{Current, Dressing};

/// No material: the painted sheet with its own shadow, and windows left as they are.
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

    fn stack(&self, head: isize, paws: isize, picker: isize) {
        linkunbound_linux::tuck_beside(head, picker, true);
        linkunbound_linux::tuck_beside(paws, picker, false);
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
}
