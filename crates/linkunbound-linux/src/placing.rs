//! Where the pointer is and how much room there is: X11 tells, Wayland tells no client, so there the compositor centres the picker.

use crate::session;

pub fn cursor() -> Option<(i32, i32)> {
    if !session::current().x11_only_features() {
        return None;
    }
    x11::cursor()
}

pub fn work_area_at(x: i32, y: i32) -> Option<(i32, i32, i32, i32)> {
    if !session::current().x11_only_features() {
        return None;
    }
    let (monitors, work) = x11::screens()?;
    area_at(&monitors, work, x, y).map(Rect::spread)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x: i32,
    y: i32,
    width: i32,
    height: i32,
}

impl Rect {
    fn holds(self, x: i32, y: i32) -> bool {
        x >= self.x
            && y >= self.y
            && x < self.x.saturating_add(self.width)
            && y < self.y.saturating_add(self.height)
    }

    fn meet(self, other: Self) -> Option<Self> {
        let left = self.x.max(other.x);
        let top = self.y.max(other.y);
        let right = self
            .x
            .saturating_add(self.width)
            .min(other.x.saturating_add(other.width));
        let bottom = self
            .y
            .saturating_add(self.height)
            .min(other.y.saturating_add(other.height));
        (right > left && bottom > top).then_some(Self {
            x: left,
            y: top,
            width: right - left,
            height: bottom - top,
        })
    }

    fn spread(self) -> (i32, i32, i32, i32) {
        (self.x, self.y, self.width, self.height)
    }
}

/// `_NET_WORKAREA` spans every monitor, so it only trims the one under the point.
fn area_at(monitors: &[Rect], work: Option<Rect>, x: i32, y: i32) -> Option<Rect> {
    let Some(monitor) = monitors
        .iter()
        .find(|monitor| monitor.holds(x, y))
        .or_else(|| monitors.first())
        .copied()
    else {
        return work;
    };
    Some(work.and_then(|work| monitor.meet(work)).unwrap_or(monitor))
}

fn pick_work_area(areas: &[u32], desktop: u32) -> Option<Rect> {
    let quad = |index: usize| areas.get(index * 4..index * 4 + 4);
    let found = usize::try_from(desktop)
        .ok()
        .and_then(quad)
        .or_else(|| quad(0))?;
    let number = |value: u32| i32::try_from(value).ok();
    let area = Rect {
        x: number(found[0])?,
        y: number(found[1])?,
        width: number(found[2])?,
        height: number(found[3])?,
    };
    (area.width > 0 && area.height > 0).then_some(area)
}

