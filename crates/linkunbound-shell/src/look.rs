//! How the picker is drawn: which look, and the material behind it where the system lends one.

use linkunbound_core::{PickerPosition, PickerStyle, Preferences};
use linkunbound_shell::platform::{Current, Focus};
use linkunbound_shell::{
    CLASSIC_CORNER, CORNER, HALO, Look, Notice, Palette, Picker, font, measure, place,
};
use slint::ComponentHandle;

pub fn obey(picker: &Picker, notice: &Notice, prefs: &Preferences) {
    font::wear(picker, notice, prefs.chosen_font());
    // Contrast is set before the style: the sheet it asks for is settled with the style.
    measure::wear(picker, prefs.text_size, prefs.density, prefs.high_contrast);
    style(picker, prefs.picker_style);
    picker.set_centered(prefs.picker_position == PickerPosition::Center);
}

pub fn style(picker: &Picker, chosen: PickerStyle) {
    picker.set_look(match chosen {
        PickerStyle::Classic => Look::List,
        PickerStyle::Sheet => Look::Tiles,
        PickerStyle::Compact => Look::Compact,
        PickerStyle::Bear => Look::Bear,
    });
    settle(picker);
}

/// The system can change between two links, and a refused material must be asked for again.
pub fn settle(picker: &Picker) {
    dress_for(picker, !blends());
}

/// Unblended, the shadow and the bear would come out as black boxes.
/// Contrast paints the sheet opaque without `solid`, which would also send the bear away.
fn dress_for(picker: &Picker, solid: bool) {
    let look = picker.get_look();
    let palette = picker.global::<Palette>();
    let contrast = palette.get_contrast();
    let clear = !solid && !contrast && native_glass();
    palette.set_solid(solid);
    palette.set_clear(clear);
    palette.set_tint(tint());
    palette.set_glass_corner(if cfg!(target_os = "macos") {
        corner_of(picker) as f32
    } else if solid && !dwm_rounds() {
        0.0
    } else {
        DWM_CORNER
    });
    palette.set_see_through(!solid && !contrast && see_through());
    picker.set_halo(if look == Look::List || clear || solid {
        0.0
    } else {
        HALO
    });
}

/// How much of the picker's tone is laid over the material: Acrylic comes milky, Liquid Glass
/// and menu vibrancy let far more of the desktop through.
#[cfg(target_os = "macos")]
fn tint() -> f32 {
    if linkunbound_mac::liquid_glass() {
        0.55
    } else {
        0.5
    }
}

#[cfg(not(target_os = "macos"))]
fn tint() -> f32 {
    0.77
}

const DWM_CORNER: f32 = 8.0;

pub fn corner_of(picker: &Picker) -> f64 {
    if picker.get_look() == Look::List {
        CLASSIC_CORNER
    } else {
        CORNER
    }
}

/// Refused, the material would leave the clear sheet showing the desktop through it, so the
/// painted sheet and its shadow come back. Returns whether the window changed size.
pub fn wear_backdrop(picker: &Picker, handle: isize) -> bool {
    keep_see_through(handle);
    let palette = picker.global::<Palette>();
    if palette.get_solid() {
        wear_solid(handle, !palette.get_light());
        return false;
    }
    if !palette.get_clear() {
        take_off_glass(handle);
        return false;
    }
    if wear_glass(handle, !palette.get_light(), corner_of(picker)) {
        return false;
    }
    palette.set_clear(false);
    if picker.get_look() == Look::List {
        return false;
    }
    picker.set_halo(HALO);
    true
}

pub fn dress_the_window(picker: &Picker) {
    let Some(handle) = crate::native_handle(picker.window()) else {
        return;
    };
    crate::host::keep_off_the_taskbar(handle, corner_of(picker));
    if wear_backdrop(picker, handle) {
        put_in_place(picker);
    }
    follow(picker);
    Current.take_the_keyboard(handle);
}

/// Centered or not, the picker opens on the pointer's screen, the one the person is looking at.
pub fn put_in_place(picker: &Picker) {
    let Some(pointer) = crate::host::cursor() else {
        fit(picker);
        return;
    };
    let Some(area) = crate::host::work_area_at(pointer.0, pointer.1) else {
        fit(picker);
        return;
    };
    place_for(picker, pointer, area);
}

