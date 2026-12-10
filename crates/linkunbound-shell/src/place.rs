const OFFSET: i32 = 12;
/// What the sheet leaves free at each edge of the screen when it has to shrink to fit.
const EDGE: f64 = 8.0;

#[derive(Debug, Clone, Copy)]
pub struct Bounds {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// What the picker was last placed with. A window learns its screen's scale late: on a hidden or
/// untouched one, only after it has been placed.
#[derive(Debug, Clone, Copy)]
pub struct Placed {
    pub pointer: (i32, i32),
    pub scale: f32,
    /// The corner it was put at.
    pub at: (i32, i32),
    /// The person took hold of it, which a click that moves nothing does too.
    pub grabbed: bool,
}

impl Placed {
    /// The pointer to place it by again, if the window's scale turned out to be another.
    /// Dragged off its corner, where it is now is the person's to keep. A pixel of play: a spot
    /// kept in points does not come back exact.
    #[must_use]
    pub fn again(self, scale: f32, now: (i32, i32)) -> Option<(i32, i32)> {
        let carried =
            self.grabbed && (now.0.abs_diff(self.at.0) > 1 || now.1.abs_diff(self.at.1) > 1);
        (!carried && (self.scale - scale).abs() > f32::EPSILON).then_some(self.pointer)
    }
}

/// Physical coordinates: on a mixed-DPI desktop, logical ones land the window
/// on the wrong screen.
#[must_use]
pub fn beside(cursor: (i32, i32), window: (i32, i32), screen: Bounds) -> (i32, i32) {
    let (cx, cy) = cursor;
    let (w, h) = window;

    let mut x = cx + OFFSET;
    if x + w > screen.x + screen.width {
        x = cx - w - OFFSET;
    }
    let mut y = cy + OFFSET;
    if y + h > screen.y + screen.height {
        y = cy - h - OFFSET;
    }

    inside((x, y), window, screen)
}

#[must_use]
pub fn centered(window: (i32, i32), screen: Bounds) -> (i32, i32) {
    let (w, h) = window;
    inside(
        (
            screen.x + (screen.width - w) / 2,
            screen.y + (screen.height - h) / 2,
        ),
        window,
        screen,
    )
}

/// The most the sheet may measure on a screen, in the logical pixels it is drawn in.
#[must_use]
#[allow(clippy::cast_possible_truncation)]
pub fn room(screen: Bounds, scale: f64) -> (f32, f32) {
    let scale = if scale > 0.0 { scale } else { 1.0 };
    let fit = |physical: i32| (f64::from(physical) / scale - 2.0 * EDGE).max(1.0) as f32;
    (fit(screen.width), fit(screen.height))
}

/// The window put so the point `middle` inside it lands on the cursor, kept on the screen.
#[must_use]
pub fn around(
    cursor: (i32, i32),
    middle: (i32, i32),
    window: (i32, i32),
    screen: Bounds,
) -> (i32, i32) {
    inside((cursor.0 - middle.0, cursor.1 - middle.1), window, screen)
}

fn inside((x, y): (i32, i32), (w, h): (i32, i32), screen: Bounds) -> (i32, i32) {
    let max_x = (screen.x + screen.width - w).max(screen.x);
    let max_y = (screen.y + screen.height - h).max(screen.y);
    (x.clamp(screen.x, max_x), y.clamp(screen.y, max_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Bounds = Bounds {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    const WINDOW: (i32, i32) = (364, 300);

    const PLACED: Placed = Placed {
        pointer: (600, 300),
        scale: 1.0,
        at: (612, 312),
        grabbed: false,
    };

    #[test]
    fn a_window_that_turns_out_to_be_at_another_scale_is_placed_by_the_same_pointer() {
        assert_eq!(PLACED.again(1.5, PLACED.at), Some((600, 300)));
        let at_150 = Placed {
            scale: 1.5,
            ..PLACED
        };
        assert_eq!(at_150.again(1.0, PLACED.at), Some((600, 300)));
    }

    #[test]
    fn at_the_scale_it_was_placed_with_it_stays_put() {
        assert_eq!(PLACED.again(1.0, PLACED.at), None);
    }

    #[test]
    fn dragged_to_another_screen_it_stays_where_the_person_left_it() {
        let grabbed = Placed {
            grabbed: true,
            ..PLACED
        };
        assert_eq!(grabbed.again(1.5, (2500, 312)), None);
        assert_eq!(grabbed.again(1.5, (612, 40)), None);
    }

    #[test]
    fn a_click_on_its_head_that_moved_nothing_leaves_it_free_to_be_placed_again() {
        let grabbed = Placed {
            grabbed: true,
            ..PLACED
        };
        assert_eq!(grabbed.again(1.5, (613, 311)), Some((600, 300)));
    }

    /// Windows moves a window of its own accord when the scale changes under it.
    #[test]
    fn a_window_nobody_took_hold_of_is_placed_again_wherever_it_ended_up() {
        assert_eq!(PLACED.again(1.5, (0, 0)), Some((600, 300)));
    }

    #[test]
    fn it_opens_just_off_the_pointer() {
        assert_eq!(beside((400, 300), WINDOW, SCREEN), (412, 312));
    }

    /// The flipped side is the mirror of the offset one, not merely somewhere that fits: the
    /// window has to hang off the pointer by the same gap on whichever side it opens.
    #[test]
    fn near_the_right_edge_it_flips_to_the_other_side() {
        assert_eq!(beside((1900, 300), WINDOW, SCREEN), (1524, 312));
    }

    #[test]
    fn near_the_bottom_it_opens_upwards() {
        assert_eq!(beside((400, 1070), WINDOW, SCREEN), (412, 758));
    }

    /// Fitting exactly is still fitting. Flipping here would send the window to the far side of
    /// the pointer every time it landed on the edge, which is where a maximised window puts it.
    #[test]
    fn a_window_that_ends_flush_with_the_edge_does_not_flip() {
        assert_eq!(beside((1544, 300), WINDOW, SCREEN), (1556, 312));
        assert_eq!(beside((400, 768), WINDOW, SCREEN), (412, 780));
    }

    /// The taskbar is outside the work area and the pointer can be on top of it, which puts the
    /// flipped window past the last row that is still visible. The clamp is what pulls it back,
    /// and without it the picker opens underneath the taskbar.
    #[test]
    fn the_pointer_on_the_taskbar_does_not_push_the_window_under_it() {
        let side_bar = Bounds {
            x: 0,
            y: 0,
            width: 1860,
            height: 1080,
        };
        assert_eq!(beside((1910, 300), WINDOW, side_bar), (1496, 312));

        let bottom_bar = Bounds {
            x: 0,
            y: 0,
            width: 1920,
            height: 1040,
        };
        assert_eq!(beside((400, 1075), WINDOW, bottom_bar), (412, 740));
    }

    #[test]
    fn a_corner_is_handled_on_both_axes_at_once() {
        assert_eq!(beside((1918, 1078), WINDOW, SCREEN), (1542, 766));
    }

    #[test]
    fn a_monitor_left_of_the_primary_keeps_its_own_coordinates() {
        let left = Bounds {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert_eq!(beside((-1000, 500), WINDOW, left), (-988, 512));
    }

    #[test]
    fn a_window_larger_than_the_screen_still_lands_inside_it() {
        let tiny = Bounds {
            x: 0,
            y: 0,
            width: 300,
            height: 200,
        };
        let (x, y) = beside((150, 100), WINDOW, tiny);
        assert_eq!((x, y), (0, 0));
        assert_eq!(centered(WINDOW, tiny), (0, 0));
    }

    #[test]
    fn centered_it_sits_in_the_middle_of_the_work_area() {
        assert_eq!(centered(WINDOW, SCREEN), (778, 390));
    }

    #[test]
    fn centered_on_another_monitor_it_stays_on_that_monitor() {
        let left = Bounds {
            x: -1920,
            y: 0,
            width: 1920,
            height: 1040,
        };
        assert_eq!(centered(WINDOW, left), (-1142, 370));
    }

    #[test]
    fn the_room_is_the_screen_in_logical_pixels_less_an_edge_each_side() {
        assert_eq!(room(SCREEN, 1.0), (1904.0, 1064.0));
        assert_eq!(room(SCREEN, 1.5), (1264.0, 704.0));
    }

    #[test]
    fn a_scale_that_is_not_positive_counts_as_one() {
        assert_eq!(room(SCREEN, 0.0), room(SCREEN, 1.0));
        assert_eq!(room(SCREEN, -2.0), room(SCREEN, 1.0));
    }

    #[test]
    fn a_tiny_screen_still_leaves_one_pixel() {
        let tiny = Bounds {
            x: 0,
            y: 0,
            width: 10,
            height: 0,
        };
        assert_eq!(room(tiny, 1.0), (1.0, 1.0));
    }

    #[test]
    fn around_puts_the_middle_of_the_window_on_the_cursor() {
        assert_eq!(
            around((800, 500), (210, 210), (420, 472), SCREEN),
            (590, 290)
        );
    }

    #[test]
    fn around_keeps_the_window_on_the_screen_near_an_edge() {
        assert_eq!(around((10, 10), (210, 210), (420, 472), SCREEN), (0, 0));
        assert_eq!(
            around((1915, 1075), (210, 210), (420, 472), SCREEN),
            (1500, 608)
        );
    }
}
