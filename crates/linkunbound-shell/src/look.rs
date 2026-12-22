//! How the picker is drawn: which look, and the material behind it where the system lends one.

use linkunbound_core::{PickerPosition, PickerStyle, Preferences};
use linkunbound_shell::platform::{Appearance, Current, Dressing, Focus, Keyboard, Placing, Shape};
use linkunbound_shell::{
    HALO, Listed, Look, Measures, Notice, Palette, Picker, drawn_look, font, measure, place,
};
use slint::ComponentHandle;
use slint::winit_030::WinitWindowAccessor;
use std::cell::Cell;
use std::time::{Duration, Instant};

pub fn obey(picker: &Picker, notice: &Notice, prefs: &Preferences) {
    font::wear(picker, notice, prefs.chosen_font());
    // Contrast is set before the style: the sheet it asks for is settled with the style.
    CHOSEN_CONTRAST.set(Some(prefs.high_contrast));
    let contrast = contrast_for(prefs.high_contrast, &Current);
    measure::wear(picker, prefs.text_size, prefs.density, contrast);
    style(picker, prefs.picker_style);
    picker.set_group_profiles(prefs.group_profiles);
    picker.set_centered(prefs.picker_position == PickerPosition::Center);
}

thread_local! {
    /// The contrast the person chose, once the preferences were read.
    static CHOSEN_CONTRAST: Cell<Option<bool>> = const { Cell::new(None) };
    static CHOSEN_STYLE: Cell<Option<PickerStyle>> = const { Cell::new(None) };
}

/// The person asks for contrast in settings, and some systems ask every window for it.
fn contrast_for(chosen: bool, system: &impl Appearance) -> bool {
    chosen || system.asks_for_contrast()
}

pub fn style(picker: &Picker, chosen: PickerStyle) {
    CHOSEN_STYLE.set(Some(chosen));
    picker.set_look(look_of(chosen));
    settle(picker);
}

/// Each link starts from the style the person chose, whatever the last one was drawn as.
pub fn settle_chosen(picker: &Picker) {
    if let Some(chosen) = CHOSEN_STYLE.get() {
        picker.set_look(look_of(chosen));
    }
    settle(picker);
}

/// Returns whether the look changed for these rows, which then need icons at its side.
pub fn fit_the_rows(picker: &Picker, rows: &[Listed]) -> bool {
    let drawn = picker.get_look();
    let wanted = drawn_look(drawn, rows, picker.get_group_profiles());
    if wanted == drawn {
        return false;
    }
    picker.set_look(wanted);
    settle(picker);
    true
}

const fn look_of(chosen: PickerStyle) -> Look {
    match chosen {
        PickerStyle::Classic => Look::List,
        PickerStyle::Sheet => Look::Tiles,
        PickerStyle::Compact => Look::Compact,
        PickerStyle::Bear => Look::Bear,
        PickerStyle::Keys => Look::Keys,
        PickerStyle::Orbit => Look::Orbit,
        PickerStyle::Text => Look::Text,
    }
}

/// The narrow list sheets, and Orbit's disk, which a square shadow would not fit.
const fn casts_no_shadow(look: Look) -> bool {
    matches!(look, Look::List | Look::Keys | Look::Orbit | Look::Text)
}

/// The system can change between two links, and a refused material must be asked for again.
pub fn settle(picker: &Picker) {
    follow_the_contrast(picker, &Current);
    dress_for(picker, &Current, !Current.blends());
}

/// The system's contrast can come or go between two links; the person's choice stays.
fn follow_the_contrast(picker: &Picker, system: &impl Appearance) {
    if let Some(chosen) = CHOSEN_CONTRAST.get() {
        picker
            .global::<Palette>()
            .set_contrast(contrast_for(chosen, system));
    }
}

/// Unblended, the shadow and the bear would come out as black boxes.
/// Contrast paints the sheet opaque without `solid`, which would also send the bear away.
fn dress_for<S: Appearance + Dressing>(picker: &Picker, system: &S, solid: bool) {
    let look = picker.get_look();
    let palette = picker.global::<Palette>();
    let contrast = palette.get_contrast();
    // The material is cut to a rounded square, never to a disk with its capsule.
    let clear = !solid && !contrast && system.native_glass() && look != Look::Orbit;
    wear_shape(&picker.global::<Measures>(), system.shape());
    palette.set_solid(solid);
    palette.set_clear(clear);
    palette.set_tint(system.tint());
    accent::wear(&palette, system.accent());
    palette.set_glass_corner(if S::ROUNDS_ITS_OWN_CORNER {
        corner_of(picker) as f32
    } else if solid && !system.system_rounds() {
        0.0
    } else {
        DWM_CORNER
    });
    palette.set_see_through(!solid && !contrast && system.see_through());
    // Where its own windows cannot be placed beside the picker, the bear is drawn inside it.
    picker.set_bear_room(
        if look == Look::Bear && !solid && !system.shows_the_bear() {
            crate::mascot::RISE_INSIDE
        } else {
            0.0
        },
    );
    picker.set_halo(if casts_no_shadow(look) || clear || solid {
        0.0
    } else {
        HALO
    });
}

const DWM_CORNER: f32 = 8.0;

/// The system's corners, for the sheet, the cards, the controls and the keys alike.
fn wear_shape(measures: &Measures, shape: Shape) {
    measures.set_r_win(shape.win);
    measures.set_r_card(shape.card);
    measures.set_r_ctl(shape.ctl);
    measures.set_r_key(shape.key);
}