/// Left to Slint, a window shown before opens in its old size and fits the new look a frame
/// later; AppKit would also keep its bottom edge and lift it off the place and the bear.
/// Logical, because a window not yet created reports a scale of one.
fn fit(picker: &Picker) {
    picker.window().set_size(slint::LogicalSize::new(
        picker.get_wanted_width(),
        picker.get_wanted_height(),
    ));
}

/// Where the picker goes for a pointer and the screen area around it, in the units the window is
/// placed in. Returns the corner it was put at.
fn place_for(
    picker: &Picker,
    (cx, cy): (i32, i32),
    (x, y, width, height): (i32, i32, i32, i32),
) -> (i32, i32) {
    let scale = if cfg!(target_os = "macos") {
        1.0
    } else {
        f64::from(picker.window().scale_factor())
    };
    let size = |logical: f32| crate::physical(logical, scale);

    // The bear rises over the sheet, so the screen it may use starts that much lower.
    let screen = place::Bounds {
        x,
        y: y + size(crate::mascot::rise(picker)),
        width,
        height: height - size(crate::mascot::rise(picker)),
    };
    let (room_width, room_height) = place::room(screen, scale);
    picker.set_room_width(room_width);
    picker.set_room_height(room_height);
    let halo = size(picker.get_halo());
    let window = (
        size(picker.get_wanted_width()),
        size(picker.get_wanted_height()),
    );
    let (at_x, at_y) = if picker.get_centered() {
        place::centered((window.0 - 2 * halo, window.1 - 2 * halo), screen)
    } else {
        place::beside((cx, cy), window, screen)
    };
    // The margin holds the shadow, not the sheet: the sheet's edge is what sits by the pointer,
    // and the transparent rim may hang past the screen without anyone seeing it.
    let (at_x, at_y) = (at_x - halo, at_y - halo);
    if let Some(ui) = crate::ui() {
        ui.mascot.anchor(at_x, at_y);
    }
    fit(picker);
    #[cfg(target_os = "macos")]
    picker
        .window()
        .set_position(slint::LogicalPosition::new(at_x as f32, at_y as f32));
    #[cfg(not(target_os = "macos"))]
    picker
        .window()
        .set_position(slint::PhysicalPosition::new(at_x, at_y));
    if picker.window().is_visible() {
        follow(picker);
    }
    (at_x, at_y)
}

/// The mascot comes and goes with the picker it leans on.
pub fn follow(picker: &Picker) {
    if let Some(ui) = crate::ui() {
        ui.mascot.follow(picker);
    }
}

pub fn put_away(picker: &Picker) {
    let _ = picker.hide();
    if let Some(ui) = crate::ui() {
        ui.mascot.hide();
    }
}

#[cfg(windows)]
fn blends() -> bool {
    linkunbound_win::transparency_is_on() && linkunbound_win::blends_windows()
}

/// macOS blends every window; only the material can go.
#[cfg(not(windows))]
fn blends() -> bool {
    true
}

#[cfg(windows)]
fn keep_see_through(window: isize) {
    linkunbound_win::keep_see_through(window);
}

#[cfg(not(windows))]
fn keep_see_through(_window: isize) {}

#[cfg(windows)]
fn dwm_rounds() -> bool {
    linkunbound_win::dwm_rounds_corners()
}

#[cfg(not(windows))]
fn dwm_rounds() -> bool {
    false
}

#[cfg(windows)]
fn wear_solid(window: isize, dark: bool) {
    if dwm_rounds() {
        linkunbound_win::wear_solid(window, dark);
    }
}

#[cfg(not(windows))]
fn wear_solid(_window: isize, _dark: bool) {}

#[cfg(windows)]
fn see_through() -> bool {
    linkunbound_win::transparency_is_on()
}

#[cfg(target_os = "macos")]
fn see_through() -> bool {
    !linkunbound_mac::reduces_transparency()
}

#[cfg(not(any(windows, target_os = "macos")))]
fn see_through() -> bool {
    true
}

#[cfg(windows)]
fn native_glass() -> bool {
    // A debug build can be told to paint, to see on Windows 11 what Windows 10 shows.
    let painted = linkunbound_core::debug_switch("NO_ACRYLIC");
    linkunbound_win::acrylic_is_available() && !painted
}

#[cfg(windows)]
fn wear_glass(window: isize, dark: bool, _corner: f64) -> bool {
    linkunbound_win::wear_acrylic(window, dark)
}

