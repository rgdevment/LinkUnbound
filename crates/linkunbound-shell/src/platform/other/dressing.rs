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