/// The corner the sheet is drawn with, which the material is cut to where the picker rounds
/// its own: the system's, in every look.
pub fn corner_of(picker: &Picker) -> f64 {
    f64::from(picker.global::<Measures>().get_r_win())
}

/// Refused, the material would leave the clear sheet showing the desktop through it, so the
/// painted sheet and its shadow come back. Returns whether the window changed size.
pub fn wear_backdrop(picker: &Picker, system: &impl Dressing, handle: isize) -> bool {
    system.keep_see_through(handle);
    let palette = picker.global::<Palette>();
    if palette.get_solid() {
        system.wear_solid(handle, !palette.get_light());
        return false;
    }
    if !palette.get_clear() {
        system.take_off_glass(handle);
        return false;
    }
    if system.wear_glass(handle, !palette.get_light(), corner_of(picker)) {
        return false;
    }
    palette.set_clear(false);
    if casts_no_shadow(picker.get_look()) {
        return false;
    }
    picker.set_halo(HALO);
    true
}

pub fn dress_the_window(picker: &Picker) {
    Current.picker_is_up(picker.window());
    let Some(handle) = crate::native_handle(picker.window()) else {
        return;
    };
    Current.keep_off_the_taskbar(handle, corner_of(picker));
    if wear_backdrop(picker, &Current, handle) {
        put_in_place(picker);
    }
    follow(picker);
    Current.take_the_keyboard(handle);
}

thread_local! {
    static PLACED: Cell<Option<place::Placed>> = const { Cell::new(None) };
}

/// The person took hold of the picker to drag it.
pub fn grabbed() {
    PLACED.set(PLACED.get().map(|placed| place::Placed {
        grabbed: true,
        ..placed
    }));
}

/// The scale the window now reports is not the one it was placed with.
pub fn put_in_place_again(picker: &Picker) {
    place_again(picker, &Current);
}

fn place_again<S: Placing>(picker: &Picker, system: &S) {
    if !S::PLACES_AGAIN_AT_A_NEW_SCALE {
        return;
    }
    let window = picker.window();
    let scale = window.scale_factor();
    let now = linkunbound_shell::units::placed::<S>(window.position(), scale);
    let Some(pointer) = PLACED.get().and_then(|placed| placed.again(scale, now)) else {
        return;
    };
    if let Some(area) = system.work_area_at(pointer.0, pointer.1) {
        place_for(picker, pointer, area);
    }
}

