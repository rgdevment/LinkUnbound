//! A window goes where the screen was measured: in points on a system that places in points, in
//! physical pixels elsewhere. Both branches compile everywhere, since Slint takes either.

use crate::platform::Placing;
use slint::{LogicalPosition, LogicalSize, PhysicalPosition, WindowPosition, WindowSize};

/// What one logical pixel measures in the units a window is placed in.
#[must_use]
pub fn scale<P: Placing>(factor: f32) -> f32 {
    if P::IN_POINTS { 1.0 } else { factor }
}

/// Where the system says a window is, in the units it is placed in.
#[must_use]
pub fn placed<P: Placing>(at: PhysicalPosition, factor: f32) -> (i32, i32) {
    if P::IN_POINTS {
        let at = at.to_logical(factor);
        (at.x.round() as i32, at.y.round() as i32)
    } else {
        (at.x, at.y)
    }
}

/// The size, if the system takes it here, and the spot. Where windows are placed in points the
/// size goes first: AppKit keeps a window's bottom edge when Slint resizes it later, which would
/// sink the head of a smaller pose into the picker.
#[must_use]
pub fn spot<P: Placing>(
    (x, y): (i32, i32),
    size: Option<(f32, f32)>,
) -> (Option<WindowSize>, WindowPosition) {
    if P::IN_POINTS {
        (
            size.map(|(wide, tall)| LogicalSize::new(wide, tall).into()),
            LogicalPosition::new(x as f32, y as f32).into(),
        )
    } else {
        (None, PhysicalPosition::new(x, y).into())
    }
}

pub fn put<P: Placing>(window: &slint::Window, at: (i32, i32), size: Option<(f32, f32)>) {
    let (size, at) = spot::<P>(at, size);
    if let Some(size) = size {
        window.set_size(size);
    }
    window.set_position(at);
}

#[cfg(test)]
mod tests {
    use super::{placed, put, scale, spot};
    use crate::platform::Placing;
    use crate::platform::fake::{MacLike, OtherLike, System, WindowsLike};
    use slint::{LogicalPosition, LogicalSize, PhysicalPosition, WindowPosition, WindowSize};

    type InPoints = System<MacLike>;

    fn in_pixels<P: crate::platform::fake::Profile>() {
        assert!(!<System<P> as Placing>::IN_POINTS);
        assert!((scale::<System<P>>(1.5) - 1.5).abs() < f32::EPSILON);
        assert_eq!(
            placed::<System<P>>(PhysicalPosition::new(301, -45), 1.5),
            (301, -45)
        );
        assert_eq!(
            spot::<System<P>>((301, -45), Some((92.0, 66.0))),
            (
                None,
                WindowPosition::Physical(PhysicalPosition::new(301, -45))
            )
        );
    }

    #[test]
    fn a_system_that_places_in_pixels_keeps_them_and_leaves_the_size_alone() {
        in_pixels::<WindowsLike>();
        in_pixels::<OtherLike>();
    }

    #[test]
    fn a_system_that_places_in_points_halves_a_retina_position_and_sizes_first() {
        assert!((scale::<InPoints>(2.0) - 1.0).abs() < f32::EPSILON);
        assert_eq!(
            placed::<InPoints>(PhysicalPosition::new(301, -45), 2.0),
            (151, -23)
        );
        assert_eq!(
            spot::<InPoints>((150, -22), Some((92.0, 66.0))),
            (
                Some(WindowSize::Logical(LogicalSize::new(92.0, 66.0))),
                WindowPosition::Logical(LogicalPosition::new(150.0, -22.0))
            )
        );
        assert_eq!(
            spot::<InPoints>((150, -22), None),
            (
                None,
                WindowPosition::Logical(LogicalPosition::new(150.0, -22.0))
            )
        );
    }

    #[test]
    fn a_window_put_in_points_takes_its_size_there() {
        i_slint_backend_testing::init_no_event_loop();
        let notice = crate::Notice::new().expect("a notice");
        let window = slint::ComponentHandle::window(&notice);
        put::<InPoints>(window, (10, 20), Some((120.0, 80.0)));
        assert_eq!(
            window.size().to_logical(window.scale_factor()),
            LogicalSize::new(120.0, 80.0)
        );
        put::<System<WindowsLike>>(window, (30, 40), None);
        assert_eq!(
            window.size().to_logical(window.scale_factor()),
            LogicalSize::new(120.0, 80.0)
        );
    }
}