pub(crate) mod x11 {
    use super::Rect;
    use std::sync::OnceLock;
    use x11rb::connection::Connection;
    use x11rb::protocol::randr::ConnectionExt as _;
    use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, Window};
    use x11rb::rust_connection::RustConnection;

    x11rb::atom_manager! {
        pub(crate) Atoms: AtomsCookie {
            _NET_CURRENT_DESKTOP,
            _NET_WORKAREA,
            _NET_WM_STATE,
            _NET_WM_STATE_SKIP_TASKBAR,
            _NET_WM_STATE_SKIP_PAGER,
            _NET_WM_STATE_ABOVE,
            _NET_ACTIVE_WINDOW,
            _NET_WM_WINDOW_TYPE,
            _NET_WM_WINDOW_TYPE_UTILITY,
            _NET_WM_WINDOW_TYPE_NOTIFICATION,
            _NET_RESTACK_WINDOW,
        }
    }

    pub(crate) struct Display {
        pub conn: RustConnection,
        pub root: Window,
        pub atoms: Atoms,
    }

    pub(crate) fn display() -> Option<&'static Display> {
        static OPEN: OnceLock<Option<Display>> = OnceLock::new();
        OPEN.get_or_init(|| {
            let (conn, screen) = x11rb::connect(None).ok()?;
            let root = conn.setup().roots.get(screen)?.root;
            let atoms = Atoms::new(&conn).ok()?.reply().ok()?;
            Some(Display { conn, root, atoms })
        })
        .as_ref()
    }

    pub(super) fn cursor() -> Option<(i32, i32)> {
        let display = display()?;
        let pointer = display
            .conn
            .query_pointer(display.root)
            .ok()?
            .reply()
            .ok()?;
        Some((i32::from(pointer.root_x), i32::from(pointer.root_y)))
    }

    pub(super) fn screens() -> Option<(Vec<Rect>, Option<Rect>)> {
        let display = display()?;
        let monitors = display
            .conn
            .randr_get_monitors(display.root, true)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|reply| {
                reply
                    .monitors
                    .iter()
                    .map(|monitor| Rect {
                        x: i32::from(monitor.x),
                        y: i32::from(monitor.y),
                        width: i32::from(monitor.width),
                        height: i32::from(monitor.height),
                    })
                    .filter(|monitor| monitor.width > 0 && monitor.height > 0)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        Some((monitors, work_area(display)))
    }

    fn work_area(display: &Display) -> Option<Rect> {
        let desktop = cardinals(display, display.atoms._NET_CURRENT_DESKTOP)
            .and_then(|values| values.first().copied())
            .unwrap_or(0);
        super::pick_work_area(&cardinals(display, display.atoms._NET_WORKAREA)?, desktop)
    }

    fn cardinals(display: &Display, property: u32) -> Option<Vec<u32>> {
        let reply = display
            .conn
            .get_property(false, display.root, property, AtomEnum::CARDINAL, 0, 1024)
            .ok()?
            .reply()
            .ok()?;
        Some(reply.value32()?.collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEFT: Rect = Rect {
        x: 0,
        y: 0,
        width: 1920,
        height: 1080,
    };
    const RIGHT: Rect = Rect {
        x: 1920,
        y: 0,
        width: 2560,
        height: 1440,
    };

    #[test]
    fn the_monitor_under_the_pointer_is_the_one_trimmed() {
        let work = Rect {
            x: 0,
            y: 32,
            width: 4480,
            height: 1408,
        };
        assert_eq!(
            area_at(&[LEFT, RIGHT], Some(work), 2000, 500),
            Some(Rect {
                x: 1920,
                y: 32,
                width: 2560,
                height: 1408,
            })
        );
        assert_eq!(
            area_at(&[LEFT, RIGHT], Some(work), 10, 10),
            Some(Rect {
                x: 0,
                y: 32,
                width: 1920,
                height: 1048,
            })
        );
    }

    #[test]
    fn with_no_window_manager_the_whole_monitor_is_free() {
        assert_eq!(area_at(&[LEFT, RIGHT], None, 2000, 500), Some(RIGHT));
    }

    #[test]
    fn a_point_between_monitors_falls_on_the_first() {
        assert_eq!(area_at(&[LEFT, RIGHT], None, -5, 5000), Some(LEFT));
    }

    #[test]
    fn a_work_area_off_the_monitor_leaves_it_whole() {
        let elsewhere = Rect {
            x: 5000,
            y: 0,
            width: 100,
            height: 100,
        };
        assert_eq!(area_at(&[LEFT], Some(elsewhere), 5, 5), Some(LEFT));
    }

    #[test]
    fn with_no_monitor_reported_the_work_area_is_all_there_is() {
        let work = Rect {
            x: 0,
            y: 27,
            width: 1280,
            height: 773,
        };
        assert_eq!(area_at(&[], Some(work), 5, 5), Some(work));
        assert_eq!(area_at(&[], None, 5, 5), None);
    }

    #[test]
    fn the_current_desktop_picks_its_work_area() {
        let areas = [0, 0, 100, 100, 0, 30, 1920, 1050];
        assert_eq!(
            pick_work_area(&areas, 1),
            Some(Rect {
                x: 0,
                y: 30,
                width: 1920,
                height: 1050,
            })
        );
        assert_eq!(pick_work_area(&areas, 7), pick_work_area(&areas, 0));
        assert_eq!(pick_work_area(&[1, 2, 3], 0), None);
        assert_eq!(pick_work_area(&[0, 0, 0, 10], 0), None);
    }

    #[test]
    fn a_point_on_the_right_or_bottom_edge_belongs_to_the_next_monitor() {
        assert_eq!(area_at(&[LEFT, RIGHT], None, 1919, 0), Some(LEFT));
        assert_eq!(area_at(&[LEFT, RIGHT], None, 1920, 0), Some(RIGHT));
        assert_eq!(area_at(&[LEFT, RIGHT], None, 1919, 1080), Some(LEFT));
        assert_eq!(area_at(&[LEFT, RIGHT], None, 2000, 1439), Some(RIGHT));
        assert_eq!(area_at(&[LEFT, RIGHT], None, 2000, 1440), Some(LEFT));
    }

    #[test]
    fn overlapping_monitors_give_the_point_to_the_first_listed() {
        let mirror = Rect {
            x: 0,
            y: 0,
            width: 1280,
            height: 720,
        };
        assert_eq!(area_at(&[LEFT, mirror], None, 10, 10), Some(LEFT));
        assert_eq!(area_at(&[mirror, LEFT], None, 10, 10), Some(mirror));
        assert_eq!(area_at(&[mirror, LEFT], None, 1500, 10), Some(LEFT));
    }

    #[test]
    fn a_monitor_left_of_the_origin_is_found_and_trimmed() {
        let west = Rect {
            x: -1920,
            y: -200,
            width: 1920,
            height: 1080,
        };
        let work = Rect {
            x: 0,
            y: 0,
            width: 1920,
            height: 1080,
        };
        assert_eq!(area_at(&[west, LEFT], None, -1, -1), Some(west));
        assert_eq!(area_at(&[west, LEFT], None, 0, 0), Some(LEFT));
        assert_eq!(area_at(&[west, LEFT], Some(work), -1, -1), Some(west));
        let wide = Rect {
            x: -1920,
            y: -170,
            width: 3840,
            height: 1050,
        };
        assert_eq!(
            area_at(&[west, LEFT], Some(wide), -100, 0),
            Some(Rect {
                x: -1920,
                y: -170,
                width: 1920,
                height: 1050,
            })
        );
    }

    #[test]
    fn a_work_area_larger_than_the_monitor_never_grows_it() {
        let huge = Rect {
            x: -500,
            y: -500,
            width: 9000,
            height: 9000,
        };
        assert_eq!(area_at(&[LEFT], Some(huge), 5, 5), Some(LEFT));
    }

    #[test]
    fn a_work_area_that_only_touches_the_monitor_leaves_it_whole() {
        let beside = Rect {
            x: 1920,
            y: 0,
            width: 100,
            height: 1080,
        };
        assert_eq!(area_at(&[LEFT], Some(beside), 5, 5), Some(LEFT));
    }

    #[test]
    fn a_rect_holds_its_top_left_corner_but_not_its_far_edges() {
        assert!(LEFT.holds(0, 0));
        assert!(LEFT.holds(1919, 1079));
        assert!(!LEFT.holds(1920, 0));
        assert!(!LEFT.holds(0, 1080));
        assert!(!LEFT.holds(-1, 0));
        assert!(!LEFT.holds(0, -1));
    }

    #[test]
    fn a_desktop_index_past_the_list_falls_back_to_the_first_desktop() {
        let areas = [0, 30, 1920, 1050, 0, 0, 800, 600];
        let first = pick_work_area(&areas, 0);
        assert!(first.is_some());
        assert_eq!(pick_work_area(&areas, 2), first);
        assert_eq!(pick_work_area(&areas, u32::MAX), first);
        assert_eq!(pick_work_area(&areas[..6], 1), first);
    }

    #[test]
    fn a_work_area_the_property_cannot_hold_is_dropped() {
        assert_eq!(pick_work_area(&[], 0), None);
        assert_eq!(pick_work_area(&[0, 0, u32::MAX, 10], 0), None);
        assert_eq!(pick_work_area(&[u32::MAX, 0, 10, 10], 0), None);
        assert_eq!(pick_work_area(&[0, 0, 10, 0], 0), None);
        assert_eq!(pick_work_area(&[0, 0, 10, 10, 0, 0, 0, 0], 1), None);
    }

    #[test]
    fn the_spread_of_a_rect_is_its_origin_and_size() {
        assert_eq!(RIGHT.spread(), (1920, 0, 2560, 1440));
    }

    #[test]
    fn past_x11_nothing_is_placed() {
        if !session::current().x11_only_features() {
            assert_eq!(cursor(), None);
            assert_eq!(work_area_at(10, 10), None);
        }
    }
}