/// Centered or not, the picker opens on the pointer's screen, the one the person is looking at.
pub fn put_in_place(picker: &Picker) {
    // With no screen to read, nothing is placed, and an earlier spot must not come back.
    PLACED.set(None);
    let Some(pointer) = Current.cursor() else {
        fit(picker);
        return;
    };
    let Some(area) = Current.work_area_at(pointer.0, pointer.1) else {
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
    let scale = f64::from(linkunbound_shell::units::scale::<Current>(
        picker.window().scale_factor(),
    ));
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
    let (at_x, at_y) = if picker.get_look() == Look::Orbit {
        let middle = (
            size(picker.get_wanted_width() / 2.0 - picker.get_halo()),
            size(picker.get_orbit_middle()),
        );
        place::around(
            (cx, cy),
            middle,
            (window.0 - 2 * halo, window.1 - 2 * halo),
            screen,
        )
    } else if picker.get_centered() {
        place::centered((window.0 - 2 * halo, window.1 - 2 * halo), screen)
    } else {
        place::beside((cx, cy), window, screen)
    };
    // The margin holds the shadow, not the sheet: the sheet's edge is what sits by the pointer,
    // and the transparent rim may hang past the screen without anyone seeing it.
    let (at_x, at_y) = (at_x - halo, at_y - halo);
    picker.invoke_forget_the_pointer();
    PLACED.set(Some(place::Placed {
        pointer: (cx, cy),
        scale: picker.window().scale_factor(),
        at: (at_x, at_y),
        grabbed: false,
    }));
    if let Some(ui) = crate::ui() {
        ui.mascot.anchor(at_x, at_y);
    }
    fit(picker);
    linkunbound_shell::units::put::<Current>(picker.window(), (at_x, at_y), None);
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
    let_go_of_the_held(picker);
    hide(picker);
    if let Some(ui) = crate::ui() {
        ui.mascot.hide();
    }
}

/// Hidden on Wayland, the window is let go of before the keyboard leaves it: neither Shift let
/// go nor the leave reaches it, and the Shift that chose a private window would choose the next
/// one too. Hiding counts as losing the keyboard, for Slint and for what the system heard.
fn hide(picker: &Picker) {
    if picker.hide().is_ok() {
        picker
            .window()
            .dispatch_event(slint::platform::WindowEvent::WindowActiveChanged(false));
        Current.keys_let_go();
    }
}

/// Past this, a browser that never came forward no longer keeps the keyboard from the person.
const HELD_AT_MOST: Duration = Duration::from_millis(1500);
const HELD_LOOKED_AT_EVERY: Duration = Duration::from_millis(30);

thread_local! {
    static HOLDING: slint::Timer = slint::Timer::default();
}

/// Put away after a choice. Where the browser's leave is honoured only while the picker holds
/// the keyboard, the picker stays up unseen, takes no click, and goes once the browser takes
/// the keyboard or the wait runs out.
pub fn put_away_chosen(picker: &Picker) {
    if Current.holds_the_picker_for_the_browser() && picker.window().is_visible() {
        hold(picker);
    } else {
        put_away(picker);
    }
}

fn hold(picker: &Picker) {
    let _ = picker
        .window()
        .with_winit_window(|winit| winit.set_cursor_hittest(false));
    picker.set_away(true);
    Current.picker_held(true);
    if let Some(ui) = crate::ui() {
        ui.mascot.hide();
        ui.watch.stop();
    }
    let since = Instant::now();
    let weak = picker.as_weak();
    HOLDING.with(|holding| {
        holding.start(
            slint::TimerMode::Repeated,
            HELD_LOOKED_AT_EVERY,
            move || look_at_the_held(weak.upgrade(), since),
        );
    });
}

/// Each look at a held picker: it goes once the browser has the keyboard or the wait is over,
/// and a picker no longer there ends the hold without one.
fn look_at_the_held(picker: Option<Picker>, since: Instant) {
    if !lets_go(Current.front_is_ours(), since.elapsed()) {
        return;
    }
    match picker {
        Some(picker) => put_away(&picker),
        None => {
            HOLDING.with(slint::Timer::stop);
            Current.picker_held(false);
        }
    }
}

fn lets_go(holds_the_keyboard: bool, held_for: Duration) -> bool {
    !holds_the_keyboard || held_for >= HELD_AT_MOST
}

/// Whether the picker is up for a new link to queue behind. A held one is let go first: it was
/// already answered, and the link is shown at once.
pub fn up_and_not_held(picker: &Picker) -> bool {
    let_go_of_the_held(picker);
    picker.window().is_visible()
}

pub fn is_held() -> bool {
    HOLDING.with(slint::Timer::running)
}

/// A held picker is hidden for real before anything else asks for it, so the next link never
/// finds it unseen or has it put away under it.
pub fn let_go_of_the_held(picker: &Picker) {
    if !is_held() {
        return;
    }
    HOLDING.with(slint::Timer::stop);
    hide(picker);
    picker.set_away(false);
    Current.picker_held(false);
}

mod accent;

#[cfg(test)]
mod host_baselines;

#[cfg(test)]
mod orbit;
#[cfg(test)]
mod shift_keys;

#[cfg(test)]
mod tests {
    use super::{
        PLACED, corner_of, dress_for, grabbed, obey, place_again, place_for, settle, style,
        wear_backdrop,
    };
    use linkunbound_core::PickerStyle;
    use linkunbound_shell::platform::Shape;
    use linkunbound_shell::platform::fake::{MacLike, OtherLike, System, WindowsLike, Worn};
    use linkunbound_shell::platform::{Appearance, Current, Dressing, Focus, Placing};
    use linkunbound_shell::{HALO, Look, Measures, Palette, Picker};
    use slint::ComponentHandle;

    fn picker() -> Picker {
        i_slint_backend_testing::init_no_event_loop();
        Picker::new().expect("a window")
    }

    #[test]
    fn the_held_picker_is_let_go_once_the_browser_has_the_keyboard_or_the_wait_is_over() {
        use super::{HELD_AT_MOST, lets_go};
        use std::time::Duration;
        assert!(lets_go(false, Duration::ZERO));
        assert!(lets_go(false, HELD_AT_MOST));
        assert!(!lets_go(true, Duration::ZERO));
        assert!(!lets_go(true, HELD_AT_MOST - Duration::from_millis(1)));
        assert!(lets_go(true, HELD_AT_MOST));
        assert!(lets_go(true, HELD_AT_MOST + Duration::from_millis(1)));
    }

    #[test]
    fn nothing_is_held_at_rest_and_letting_go_of_nothing_changes_nothing() {
        let picker = picker();
        assert!(!super::is_held());
        picker.show().expect("shown");
        super::let_go_of_the_held(&picker);
        assert!(!super::is_held());
        assert!(picker.window().is_visible());
        assert!(!picker.get_away());
    }

    #[test]
    fn a_picker_not_held_is_up_as_its_window_is() {
        let picker = picker();
        assert!(!super::up_and_not_held(&picker));
        picker.show().expect("shown");
        assert!(super::up_and_not_held(&picker));
        assert!(picker.window().is_visible());
        picker.hide().expect("hidden");
        assert!(!super::up_and_not_held(&picker));
    }

    /// Long enough ago that the wait is over whatever the focus says.
    fn held_long_ago() -> std::time::Instant {
        std::time::Instant::now()
            .checked_sub(super::HELD_AT_MOST * 2)
            .expect("an instant")
    }

    #[test]
    fn a_held_picker_fades_and_stays_up_until_let_go() {
        let picker = picker();
        picker.show().expect("shown");
        super::hold(&picker);
        assert!(super::is_held());
        assert!(picker.get_away());
        assert!(picker.window().is_visible());
        super::let_go_of_the_held(&picker);
        assert!(!super::is_held());
        assert!(!picker.get_away());
        assert!(!picker.window().is_visible());
    }

    /// What a key says about Shift, as the picker's own keys hear it.
    fn shift_heard_with(picker: &Picker, typed: &str) -> bool {
        use slint::platform::WindowEvent;
        let heard = std::rc::Rc::new(std::cell::Cell::new(None));
        let seen = std::rc::Rc::clone(&heard);
        picker.on_typed(move |_, private, _| {
            seen.set(Some(private));
            true
        });
        picker
            .window()
            .dispatch_event(WindowEvent::KeyPressed { text: typed.into() });
        picker
            .window()
            .dispatch_event(WindowEvent::KeyReleased { text: typed.into() });
        heard.get().expect("the key reached the picker")
    }

    #[test]
    fn shift_let_go_while_put_away_is_not_carried_to_the_next_picker() {
        use slint::platform::{Key, WindowEvent};
        let picker = picker();
        picker.show().expect("shown");
        picker
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        picker.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Shift.into(),
        });
        assert!(shift_heard_with(&picker, "!"), "Shift held opens privately");
        // Hidden on Wayland, the window hears neither Shift let go nor the keyboard leave.
        super::put_away(&picker);
        picker.show().expect("shown again");
        picker
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        assert!(
            !shift_heard_with(&picker, "2"),
            "a plain digit opens plainly"
        );
    }

    #[test]
    fn shift_let_go_while_held_is_not_carried_to_the_next_picker() {
        use slint::platform::{Key, WindowEvent};
        let picker = picker();
        picker.show().expect("shown");
        picker
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        picker.window().dispatch_event(WindowEvent::KeyPressed {
            text: Key::Shift.into(),
        });
        super::hold(&picker);
        super::let_go_of_the_held(&picker);
        picker.show().expect("shown again");
        picker
            .window()
            .dispatch_event(WindowEvent::WindowActiveChanged(true));
        assert!(
            !shift_heard_with(&picker, "2"),
            "a plain digit opens plainly"
        );
    }

    #[test]
    fn a_new_link_finds_no_held_picker_to_queue_behind() {
        let picker = picker();
        picker.show().expect("shown");
        super::hold(&picker);
        assert!(!super::up_and_not_held(&picker));
        assert!(!super::is_held());
        assert!(!picker.get_away());
    }

    #[test]
    fn putting_away_a_held_picker_ends_the_hold() {
        let picker = picker();
        picker.show().expect("shown");
        super::hold(&picker);
        super::put_away(&picker);
        assert!(!super::is_held());
        assert!(!picker.get_away());
        assert!(!picker.window().is_visible());
    }

    #[test]
    fn a_look_once_the_wait_is_over_puts_the_held_picker_away() {
        let picker = picker();
        picker.show().expect("shown");
        super::hold(&picker);
        super::look_at_the_held(Some(picker.clone_strong()), held_long_ago());
        assert!(!super::is_held());
        assert!(!picker.get_away());
        assert!(!picker.window().is_visible());
    }

    #[test]
    fn a_look_while_the_wait_lasts_and_the_keyboard_is_held_keeps_the_picker() {
        let picker = picker();
        picker.show().expect("shown");
        super::hold(&picker);
        let holds = Current.front_is_ours();
        super::look_at_the_held(Some(picker.clone_strong()), std::time::Instant::now());
        assert_eq!(super::is_held(), holds);
        super::let_go_of_the_held(&picker);
    }

    #[test]
    fn a_look_at_a_picker_no_longer_there_ends_the_hold() {
        let picker = picker();
        picker.show().expect("shown");
        super::hold(&picker);
        super::look_at_the_held(None, held_long_ago());
        assert!(!super::is_held());
        super::let_go_of_the_held(&picker);
    }

    #[test]
    fn a_choice_where_nothing_waits_for_the_browser_puts_the_picker_away_at_once() {
        if Current.holds_the_picker_for_the_browser() {
            return;
        }
        let picker = picker();
        picker.show().expect("shown");
        super::put_away_chosen(&picker);
        assert!(!picker.window().is_visible());
        assert!(!super::is_held());
        assert!(!picker.get_away());
    }

    /// The corner DWM rounds to; what each system answers is pinned in its own folder.
    #[test]
    fn the_corner_dwm_rounds_to_stays_where_it_was() {
        assert_eq!(super::DWM_CORNER, 8.0);
    }

    /// The sheet draws its own shadow only where the system lends no material; the list never
    /// draws one.
    #[test]
    fn the_shadow_is_drawn_only_where_nothing_else_draws_one() {
        let picker = picker();
        let clear = Current.native_glass();

        style(&picker, PickerStyle::Sheet);

        dress_for(&picker, &Current, false);
        assert_eq!(picker.global::<Palette>().get_clear(), clear);
        assert_eq!(picker.get_halo(), if clear { 0.0 } else { HALO });
        assert!((corner_of(&picker) - f64::from(Current.shape().win)).abs() < f64::EPSILON);

        style(&picker, PickerStyle::Classic);

        dress_for(&picker, &Current, false);
        assert_eq!(picker.get_halo(), 0.0);
        assert!((corner_of(&picker) - f64::from(Current.shape().win)).abs() < f64::EPSILON);
    }

    /// The bear rises over the sheet, so a picker near the top of the screen is put that much
    /// lower; a look without the bear goes right to the edge.
    #[test]
    fn a_picker_by_the_top_edge_keeps_room_for_the_bear() {
        if !Current.shows_the_bear() {
            return;
        }
        let picker = picker();
        let screen = (0, 0, 1920, 1080);
        let near_the_top = (900, 2);

        style(&picker, PickerStyle::Classic);

        dress_for(&picker, &Current, false);
        let (_, list_y) = place_for(&picker, near_the_top, screen);

        style(&picker, PickerStyle::Bear);

        dress_for(&picker, &Current, false);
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
            PickerStyle::Keys,
            PickerStyle::Orbit,
            PickerStyle::Text,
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
        dress_for(&picker, &Current, true);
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
        if !Current.shows_the_bear() {
            return;
        }
        let picker = picker();
        let (ax, ay, aw, ah) = (100, 50, 1600, 900);
        style(&picker, PickerStyle::Bear);
        dress_for(&picker, &Current, false);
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
        dress_for(&picker, &Current, true);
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
        dress_for(&picker, &Current, false);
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

        dress_for(&picker, &Current, false);
        palette.set_clear(true);
        picker.set_halo(0.0);
        assert!(
            wear_backdrop(&picker, &Current, 0),
            "the tiles grow by their shadow"
        );
        assert!(!palette.get_clear());
        assert_eq!(picker.get_halo(), HALO);

        style(&picker, PickerStyle::Classic);

        dress_for(&picker, &Current, false);
        palette.set_clear(true);
        assert!(
            !wear_backdrop(&picker, &Current, 0),
            "the list has no shadow to add"
        );
        assert!(!palette.get_clear());

        assert!(
            !wear_backdrop(&picker, &Current, 0),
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
            PickerStyle::Keys,
            PickerStyle::Orbit,
            PickerStyle::Text,
        ] {
            style(&picker, chosen);
            dress_for(&picker, &Current, true);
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
            !wear_backdrop(&picker, &Current, 0),
            "the opaque sheet keeps its size"
        );

        style(&picker, PickerStyle::Bear);
        dress_for(&picker, &Current, false);
        assert!(!palette.get_solid());
        if Current.shows_the_bear() {
            assert!(crate::mascot::rise(&picker) > 0.0, "the bear is back");
        }
    }

    /// Contrast paints the sheet opaque without calling it solid, which would send the bear away.
    #[test]
    fn contrast_takes_the_material_off_but_keeps_the_bear() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        palette.set_contrast(true);
        style(&picker, PickerStyle::Bear);

        dress_for(&picker, &Current, false);
        assert!(!palette.get_solid());
        assert!(!palette.get_clear());
        assert!(!palette.get_see_through());
        assert_eq!(picker.get_halo(), HALO);
        if Current.shows_the_bear() {
            assert!(
                crate::mascot::rise(&picker) > 0.0,
                "the bear is still there"
            );
        }

        dress_for(&picker, &Current, true);
        assert!(palette.get_solid(), "an unblended system stays solid");
        assert!(!palette.get_clear());

        settle(&picker);
        assert!(!palette.get_clear());
        assert!(!palette.get_see_through());
    }

    /// Windows 10 has no Acrylic and DWM rounds no corner: the painted sheet keeps its shadow,
    /// and a solid one is square.
    #[test]
    fn windows_10_paints_the_sheet_and_squares_a_solid_one() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let ten = System::<WindowsLike>::new()
            .with_look(false, true, true, 0.77)
            .with_glass(false, false);
        style(&picker, PickerStyle::Sheet);

        dress_for(&picker, &ten, false);
        assert!(!palette.get_clear());
        assert!(palette.get_see_through());
        assert_eq!(palette.get_glass_corner(), super::DWM_CORNER);
        assert_eq!(picker.get_halo(), HALO);

        dress_for(&picker, &ten, true);
        assert!(palette.get_solid());
        assert!(!palette.get_see_through());
        assert_eq!(palette.get_glass_corner(), 0.0);
    }

    /// Windows 11 lends Acrylic and rounds every corner, solid or not; its tone is the milky one.
    #[test]
    fn windows_11_wears_acrylic_and_keeps_its_corner_when_solid() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let eleven = System::<WindowsLike>::new()
            .with_look(true, true, true, 0.77)
            .with_glass(true, true);
        style(&picker, PickerStyle::Sheet);

        dress_for(&picker, &eleven, false);
        assert!(palette.get_clear());
        assert_eq!(palette.get_tint(), 0.77);
        assert_eq!(palette.get_glass_corner(), super::DWM_CORNER);
        assert_eq!(picker.get_halo(), 0.0);

        dress_for(&picker, &eleven, true);
        assert!(!palette.get_clear());
        assert_eq!(palette.get_glass_corner(), super::DWM_CORNER);
    }

    /// macOS cuts the material to the picker's own corner, whichever the look, and takes the
    /// see-through away when less transparency is asked for.
    #[test]
    fn macos_cuts_the_material_to_the_pickers_corner() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let mac = System::<MacLike>::new()
            .with_look(false, true, true, 0.55)
            .with_glass(true, false);
        for (chosen, corner) in [
            (PickerStyle::Sheet, f64::from(Shape::MACOS.win)),
            (PickerStyle::Classic, f64::from(Shape::MACOS.win)),
        ] {
            style(&picker, chosen);
            for solid in [false, true] {
                dress_for(&picker, &mac, solid);
                assert_eq!(f64::from(palette.get_glass_corner()), corner, "{chosen:?}");
            }
        }
        assert_eq!(palette.get_tint(), 0.55);

        let reduced = System::<MacLike>::new().with_look(false, true, false, 0.5);
        style(&picker, PickerStyle::Sheet);
        dress_for(&picker, &reduced, false);
        assert!(!palette.get_clear());
        assert!(!palette.get_see_through());
        assert_eq!(picker.get_halo(), HALO);
    }

    const LIST_DRAWN: [PickerStyle; 4] = [
        PickerStyle::Classic,
        PickerStyle::Keys,
        PickerStyle::Orbit,
        PickerStyle::Text,
    ];

    #[test]
    fn each_style_is_drawn_with_its_own_look() {
        let picker = picker();
        for (chosen, look) in [
            (PickerStyle::Classic, Look::List),
            (PickerStyle::Sheet, Look::Tiles),
            (PickerStyle::Compact, Look::Compact),
            (PickerStyle::Bear, Look::Bear),
            (PickerStyle::Keys, Look::Keys),
            (PickerStyle::Orbit, Look::Orbit),
            (PickerStyle::Text, Look::Text),
        ] {
            style(&picker, chosen);
            assert!(picker.get_look() == look, "{chosen:?}");
            assert!(super::look_of(chosen) == look, "{chosen:?}");
        }
    }

    /// Dresses the picker in a look for a system that may or may not place the bear's windows.
    fn dressed_in(picker: &Picker, bear_windows: bool, chosen: PickerStyle, solid: bool) {
        let system = if bear_windows {
            System::<OtherLike>::new()
        } else {
            System::<OtherLike>::new().without_bear_windows()
        };
        style(picker, chosen);
        dress_for(picker, &system, solid);
        picker.window().set_size(slint::LogicalSize::new(
            picker.get_wanted_width(),
            picker.get_wanted_height(),
        ));
    }

    fn drawn_at(picker: &Picker, id: &str) -> Vec<f32> {
        i_slint_backend_testing::ElementHandle::find_by_element_id(picker, id)
            .map(|cell| cell.absolute_position().y)
            .collect()
    }

    /// Without windows of its own the bear gets 52 more logical pixels inside the picker.
    #[test]
    fn the_bear_gets_room_inside_the_picker_only_where_its_windows_cannot_be_placed() {
        let picker = picker();
        dressed_in(&picker, true, PickerStyle::Bear, false);
        let (room, height) = (picker.get_bear_room(), picker.get_wanted_height());
        assert_eq!(room, 0.0);
        dressed_in(&picker, false, PickerStyle::Bear, false);
        assert_eq!(picker.get_bear_room(), 52.0);
        assert_eq!(picker.get_wanted_height() - height, 52.0);
        dressed_in(&picker, false, PickerStyle::Bear, true);
        assert_eq!(picker.get_bear_room(), 0.0);
    }

    /// Every other look draws nothing inside, with or without the bear's windows.
    #[test]
    fn no_other_look_gets_room_for_the_bear() {
        let picker = picker();
        for chosen in [
            PickerStyle::Classic,
            PickerStyle::Sheet,
            PickerStyle::Compact,
            PickerStyle::Keys,
            PickerStyle::Orbit,
            PickerStyle::Text,
        ] {
            dressed_in(&picker, false, chosen, false);
            assert_eq!(picker.get_bear_room(), 0.0, "{chosen:?}");
        }
    }

    /// The sheet starts 52 lower, and the head and both paws are drawn, only with the bear inside.
    #[test]
    fn the_sheet_starts_lower_and_the_head_and_paws_are_drawn_only_with_the_bear_inside() {
        let picker = picker();
        dressed_in(&picker, true, PickerStyle::Bear, false);
        let outside = drawn_at(&picker, "Picker::sheet");
        assert_eq!(outside.len(), 1);
        for id in ["inside-head", "left-paw", "right-paw"] {
            assert!(
                drawn_at(&picker, &format!("Picker::{id}")).is_empty(),
                "{id}"
            );
        }
        dressed_in(&picker, false, PickerStyle::Bear, false);
        let inside = drawn_at(&picker, "Picker::sheet");
        assert_eq!(inside[0] - outside[0], 52.0);
        for id in ["inside-head", "left-paw", "right-paw"] {
            assert_eq!(drawn_at(&picker, &format!("Picker::{id}")).len(), 1, "{id}");
        }
    }

    #[test]
    fn the_list_looks_draw_no_shadow_and_take_the_systems_corner() {
        let picker = picker();
        let mac = System::<MacLike>::new().with_glass(true, false);
        for chosen in LIST_DRAWN {
            style(&picker, chosen);
            dress_for(&picker, &Current, false);
            assert_eq!(picker.get_halo(), 0.0, "{chosen:?}");
            assert!((corner_of(&picker) - f64::from(Current.shape().win)).abs() < f64::EPSILON);

            dress_for(&picker, &mac, false);
            picker.global::<Palette>().set_clear(true);
            assert!(
                !wear_backdrop(&picker, &System::<OtherLike>::new(), 0),
                "{chosen:?} has no shadow to add"
            );
            assert!(!picker.global::<Palette>().get_clear());
        }
    }

    fn measures_of(picker: &Picker) -> Shape {
        let measures = picker.global::<Measures>();
        Shape {
            win: measures.get_r_win(),
            card: measures.get_r_card(),
            ctl: measures.get_r_ctl(),
            key: measures.get_r_key(),
        }
    }

    fn assert_shape(a: Shape, b: Shape) {
        assert_eq!((a.win, a.card, a.ctl, a.key), (b.win, b.card, b.ctl, b.key));
    }

    fn dressed_with_its_shape(
        picker: &Picker,
        system: &(impl Appearance + Dressing),
        shape: Shape,
    ) {
        dress_for(picker, system, false);
        assert_shape(measures_of(picker), shape);
        assert!((corner_of(picker) - f64::from(shape.win)).abs() < f64::EPSILON);
    }

    #[test]
    fn dressing_writes_the_systems_shape_and_the_sheet_takes_its_window_corner() {
        let picker = picker();
        style(&picker, PickerStyle::Sheet);
        dressed_with_its_shape(&picker, &System::<WindowsLike>::new(), Shape::WINDOWS);
        dressed_with_its_shape(&picker, &System::<MacLike>::new(), Shape::MACOS);
        dressed_with_its_shape(&picker, &System::<OtherLike>::new(), Shape::GNOME);
        let kde = System::<OtherLike>::new().with_shape(Shape::KDE);
        dressed_with_its_shape(&picker, &kde, Shape::KDE);
    }

    #[test]
    fn the_system_that_rounds_its_own_corner_is_cut_to_the_sheet_in_every_look() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let mac = System::<MacLike>::new().with_glass(true, false);
        style(&picker, PickerStyle::Sheet);
        dress_for(&picker, &mac, false);
        assert_eq!(palette.get_glass_corner(), Shape::MACOS.win);
        for chosen in LIST_DRAWN {
            style(&picker, chosen);
            dress_for(&picker, &mac, false);
            assert_eq!(
                f64::from(palette.get_glass_corner()),
                f64::from(Shape::MACOS.win),
                "{chosen:?}"
            );
            assert_shape(measures_of(&picker), Shape::MACOS);
        }
    }

    /// Once the preferences are read, each settling follows the system's contrast, which can
    /// come and go between links, and never drops the person's own choice.
    #[test]
    fn settling_follows_the_systems_contrast_and_keeps_the_persons() {
        use super::{CHOSEN_CONTRAST, follow_the_contrast};
        let picker = picker();
        let palette = picker.global::<Palette>();
        let asking = System::<OtherLike>::new().asking_for_contrast(true);
        let quiet = System::<OtherLike>::new();

        CHOSEN_CONTRAST.set(None);
        palette.set_contrast(true);
        follow_the_contrast(&picker, &quiet);
        assert!(palette.get_contrast(), "nothing read yet, nothing changed");

        CHOSEN_CONTRAST.set(Some(false));
        follow_the_contrast(&picker, &asking);
        assert!(palette.get_contrast());
        follow_the_contrast(&picker, &quiet);
        assert!(!palette.get_contrast());

        CHOSEN_CONTRAST.set(Some(true));
        follow_the_contrast(&picker, &quiet);
        assert!(palette.get_contrast());
        CHOSEN_CONTRAST.set(None);
    }

    #[test]
    fn contrast_is_chosen_or_asked_for_by_the_system() {
        use super::contrast_for;
        assert!(contrast_for(true, &System::<OtherLike>::new()));
        assert!(contrast_for(
            false,
            &System::<OtherLike>::new().asking_for_contrast(true)
        ));
        assert!(!contrast_for(false, &System::<OtherLike>::new()));
    }

    #[test]
    fn contrast_keeps_the_systems_shape_and_takes_the_material_from_every_look() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let mac = System::<MacLike>::new().with_glass(true, false);
        palette.set_contrast(true);
        for chosen in [
            PickerStyle::Sheet,
            PickerStyle::Keys,
            PickerStyle::Orbit,
            PickerStyle::Text,
        ] {
            style(&picker, chosen);
            dress_for(&picker, &mac, false);
            assert!(!palette.get_clear(), "{chosen:?}");
            assert_shape(measures_of(&picker), Shape::MACOS);
        }
    }

    /// A system with no material keeps the painted sheet: square only when solid.
    #[test]
    fn a_system_with_no_material_keeps_the_painted_sheet() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let other = System::<OtherLike>::new().with_look(false, true, true, 0.77);
        style(&picker, PickerStyle::Bear);

        dress_for(&picker, &other, false);
        assert!(!palette.get_clear());
        assert!(palette.get_see_through());
        assert_eq!(palette.get_glass_corner(), super::DWM_CORNER);
        assert_eq!(picker.get_halo(), HALO);

        dress_for(&picker, &other, true);
        assert_eq!(palette.get_glass_corner(), 0.0);
    }

    /// The window is kept see-through first, then given the one material the sheet asks for:
    /// a solid sheet, no glass, or the glass cut to the picker's corner.
    #[test]
    fn the_backdrop_asks_the_system_for_the_material_the_sheet_wants() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        style(&picker, PickerStyle::Sheet);

        let solid = System::<WindowsLike>::new().with_glass(true, true);
        dress_for(&picker, &solid, true);
        palette.set_light(true);
        assert!(!wear_backdrop(&picker, &solid, 5));
        assert_eq!(
            solid.worn(),
            vec![(5, Worn::SeeThrough), (5, Worn::Solid { dark: false })]
        );

        // Not a Windows double: Windows 10 takes off no glass it never had.
        let painted = System::<MacLike>::new();
        dress_for(&picker, &painted, false);
        assert!(!wear_backdrop(&picker, &painted, 6));
        assert_eq!(
            painted.worn(),
            vec![(6, Worn::SeeThrough), (6, Worn::NoGlass)]
        );

        let glass = System::<MacLike>::new().with_glass(true, false);
        dress_for(&picker, &glass, false);
        palette.set_light(false);
        assert!(!wear_backdrop(&picker, &glass, 7));
        assert_eq!(
            glass.worn(),
            vec![
                (7, Worn::SeeThrough),
                (
                    7,
                    Worn::Glass {
                        dark: true,
                        corner: f64::from(Shape::MACOS.win)
                    }
                )
            ]
        );
        assert!(palette.get_clear());
    }

    /// Glass the system was asked for and refused brings the shadow back, which changes the size.
    #[test]
    fn glass_refused_by_the_system_brings_the_shadow_back() {
        let picker = picker();
        let palette = picker.global::<Palette>();
        let refusing = System::<OtherLike>::new();
        style(&picker, PickerStyle::Sheet);
        dress_for(&picker, &refusing, false);
        palette.set_clear(true);
        picker.set_halo(0.0);

        assert!(wear_backdrop(&picker, &refusing, 8));
        assert!(!palette.get_clear());
        assert_eq!(picker.get_halo(), HALO);
        assert_eq!(refusing.worn(), vec![(8, Worn::SeeThrough)]);
    }

    /// Settling asks the running system whether it blends, and dresses the picker for the answer.
    #[test]
    fn settling_dresses_the_picker_for_whether_the_system_blends() {
        let picker = picker();
        style(&picker, PickerStyle::Sheet);
        settle(&picker);
        assert_eq!(picker.global::<Palette>().get_solid(), !Current.blends());
    }

    const POINTER: (i32, i32) = (400, 300);
    const UNTOUCHED: f32 = -1.0;

    fn windows() -> System<WindowsLike> {
        System::<WindowsLike>::new().with_work_area(0, 0, 1920, 1080)
    }

    /// Placing sets the room, so a room still `UNTOUCHED` is a picker nothing placed again.
    fn placed_picker() -> Picker {
        let picker = picker();
        place_for(&picker, POINTER, (0, 0, 1920, 1080));
        picker.set_room_width(UNTOUCHED);
        picker
    }

    fn rescale(picker: &Picker) -> f32 {
        let scale_factor = picker.window().scale_factor() * 1.5;
        picker
            .window()
            .dispatch_event(slint::platform::WindowEvent::ScaleFactorChanged { scale_factor });
        assert_eq!(picker.window().scale_factor(), scale_factor);
        scale_factor
    }

    /// A session where no screen can be asked for places nothing a second time.
    fn screens_can_be_asked_for() -> bool {
        Current.work_area_at(POINTER.0, POINTER.1).is_some()
    }

    fn remembered() -> linkunbound_shell::place::Placed {
        PLACED.get().expect("placed")
    }

    #[test]
    fn placing_the_picker_remembers_the_pointer_and_the_scale_it_was_placed_with() {
        let picker = picker();
        let scale = rescale(&picker);

        place_for(&picker, POINTER, (0, 0, 1920, 1080));

        assert_eq!(remembered().pointer, POINTER);
        assert_eq!(remembered().scale, scale);
        assert!(!remembered().grabbed);
    }

    #[test]
    fn a_picker_at_another_scale_is_placed_again_once_by_the_same_pointer() {
        let picker = placed_picker();
        let scale = rescale(&picker);

        place_again(&picker, &windows());

        assert_ne!(picker.get_room_width(), UNTOUCHED);
        assert_eq!(remembered().pointer, POINTER);
        assert_eq!(remembered().scale, scale);

        picker.set_room_width(UNTOUCHED);
        place_again(&picker, &windows());
        assert_eq!(picker.get_room_width(), UNTOUCHED);
    }

    #[test]
    fn a_system_that_needs_no_second_placing_leaves_the_picker_where_it_was_put() {
        let picker = placed_picker();
        rescale(&picker);

        place_again(
            &picker,
            &System::<MacLike>::new().with_work_area(0, 0, 1920, 1080),
        );

        assert_eq!(picker.get_room_width(), UNTOUCHED);
    }

    #[test]
    fn a_picker_still_at_the_scale_it_was_placed_with_is_not_placed_again() {
        let picker = placed_picker();

        place_again(&picker, &windows());

        assert_eq!(picker.get_room_width(), UNTOUCHED);
    }

    #[test]
    fn a_dragged_picker_stays_put_until_it_is_placed_anew() {
        let picker = placed_picker();
        let placed_at = remembered().scale;
        grabbed();
        let (x, y) = remembered().at;
        picker
            .window()
            .set_position(slint::PhysicalPosition::new(x + 400, y));
        rescale(&picker);

        place_again(&picker, &windows());

        assert_eq!(picker.get_room_width(), UNTOUCHED);
        assert!(remembered().grabbed);
        assert_eq!(remembered().pointer, POINTER);
        assert_eq!(remembered().scale, placed_at);

        place_for(&picker, POINTER, (0, 0, 1920, 1080));
        assert!(!remembered().grabbed);
    }

    #[test]
    fn a_picker_never_placed_is_left_alone() {
        let picker = picker();
        PLACED.set(None);
        picker.set_room_width(UNTOUCHED);

        grabbed();
        rescale(&picker);
        place_again(&picker, &windows());

        assert!(PLACED.get().is_none());
        assert_eq!(picker.get_room_width(), UNTOUCHED);
    }

    #[test]
    fn grabbing_the_picker_is_remembered() {
        let picker = placed_picker();
        crate::mascot::listen(&picker);

        picker.invoke_grabbed();

        assert!(remembered().grabbed);
    }

    #[test]
    fn after_a_change_of_scale_only_a_picker_on_screen_is_placed_again() {
        if !screens_can_be_asked_for() {
            return;
        }
        let ui = crate::tests::headless_ui();
        place_for(&ui.picker, POINTER, (0, 0, 1920, 1080));
        ui.picker.set_room_width(UNTOUCHED);
        rescale(&ui.picker);
        let turn_the_loop = || {
            crate::redrawn::after_the_listener();
            i_slint_backend_testing::mock_elapsed_time(std::time::Duration::from_millis(1));
        };

        turn_the_loop();
        assert_eq!(ui.picker.get_room_width(), UNTOUCHED, "hidden");

        ui.picker.show().expect("shown");
        ui.picker.set_room_width(UNTOUCHED);
        turn_the_loop();
        assert_eq!(
            ui.picker.get_room_width() != UNTOUCHED,
            <Current as Placing>::PLACES_AGAIN_AT_A_NEW_SCALE
        );
    }
}