/// Vibrancy is there on every macOS the app runs on, Liquid Glass from 26; only the person asking
/// for less transparency sends the picker back to its painted sheet.
#[cfg(target_os = "macos")]
fn native_glass() -> bool {
    !linkunbound_mac::reduces_transparency()
}

#[cfg(target_os = "macos")]
fn wear_glass(view: isize, dark: bool, corner: f64) -> bool {
    linkunbound_mac::wear_glass(view, dark, corner)
}

#[cfg(target_os = "macos")]
fn take_off_glass(view: isize) {
    linkunbound_mac::take_off_glass(view);
}

#[cfg(windows)]
fn take_off_glass(window: isize) {
    if native_glass() {
        linkunbound_win::take_off_acrylic(window);
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
fn take_off_glass(_window: isize) {}

#[cfg(not(any(windows, target_os = "macos")))]
fn native_glass() -> bool {
    false
}

#[cfg(not(any(windows, target_os = "macos")))]
fn wear_glass(_window: isize, _dark: bool, _corner: f64) -> bool {
    false
}

#[cfg(test)]
mod host_baselines;

#[cfg(test)]
mod tests {
    use super::{
        corner_of, dress_for, native_glass, obey, place_for, settle, style, wear_backdrop,
    };
    use linkunbound_core::PickerStyle;
    use linkunbound_shell::{CLASSIC_CORNER, CORNER, HALO, Palette, Picker};
    use slint::ComponentHandle;

    fn picker() -> Picker {
        i_slint_backend_testing::init_no_event_loop();
        Picker::new().expect("a window")
    }

    /// What the look says about the system with no machine asked: the corner DWM rounds to, the
    /// milkiness of the material, and on a system with no material the answers that keep the
    /// painted sheet.
    #[test]
    fn the_look_constants_of_each_system_stay_where_they_were() {
        assert_eq!(super::DWM_CORNER, 8.0);
        #[cfg(not(target_os = "macos"))]
        assert_eq!(super::tint(), 0.77);
        #[cfg(target_os = "macos")]
        assert!([0.5, 0.55].contains(&super::tint()));
        #[cfg(not(windows))]
        {
            assert!(super::blends());
            assert!(!super::dwm_rounds());
            super::keep_see_through(0);
            super::wear_solid(0, true);
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            assert!(super::see_through());
            assert!(!super::native_glass());
            assert!(!super::wear_glass(0, true, 14.0));
            super::take_off_glass(0);
        }
    }

    /// The sheet draws its own shadow only where the system lends no material; the list never
    /// draws one.
    #[test]
    fn the_shadow_is_drawn_only_where_nothing_else_draws_one() {
        let picker = picker();
        let clear = native_glass();

        style(&picker, PickerStyle::Sheet);

        dress_for(&picker, false);
        assert_eq!(picker.global::<Palette>().get_clear(), clear);
        assert_eq!(picker.get_halo(), if clear { 0.0 } else { HALO });
        assert!((corner_of(&picker) - CORNER).abs() < f64::EPSILON);

        style(&picker, PickerStyle::Classic);

        dress_for(&picker, false);
        assert_eq!(picker.get_halo(), 0.0);
        assert!((corner_of(&picker) - CLASSIC_CORNER).abs() < f64::EPSILON);
    }

    /// The bear rises over the sheet, so a picker near the top of the screen is put that much
    /// lower; a look without the bear goes right to the edge.
    #[test]
    fn a_picker_by_the_top_edge_keeps_room_for_the_bear() {
        let picker = picker();
        let screen = (0, 0, 1920, 1080);
        let near_the_top = (900, 2);

        style(&picker, PickerStyle::Classic);

        dress_for(&picker, false);
        let (_, list_y) = place_for(&picker, near_the_top, screen);

        style(&picker, PickerStyle::Bear);

        dress_for(&picker, false);
        picker.set_halo(0.0);
        let (_, bear_y) = place_for(&picker, near_the_top, screen);
        let rise = crate::mascot::rise(&picker);
        assert!(
            f64::from(bear_y) >= f64::from(rise) * f64::from(picker.window().scale_factor()) - 1.0,
            "the bear's head stays on the screen: {bear_y} for a rise of {rise}"
        );
        assert!(bear_y > list_y, "the list needs no room above it");
    }

    fn click(picker: &Picker, at: slint::LogicalPosition) {
        use slint::platform::{PointerEventButton, WindowEvent};
        let window = picker.window();
        window.dispatch_event(WindowEvent::PointerMoved { position: at });
        let button = PointerEventButton::Left;
        window.dispatch_event(WindowEvent::PointerPressed {
            position: at,
            button,
        });
        window.dispatch_event(WindowEvent::PointerReleased {
            position: at,
            button,
        });
    }

    #[test]
    fn the_close_button_dismisses_the_picker_in_every_look() {
        let picker = picker();
        picker.show().expect("shown");
        let closed = std::rc::Rc::new(std::cell::Cell::new(0));
        let counted = closed.clone();
        picker.on_dismissed(move || counted.set(counted.get() + 1));
        let looks = [
            PickerStyle::Classic,
            PickerStyle::Sheet,
            PickerStyle::Compact,
            PickerStyle::Bear,
        ];

        for chosen in looks {
            style(&picker, chosen);
            let found: Vec<_> = i_slint_backend_testing::ElementHandle::find_by_element_id(
                &picker,
                "CloseMark::touch",
            )
            .collect();
            assert_eq!(found.len(), 1, "{chosen:?}");
            let (at, size) = (found[0].absolute_position(), found[0].size());
            click(
                &picker,
                slint::LogicalPosition::new(at.x + size.width / 2.0, at.y + size.height / 2.0),
            );
        }
        assert_eq!(closed.get(), looks.len());
    }

    #[test]
    fn a_centered_picker_ignores_the_pointer_and_centres_the_sheet() {
        let picker = picker();
        let screen = (0, 0, 1920, 1080);
        style(&picker, PickerStyle::Sheet);
        dress_for(&picker, true);
        picker.set_halo(HALO);
        picker.set_centered(true);

        let scale = f64::from(picker.window().scale_factor());
        let size = |logical: f32| crate::physical(logical, scale);
        let halo = size(picker.get_halo());
        let sheet = size(picker.get_wanted_width()) - 2 * halo;

        let one = place_for(&picker, (10, 10), screen);
        let other = place_for(&picker, (1900, 1000), screen);
        assert_eq!(one, other);
        assert!(((one.0 + halo) - (1920 - sheet) / 2).abs() <= 1, "{one:?}");
    }

    /// On a screen whose work area does not start at the origin, a centered sheet is centred in
    /// that area, below the bear's rise, and the window hangs a halo past the sheet on each side.
    #[test]
    fn a_centered_sheet_is_centred_in_the_work_area_below_the_bear() {
        let picker = picker();
        let (ax, ay, aw, ah) = (100, 50, 1600, 900);
        style(&picker, PickerStyle::Bear);
        dress_for(&picker, false);
        picker.set_halo(HALO);
        picker.set_centered(true);

        let scale = f64::from(picker.window().scale_factor());
        let size = |logical: f32| crate::physical(logical, scale);
        let halo = size(picker.get_halo());
        let rise = size(crate::mascot::rise(&picker));
        assert!(rise > 0, "the bear is drawn");
        let sheet = (
            size(picker.get_wanted_width()) - 2 * halo,
            size(picker.get_wanted_height()) - 2 * halo,
        );

        let (x, y) = place_for(&picker, (0, 0), (ax, ay, aw, ah));
        assert_eq!(x + halo, ax + (aw - sheet.0) / 2, "{x}");
        assert_eq!(y + halo, ay + rise + (ah - rise - sheet.1) / 2, "{y}");
    }

    /// Beside the pointer, the sheet's own edge (not the shadow's) sits by the pointer.
    #[test]
    fn a_picker_beside_the_pointer_keeps_its_sheet_on_the_pointer_not_its_shadow() {
        let picker = picker();
        let screen = (0, 0, 1920, 1080);
        style(&picker, PickerStyle::Sheet);
        dress_for(&picker, true);
        picker.set_halo(HALO);
        picker.set_centered(false);
        let halo = crate::physical(HALO, f64::from(picker.window().scale_factor()));
        let pointer = (400, 300);
        let (x, y) = place_for(&picker, pointer, screen);
        let (bx, by) = linkunbound_shell::place::beside(
            pointer,
            (
                crate::physical(
                    picker.get_wanted_width(),
                    f64::from(picker.window().scale_factor()),
                ),
                crate::physical(
                    picker.get_wanted_height(),
                    f64::from(picker.window().scale_factor()),
                ),
            ),
            linkunbound_shell::place::Bounds {
                x: 0,
                y: crate::physical(crate::mascot::rise(&picker), 1.0),
                width: 1920,
                height: 1080 - crate::physical(crate::mascot::rise(&picker), 1.0),
            },
        );
        assert_eq!((x, y), (bx - halo, by - halo));
    }

    /// Obeying the preferences puts the picker where and in the look they say.
    #[test]
    fn the_preferences_choose_the_look_and_where_the_picker_opens() {
        use linkunbound_core::{PickerPosition, Preferences};
        let picker = picker();
        let notice = linkunbound_shell::Notice::new().expect("a notice");
        let mut prefs = Preferences {
            picker_style: PickerStyle::Compact,
            picker_position: PickerPosition::Center,
            ..Preferences::default()
        };
        obey(&picker, &notice, &prefs);
        assert!(picker.get_centered());
        assert_eq!(picker.get_look(), linkunbound_shell::Look::Compact);

        prefs.picker_style = PickerStyle::Classic;
        prefs.picker_position = PickerPosition::Pointer;
        obey(&picker, &notice, &prefs);
        assert!(!picker.get_centered());
        assert_eq!(picker.get_look(), linkunbound_shell::Look::List);
    }

    /// A sheet with contrast asked for is never given the material, solid or not.
    #[test]
    fn contrast_takes_the_material_even_when_the_sheet_is_not_solid() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        style(&picker, PickerStyle::Sheet);
        palette.set_contrast(true);
        dress_for(&picker, false);
        assert!(!palette.get_clear());
        assert!(!palette.get_solid());
    }

    /// A window the system will not dress gets the painted sheet back, and the tiles their
    /// shadow, which changes the size the window has to be placed at.
    #[test]
    fn a_refused_material_brings_the_painted_sheet_back() {
        let picker = picker();
        let palette = picker.global::<Palette>();

        style(&picker, PickerStyle::Sheet);

        dress_for(&picker, false);
        palette.set_clear(true);
        picker.set_halo(0.0);
        assert!(wear_backdrop(&picker, 0), "the tiles grow by their shadow");
        assert!(!palette.get_clear());
        assert_eq!(picker.get_halo(), HALO);

        style(&picker, PickerStyle::Classic);

        dress_for(&picker, false);
        palette.set_clear(true);
        assert!(!wear_backdrop(&picker, 0), "the list has no shadow to add");
        assert!(!palette.get_clear());

        assert!(
            !wear_backdrop(&picker, 0),
            "a painted sheet asks for nothing"
        );
    }

    /// Unblended, every look fills its window with no shadow, material or bear.
    #[test]
    fn a_system_that_blends_nothing_gets_an_opaque_sheet() {
        let picker = picker();
        let palette = picker.global::<Palette>();

        for chosen in [
            PickerStyle::Classic,
            PickerStyle::Sheet,
            PickerStyle::Compact,
            PickerStyle::Bear,
        ] {
            style(&picker, chosen);
            dress_for(&picker, true);
            assert!(palette.get_solid());
            assert!(!palette.get_clear());
            assert!(!palette.get_see_through());
            assert_eq!(picker.get_halo(), 0.0);
            assert_eq!(
                crate::mascot::rise(&picker),
                0.0,
                "{chosen:?} shows no bear"
            );
        }
        assert!(
            !wear_backdrop(&picker, 0),
            "the opaque sheet keeps its size"
        );

        style(&picker, PickerStyle::Bear);
        dress_for(&picker, false);
        assert!(!palette.get_solid());
        assert!(crate::mascot::rise(&picker) > 0.0, "the bear is back");
    }

    /// Contrast paints the sheet opaque without calling it solid, which would send the bear away.
    #[test]
    fn contrast_takes_the_material_off_but_keeps_the_bear() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        palette.set_contrast(true);
        style(&picker, PickerStyle::Bear);

        dress_for(&picker, false);
        assert!(!palette.get_solid());
        assert!(!palette.get_clear());
        assert!(!palette.get_see_through());
        assert_eq!(picker.get_halo(), HALO);
        assert!(
            crate::mascot::rise(&picker) > 0.0,
            "the bear is still there"
        );

        dress_for(&picker, true);
        assert!(palette.get_solid(), "an unblended system stays solid");
        assert!(!palette.get_clear());

        settle(&picker);
        assert!(!palette.get_clear());
        assert!(!palette.get_see_through());
    }
}
