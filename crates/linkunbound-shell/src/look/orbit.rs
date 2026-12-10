use super::{CHOSEN_STYLE, dress_for, fit_the_rows, settle_chosen, style};
use linkunbound_core::PickerStyle;
use linkunbound_shell::platform::fake::{MacLike, System};
use linkunbound_shell::{Listed, Look, Palette, Picker};
use slint::ComponentHandle;

fn picker() -> Picker {
    i_slint_backend_testing::init_no_event_loop();
    Picker::new().expect("a window")
}

fn crowd(destinations: usize) -> Vec<Listed> {
    vec![
        Listed {
            first_of_group: true,
            ..Listed::default()
        };
        destinations
    ]
}

#[test]
fn orbit_past_nine_destinations_is_drawn_as_tabear_and_comes_back_for_the_next_link() {
    let picker = picker();
    style(&picker, PickerStyle::Orbit);
    assert_eq!(picker.get_look(), Look::Orbit);

    assert!(fit_the_rows(&picker, &crowd(10)));
    assert_eq!(picker.get_look(), Look::Bear);
    assert_eq!(CHOSEN_STYLE.get(), Some(PickerStyle::Orbit));

    settle_chosen(&picker);
    assert_eq!(picker.get_look(), Look::Orbit);
    assert!(!fit_the_rows(&picker, &crowd(9)));
    assert_eq!(picker.get_look(), Look::Orbit);
}

#[test]
fn orbit_never_wears_glass_and_casts_no_shadow() {
    let picker = picker();
    let mac = System::<MacLike>::new().with_glass(true, false);
    style(&picker, PickerStyle::Orbit);
    dress_for(&picker, &mac, false);
    assert!(!picker.global::<Palette>().get_clear());
    assert_eq!(picker.get_halo(), 0.0);
}

#[test]
fn escape_closes_an_open_list_of_orbit_before_it_dismisses_the_picker() {
    use slint::platform::{Key, WindowEvent};
    let picker = picker();
    style(&picker, PickerStyle::Orbit);
    let dismissed = std::rc::Rc::new(std::cell::Cell::new(0));
    let seen = std::rc::Rc::clone(&dismissed);
    picker.on_dismissed(move || seen.set(seen.get() + 1));
    picker.show().expect("shown");
    picker
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    picker.set_orbit_listing(2);

    picker.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    assert_eq!(picker.get_orbit_listing(), -1);
    assert_eq!(dismissed.get(), 0);

    picker.window().dispatch_event(WindowEvent::KeyPressed {
        text: Key::Escape.into(),
    });
    assert_eq!(dismissed.get(), 1);
}

#[test]
fn orbit_shrinks_to_a_screen_too_short_for_its_disk() {
    let picker = picker();
    style(&picker, PickerStyle::Orbit);
    assert_eq!(picker.get_wanted_height(), 472.0);
    picker.set_room_height(388.0);
    assert_eq!(picker.get_wanted_height(), 388.0);
    assert_eq!(picker.get_wanted_width(), 336.0);
    assert_eq!(picker.get_orbit_middle(), 168.0);
    assert!((picker.get_drawn_icon_side() - 30.4).abs() < 1e-3);
    picker.set_room_height(200.0);
    assert_eq!(
        picker.get_wanted_width(),
        315.0,
        "never below three quarters"
    );
    picker.set_room_height(100_000.0);
    picker.set_room_width(336.0);
    assert_eq!(picker.get_wanted_width(), 336.0);
}

#[test]
fn orbit_draws_its_icons_at_thirty_eight_pixels() {
    let picker = picker();
    style(&picker, PickerStyle::Orbit);
    assert_eq!(picker.get_drawn_icon_side(), 38.0);
}
