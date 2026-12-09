use crate::platform::{Appearance, Current, Shape};

/// Dark, blended and see-through, with the tone laid as milky as over Acrylic.
impl Appearance for Current {
    fn light_windows(&self) -> bool {
        false
    }

    fn see_through(&self) -> bool {
        true
    }

    fn tint(&self) -> f32 {
        0.77
    }

    fn accent(&self) -> Option<[f32; 3]> {
        None
    }

    fn shape(&self) -> Shape {
        Shape::of_this_desktop()
    }
}
