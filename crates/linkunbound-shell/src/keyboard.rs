//! Real keys sent to the picker's window: everything the pointer reaches, reached without it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{AccessibleRole, ElementHandle, ElementQuery};
use linkunbound_core::{Browser, Language, Profile, Strings};
use slint::platform::{Key, PointerEventButton, WindowEvent};
use slint::{ComponentHandle, LogicalPosition, Model, SharedString};

use crate::{Listed, Look, Picker, Strip, destinations, dress, row_typed, show_strip, steer};

const LOOKS: [Look; 6] = [
    Look::Bear,
    Look::List,
    Look::Tiles,
    Look::Compact,
    Look::Keys,
    Look::Text,
];

const LINK: &str = "https://docs.example.com/guias/uno?x=1";

fn spanish() -> Strings {
    Language::of_code("es").expect("es is embedded").strings()
}

fn browser(name: &str, profiles: &[&str], private: bool) -> Browser {
    Browser {
        id: name.to_owned(),
        name: name.to_owned(),
        exe: format!("{name}.exe"),
        profiles: profiles
            .iter()
            .map(|p| Profile {
                id: (*p).to_owned(),
                name: (*p).to_owned(),
                ..Default::default()
            })
            .collect(),
        private_flag: private.then(|| "--incognito".to_owned()),
        ..Default::default()
    }
}

/// Chrome with three profiles, Vivaldi without private windows, Edge and Firefox: six rows.
fn catalogue() -> Vec<Listed> {
    destinations(&[
        browser("Chrome", &["Personal", "Trabajo", "Estudio"], true),
        browser("Vivaldi", &[], false),
        browser("Edge", &[], true),
        browser("Firefox", &[], true),
    ])
}

/// What the picker asked for, in order.
#[derive(Default)]
struct Heard {
    opened: RefCell<Vec<(i32, bool)>>,
    asked: RefCell<Vec<&'static str>>,
}

fn picker(look: Look, rows: &[Listed]) -> (Picker, Rc<Heard>) {
    thread_local!(static BACKEND: () = i_slint_backend_testing::init_no_event_loop());
    BACKEND.with(|()| ());
    let window = Picker::new().expect("a window");
    window.set_look(look);
    window.set_halo(0.0);
    dress(&window, &spanish(), LINK, Some("Slack"), rows);
    steer(&window);
    let heard = Rc::new(Heard::default());
    {
        let heard = Rc::clone(&heard);
        window.on_open(move |row, private| heard.opened.borrow_mut().push((row, private)));
    }
    {
        let handle = window.as_weak();
        window.on_typed(move |typed, _, chorded| {
            let window = handle.unwrap();
            let shown: Vec<_> = window.get_rows().iter().map(|row| row.key).collect();
            let behind = |typed: char| match typed {
                '!' => Some(1),
                _ => typed.to_digit(10),
            };
            row_typed(&shown, &typed, chorded, behind)
                .map(|row| window.invoke_choose(row))
                .is_some()
        });
    }
    let ask = |what: &'static str| {
        let heard = Rc::clone(&heard);
        move || heard.asked.borrow_mut().push(what)
    };
    window.on_add_browser(ask("add"));
    window.on_dismissed(ask("dismissed"));
    window.on_copy(ask("copy"));
    window.on_update_asked(ask("update"));
    window.on_update_dismissed(ask("later"));
    window.on_update_link_pressed(ask("link"));
    window.show().expect("shown");
    window.window().set_size(slint::LogicalSize::new(
        window.get_wanted_width(),
        window.get_wanted_height(),
    ));
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    settle();
    (window, heard)
}

/// Lets what changed reach what is drawn.
fn settle() {
    i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(1));
}

fn hold(window: &Picker, key: impl Into<SharedString>) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: key.into() });
    settle();
}

fn let_go(window: &Picker, key: impl Into<SharedString>) {
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text: key.into() });
    settle();
}

fn press(window: &Picker, key: impl Into<SharedString>) {
    let key = key.into();
    hold(window, key.clone());
    let_go(window, key);
}

fn move_to(window: &Picker, x: f32, y: f32) {
    window.window().dispatch_event(WindowEvent::PointerMoved {
        position: LogicalPosition::new(x, y),
    });
    settle();
}

fn click(window: &Picker, x: f32, y: f32) {
    let position = LogicalPosition::new(x, y);
    let button = PointerEventButton::Left;
    move_to(window, x, y);
    window
        .window()
        .dispatch_event(WindowEvent::PointerPressed { position, button });
    window
        .window()
        .dispatch_event(WindowEvent::PointerReleased { position, button });
    settle();
}

/// The elements with a role, each once: a query over descendants finds the nested ones again.
fn having(window: &Picker, role: AccessibleRole) -> Vec<ElementHandle> {
    once(
        ElementQuery::from_root(window)
            .match_descendants()
            .match_accessible_role(role)
            .find_all(),
    )
}

fn once(found: Vec<ElementHandle>) -> Vec<ElementHandle> {
    let mut seen = Vec::new();
    found
        .into_iter()
        .filter(|one| {
            let (at, size) = (one.absolute_position(), one.size());
            let this = (
                (at.x, at.y, size.width, size.height),
                one.accessible_label(),
            );
            let new = !seen.contains(&this);
            seen.push(this);
            new
        })
        .collect()
}

/// The destinations drawn, by the row each one opens.
fn drawn_rows(window: &Picker) -> Vec<(usize, ElementHandle)> {
    having(window, AccessibleRole::ListItem)
        .into_iter()
        .filter(|one| one.size().width > 0.0 && one.size().height > 0.0)
        .filter_map(|one| Some((one.accessible_item_index()?, one)))
        .collect()
}

fn middle_of(window: &Picker, row: usize) -> (f32, f32) {
    let (_, found) = drawn_rows(window)
        .into_iter()
        .find(|(at, _)| *at == row)
        .unwrap_or_else(|| panic!("row {row} is not drawn"));
    let (at, size) = (found.absolute_position(), found.size());
    // Past the name and short of the chips a row may carry.
    (
        at.x + size.width.min(60.0) / 2.0,
        at.y + size.height.min(40.0) / 2.0,
    )
}

fn selected(window: &Picker) -> Vec<usize> {
    drawn_rows(window)
        .into_iter()
        .filter(|(_, one)| one.accessible_item_selected() == Some(true))
        .map(|(at, _)| at)
        .collect()
}

fn offer() -> Strip {
    Strip {
        stage: "offer",
        line: "Versión 2.21.0 lista".to_owned(),
        detail: String::new(),
        button: "Actualizar".to_owned(),
        far: 0,
    }
}

#[test]
fn return_alone_opens_the_first_destination_in_every_look() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        assert_eq!(selected(&window), [0], "{look:?}");
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(0, false)], "{look:?}");
    }
}

#[test]
fn a_return_held_since_before_the_picker_came_opens_nothing() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        for _ in 0..3 {
            window
                .window()
                .dispatch_event(WindowEvent::KeyPressRepeated {
                    text: Key::Return.into(),
                });
        }
        assert!(heard.opened.borrow().is_empty(), "{look:?}");
        let_go(&window, Key::Return);
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(0, false)], "{look:?}");
    }
}

#[test]
fn up_and_down_choose_the_destination_and_return_opens_it() {
    for (look, down) in [
        (Look::List, 1),
        (Look::Keys, 1),
        (Look::Text, 1),
        (Look::Compact, 1),
        // A line of cards at a time: three in Tabear, and the four tiles are all on one line.
        (Look::Bear, 5),
        (Look::Tiles, 0),
    ] {
        let (window, heard) = picker(look, &catalogue());
        press(&window, Key::DownArrow);
        assert_eq!(window.get_chosen_at(), down, "{look:?}");
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(down, false)], "{look:?}");
        press(&window, Key::UpArrow);
        assert_eq!(window.get_chosen_at(), 0, "{look:?} back up");
    }
}

#[test]
fn the_side_arrows_walk_the_icons_that_lie_side_by_side_and_the_reaches_elsewhere() {
    for look in LOOKS {
        let sideways = matches!(look, Look::Bear | Look::Tiles | Look::Compact);
        let (window, _) = picker(look, &catalogue());
        press(&window, Key::RightArrow);
        let (row, reach) = (window.get_chosen_at(), window.get_reach_index());
        assert_eq!(
            (row, reach),
            if sideways { (1, 0) } else { (0, 1) },
            "{look:?}"
        );
        press(&window, Key::LeftArrow);
        assert_eq!(
            (window.get_chosen_at(), window.get_reach_index()),
            (0, 0),
            "{look:?}"
        );
    }
}

#[test]
fn home_and_end_go_to_the_first_and_last_destination_in_every_look() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        press(&window, Key::End);
        assert_eq!(window.get_chosen_at(), 5, "{look:?}");
        press(&window, Key::Home);
        assert_eq!(window.get_chosen_at(), 0, "{look:?}");
    }
}

#[test]
fn tab_walks_what_is_remembered_both_ways_and_the_sentence_follows_in_every_look() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        assert_eq!(window.get_read_out(), "Solo esta vez, en Chrome · Personal");
        let mut said = Vec::new();
        for _ in 0..6 {
            press(&window, Key::Tab);
            said.push(window.get_read_out().to_string());
        }
        assert_eq!(
            said,
            [
                "Esta dirección exacta se abrirá siempre en Chrome · Personal",
                "Todo docs.example.com se abrirá siempre en Chrome · Personal",
                "Todo example.com se abrirá siempre en Chrome · Personal",
                "Lo que empiece con docs.example.com/guias se abrirá siempre en Chrome · Personal",
                "Lo que contenga guias se abrirá siempre en Chrome · Personal",
                "Todo lo que llegue desde Slack se abrirá siempre en Chrome · Personal",
            ],
            "{look:?}"
        );
        assert_eq!(
            window.get_chosen_at(),
            0,
            "{look:?}: Tab moves no destination"
        );
        hold(&window, Key::Shift);
        press(&window, Key::Backtab);
        let_go(&window, Key::Shift);
        assert_eq!(
            window.get_reach_index(),
            6,
            "{look:?}: back over the dead one"
        );
    }
}

#[test]
fn digits_open_at_once_and_shift_makes_it_private_in_every_look() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        press(&window, "3");
        hold(&window, Key::Shift);
        press(&window, "!");
        let_go(&window, Key::Shift);
        assert_eq!(*heard.opened.borrow(), [(2, false), (0, true)], "{look:?}");
    }
}

#[test]
fn control_c_copies_and_control_p_pins_the_private_window_in_every_look() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        hold(&window, Key::Control);
        press(&window, "c");
        press(&window, "p");
        let_go(&window, Key::Control);
        assert_eq!(*heard.asked.borrow(), ["copy"], "{look:?}");
        assert!(window.get_private_on(), "{look:?}: it stays without Shift");
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(0, true)], "{look:?}");
    }
}

#[test]
fn in_private_the_keys_step_over_what_opens_no_private_window() {
    for look in LOOKS {
        let forth = if matches!(look, Look::Bear | Look::Tiles | Look::Compact) {
            (Key::RightArrow, Key::LeftArrow)
        } else {
            (Key::DownArrow, Key::UpArrow)
        };
        let (window, _) = picker(look, &catalogue());
        press(&window, forth.0);
        press(&window, forth.0);
        assert_eq!(window.get_chosen_at(), 2, "{look:?}");
        hold(&window, Key::Shift);
        press(&window, forth.0);
        assert_eq!(window.get_chosen_at(), 4, "{look:?}: over Vivaldi");
        press(&window, forth.1);
        assert_eq!(window.get_chosen_at(), 2, "{look:?}: and back over it");
        let_go(&window, Key::Shift);
        press(&window, forth.0);
        assert_eq!(window.get_chosen_at(), 3, "{look:?}: not outside private");
    }
}

#[test]
fn the_ends_in_private_are_the_ones_that_open_privately() {
    let rows = destinations(&[
        browser("Vivaldi", &[], false),
        browser("Chrome", &[], true),
        browser("Edge", &[], true),
        browser("Opera", &[], false),
    ]);
    for look in LOOKS {
        let (window, _) = picker(look, &rows);
        hold(&window, Key::Shift);
        press(&window, Key::End);
        assert_eq!(window.get_chosen_at(), 2, "{look:?}");
        press(&window, Key::Home);
        assert_eq!(window.get_chosen_at(), 1, "{look:?}");
        let_go(&window, Key::Shift);
    }
}

#[test]
fn a_browser_without_private_windows_says_so_and_return_opens_nothing() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        window.set_chosen_at(3);
        hold(&window, Key::Shift);
        assert_eq!(
            window.get_read_out(),
            "Vivaldi no abre ventanas privadas: elige otro",
            "{look:?}"
        );
        press(&window, Key::Return);
        assert!(heard.opened.borrow().is_empty(), "{look:?}");
        let_go(&window, Key::Shift);
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(3, false)], "{look:?}");
    }
}

#[test]
fn its_own_key_and_a_click_say_the_same_and_open_nothing() {
    for look in LOOKS {
        for by_click in [false, true] {
            let (window, heard) = picker(look, &catalogue());
            let (x, y) = middle_of(&window, 3);
            hold(&window, Key::Shift);
            if by_click {
                click(&window, x, y);
            } else {
                press(&window, "4");
            }
            let what = format!("{look:?}, by click {by_click}");
            assert!(heard.opened.borrow().is_empty(), "{what}");
            assert_eq!(selected(&window), [3], "{what}");
            assert_eq!(
                window.get_read_out(),
                "Vivaldi no abre ventanas privadas: elige otro",
                "{what}"
            );
            let_go(&window, Key::Shift);
            if by_click {
                click(&window, x, y);
            } else {
                press(&window, "4");
            }
            assert_eq!(*heard.opened.borrow(), [(3, false)], "{what}");
        }
    }
}

#[test]
fn orbit_without_a_sentence_lets_the_launch_say_why() {
    let (window, heard) = picker(Look::Orbit, &catalogue());
    hold(&window, Key::Shift);
    press(&window, "4");
    let_go(&window, Key::Shift);
    assert_eq!(*heard.opened.borrow(), [(3, true)]);
}

#[test]
fn a_click_on_the_track_changes_the_reach_in_every_look() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        for (label, reach) in [("Esta URL", 1), ("Solo esta vez", 0)] {
            let found = ElementHandle::find_by_accessible_label(&window, label)
                .next()
                .unwrap_or_else(|| panic!("{look:?} draws no {label}"));
            let (at, size) = (found.absolute_position(), found.size());
            click(&window, at.x + size.width / 2.0, at.y + size.height / 2.0);
            assert_eq!(window.get_reach_index(), reach, "{look:?}");
        }
        window.set_more_open(true);
        settle();
        let behind = having(&window, AccessibleRole::RadioButton)
            .into_iter()
            .find(|one| one.accessible_label().as_deref() == Some("Desde Slack"))
            .unwrap_or_else(|| panic!("{look:?} opens no menu"));
        let (at, size) = (behind.absolute_position(), behind.size());
        assert!(at.y > 0.0, "{look:?}: the menu fits over the track");
        click(&window, at.x + size.width / 2.0, at.y + size.height / 2.0);
        assert_eq!(window.get_reach_index(), 7, "{look:?}");
        assert!(!window.get_more_open(), "{look:?}");
    }
}

#[test]
fn up_from_the_first_line_reaches_the_update_strip_and_down_comes_back() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        window.set_update_link("Novedades".into());
        show_strip(&window, Some(&offer()));
        settle();
        press(&window, Key::UpArrow);
        assert!(window.get_in_strip(), "{look:?}");
        assert_eq!(window.get_read_out(), "Actualizar", "{look:?}");
        assert!(
            selected(&window).is_empty(),
            "{look:?}: one thing lit at a time"
        );

        press(&window, Key::Return);
        press(&window, Key::RightArrow);
        assert_eq!(window.get_read_out(), spanish().update_later, "{look:?}");
        press(&window, Key::Return);
        press(&window, Key::RightArrow);
        press(&window, Key::LeftArrow);
        press(&window, Key::LeftArrow);
        assert_eq!(window.get_read_out(), "Novedades", "{look:?}");
        press(&window, Key::LeftArrow);
        press(&window, Key::Return);
        assert_eq!(
            *heard.asked.borrow(),
            ["update", "later", "link"],
            "{look:?}"
        );
        assert!(heard.opened.borrow().is_empty(), "{look:?}: no link opened");

        press(&window, Key::DownArrow);
        assert!(!window.get_in_strip(), "{look:?}");
        assert_eq!(selected(&window), [0], "{look:?}: back where it was");
    }
}

#[test]
fn up_reaches_the_strip_only_from_the_first_line() {
    for (look, below) in [
        (Look::List, 1),
        (Look::Keys, 1),
        (Look::Text, 1),
        (Look::Bear, 5),
    ] {
        let (window, _) = picker(look, &catalogue());
        show_strip(&window, Some(&offer()));
        press(&window, Key::DownArrow);
        assert_eq!(window.get_chosen_at(), below, "{look:?}");
        press(&window, Key::UpArrow);
        assert!(!window.get_in_strip(), "{look:?}");
        press(&window, Key::UpArrow);
        assert!(window.get_in_strip(), "{look:?}");
    }
    for look in [Look::Bear, Look::Tiles, Look::Compact] {
        let (window, _) = picker(look, &catalogue());
        show_strip(&window, Some(&offer()));
        press(&window, Key::RightArrow);
        press(&window, Key::UpArrow);
        assert!(
            window.get_in_strip(),
            "{look:?}: from any of its first line"
        );
        press(&window, Key::DownArrow);
        assert_eq!(window.get_chosen_at(), 1, "{look:?}");
    }
}

#[test]
fn a_strip_that_changes_or_goes_gives_the_keys_back_to_the_rows() {
    let (window, heard) = picker(Look::List, &catalogue());
    show_strip(&window, Some(&offer()));
    press(&window, Key::UpArrow);
    let getting = Strip {
        stage: "getting",
        line: "Descargando".to_owned(),
        detail: String::new(),
        button: String::new(),
        far: 40,
    };
    show_strip(&window, Some(&getting));
    settle();
    assert!(!window.get_in_strip());
    press(&window, Key::UpArrow);
    assert!(
        !window.get_in_strip(),
        "nothing to press while it downloads"
    );
    assert_eq!(window.get_chosen_at(), 5, "so up goes around as always");

    press(&window, Key::Home);
    show_strip(&window, Some(&offer()));
    settle();
    assert!(!window.get_in_strip());
    press(&window, Key::UpArrow);
    show_strip(&window, None);
    settle();
    press(&window, Key::Return);
    assert_eq!(*heard.opened.borrow(), [(0, false)]);
    assert!(heard.asked.borrow().is_empty());
}

#[test]
fn a_strip_with_one_button_is_reached_too() {
    let (window, heard) = picker(Look::Keys, &catalogue());
    let mut only_later = offer();
    only_later.button = String::new();
    show_strip(&window, Some(&only_later));
    press(&window, Key::UpArrow);
    press(&window, Key::Return);
    assert_eq!(*heard.asked.borrow(), ["later"]);
}

#[test]
fn adding_a_browser_is_the_last_stop_where_it_is_drawn() {
    for browsers in [1, 2] {
        let names = ["Edge", "Firefox"];
        let all: Vec<Browser> = names[..browsers]
            .iter()
            .map(|name| browser(name, &[], true))
            .collect();
        let (window, heard) = picker(Look::Bear, &destinations(&all));
        for _ in 0..browsers {
            press(&window, Key::RightArrow);
        }
        assert!(window.get_on_add(), "{browsers} browsers");
        assert_eq!(window.get_read_out(), "Agregar navegador o un perfil");
        assert!(selected(&window).is_empty());
        press(&window, Key::Return);
        assert_eq!(*heard.asked.borrow(), ["add"]);
        assert!(heard.opened.borrow().is_empty());

        press(&window, Key::RightArrow);
        assert_eq!(window.get_chosen_at(), 0, "one stop, whatever is drawn");
        press(&window, Key::LeftArrow);
        assert!(window.get_on_add());
        press(&window, Key::End);
        assert!(!window.get_on_add(), "End is the last destination");
        hold(&window, Key::Shift);
        press(&window, Key::RightArrow);
        assert!(window.get_on_add(), "private changes nothing about it");
        let_go(&window, Key::Shift);
    }
}

#[test]
fn where_there_is_no_card_to_add_a_browser_the_keys_find_none() {
    let two = destinations(&[browser("Edge", &[], true), browser("Firefox", &[], true)]);
    for look in LOOKS {
        let rows = if look == Look::Bear {
            catalogue()
        } else {
            two.clone()
        };
        let (window, heard) = picker(look, &rows);
        for _ in 0..rows.len() {
            press(&window, Key::DownArrow);
            press(&window, Key::RightArrow);
            assert!(!window.get_on_add(), "{look:?}");
        }
        press(&window, Key::Return);
        assert!(heard.asked.borrow().is_empty(), "{look:?}");
    }
}

#[test]
fn a_pointer_that_was_already_there_chooses_nothing_until_it_moves() {
    for look in LOOKS {
        let (window, heard) = picker(look, &catalogue());
        let (x, y) = middle_of(&window, 4);
        move_to(&window, x, y);
        move_to(&window, x, y);
        assert_eq!(window.get_chosen_at(), 0, "{look:?}: it did not move");
        move_to(&window, x + 2.0, y);
        assert_eq!(window.get_chosen_at(), 4, "{look:?}");
        assert_eq!(selected(&window), [4], "{look:?}: one alone");
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(4, false)], "{look:?}");

        dress(&window, &spanish(), LINK, None, &catalogue());
        settle();
        move_to(&window, x + 2.0, y);
        assert_eq!(
            window.get_chosen_at(),
            0,
            "{look:?}: nor in the next picker"
        );
    }
}

#[test]
fn the_pointer_and_the_arrows_share_what_is_chosen() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        let (x, y) = middle_of(&window, 4);
        move_to(&window, x, y);
        move_to(&window, x + 2.0, y);
        let on = if matches!(look, Look::Bear | Look::Tiles | Look::Compact) {
            Key::RightArrow
        } else {
            Key::DownArrow
        };
        press(&window, on);
        assert_eq!(selected(&window), [5], "{look:?}: on from the pointer");
        move_to(&window, x + 2.0, y);
        assert_eq!(selected(&window), [5], "{look:?}: still, it takes nothing");
        move_to(&window, 1.0, 1.0);
        assert_eq!(selected(&window), [5], "{look:?}: nor by leaving");
    }
}

fn crowd(count: usize) -> Vec<Listed> {
    let all: Vec<Browser> = (0..count)
        .map(|at| browser(&format!("Navegador {at}"), &[], true))
        .collect();
    destinations(&all)
}

/// Notes the chosen destination unless all of it is on screen, clear of the head and the foot.
fn in_sight(window: &Picker, look: Look, what: &str, off: &mut Vec<String>) {
    let (width, height) = (window.get_wanted_width(), window.get_wanted_height());
    let chosen = drawn_rows(window)
        .into_iter()
        .find(|(_, one)| one.accessible_item_selected() == Some(true));
    let Some((row, one)) = chosen else {
        off.push(format!("{look:?} {what}: nothing drawn is chosen"));
        return;
    };
    let (at, size) = (one.absolute_position(), one.size());
    let head = if look == Look::Bear { 104.0 } else { 44.0 };
    let foot = if look == Look::Keys { 104.0 } else { 74.0 };
    if at.y < head || at.y + size.height > height - foot || at.x < 0.0 || at.x + size.width > width
    {
        off.push(format!(
            "{look:?} {what}: row {row} at {}, {} is out of sight",
            at.x, at.y
        ));
    }
}

#[test]
fn the_chosen_destination_scrolls_into_sight_in_every_look() {
    let mut off = Vec::new();
    for look in LOOKS {
        let (window, _) = picker(look, &crowd(24));
        window.set_room_width(700.0);
        window.window().set_size(slint::LogicalSize::new(
            window.get_wanted_width(),
            window.get_wanted_height(),
        ));
        settle();
        press(&window, Key::End);
        assert_eq!(window.get_chosen_at(), 23, "{look:?}");
        in_sight(&window, look, "at the end", &mut off);
        for _ in 0..12 {
            press(&window, Key::UpArrow);
            in_sight(&window, look, "going up", &mut off);
        }
        press(&window, Key::Home);
        in_sight(&window, look, "at the start", &mut off);
    }
    assert!(off.is_empty(), "{off:#?}");
}

#[test]
fn what_is_already_in_sight_scrolls_nothing() {
    for look in LOOKS {
        let (window, _) = picker(look, &crowd(24));
        let first = middle_of(&window, 0);
        press(
            &window,
            if look == Look::Compact {
                Key::RightArrow
            } else {
                Key::DownArrow
            },
        );
        assert_ne!(window.get_chosen_at(), 0, "{look:?}");
        assert_eq!(middle_of(&window, 0), first, "{look:?}");
    }
}

#[test]
fn the_profiles_kept_behind_a_plus_come_out_when_the_keys_reach_them() {
    let profiles = ["a", "b", "c", "d", "e", "f"];
    let mut rows = vec![browser("Chrome", &profiles, true)];
    rows.extend((0..9).map(|at| browser(&format!("Otro {at}"), &[], true)));
    let rows = destinations(&rows);
    for look in [Look::List, Look::Text] {
        let (window, heard) = picker(look, &rows);
        for _ in 0..5 {
            press(&window, Key::DownArrow);
        }
        settle();
        let mut off = Vec::new();
        in_sight(&window, look, "behind the plus", &mut off);
        assert!(off.is_empty(), "{off:#?}");
        press(&window, Key::Return);
        assert_eq!(*heard.opened.borrow(), [(5, false)], "{look:?}");
    }
}

#[test]
fn a_line_of_text_spread_by_the_keys_stays_until_it_is_folded() {
    let mut rows = vec![browser("Chrome", &["a", "b", "c", "d", "e", "f"], true)];
    rows.extend((0..7).map(|at| browser(&format!("Otro {at}"), &[], true)));
    let rows = destinations(&rows);
    let (window, heard) = picker(Look::Text, &rows);
    for _ in 0..5 {
        press(&window, Key::DownArrow);
    }
    settle();
    let edge = middle_of(&window, 6);
    move_to(&window, edge.0, edge.1);
    move_to(&window, edge.0 + 2.0, edge.1);
    assert_eq!(selected(&window), [6]);
    assert_eq!(
        middle_of(&window, 6),
        edge,
        "it did not move under the pointer"
    );

    let kept = middle_of(&window, 5);
    move_to(&window, kept.0, kept.1);
    assert_eq!(window.get_chosen_at(), 5);
    let (x, y) = plus(&window, "TextLook::kept-box");
    click(&window, x, y);
    assert!(
        drawn_rows(&window).iter().all(|(row, _)| *row != 5),
        "folded, though a profile it kept is chosen"
    );

    press(&window, Key::UpArrow);
    settle();
    assert_eq!(selected(&window), [4], "the keys bring it out again");
    press(&window, Key::Return);
    assert_eq!(*heard.opened.borrow(), [(4, false)]);
}

#[test]
fn an_app_says_it_is_remembered_for_the_type_of_the_document() {
    let mut rows = catalogue();
    rows.push(Listed {
        browser_id: "app:irfanview/i_view64.exe".to_owned(),
        name: "IrfanView".to_owned(),
        first_of_group: true,
        ..Default::default()
    });
    let (window, _) = picker(Look::List, &rows);
    let document = "file:///C:/Users/ana/Report.PDF";
    dress(&window, &spanish(), document, Some("Slack"), &rows);
    settle();
    let mut said = Vec::new();
    for _ in 0..2 {
        press(&window, Key::Tab);
        for end in [Key::Home, Key::End] {
            press(&window, end);
            said.push(window.get_read_out().to_string());
        }
    }
    assert_eq!(
        said,
        [
            "Todo archivo .pdf se abrirá siempre en Chrome · Personal",
            "Todo archivo .pdf se abrirá siempre en IrfanView",
            "Todo lo que llegue desde Slack se abrirá siempre en Chrome · Personal",
            "Todo archivo .pdf que llegue desde Slack se abrirá siempre en IrfanView",
        ]
    );
}

#[test]
fn choosing_with_the_pointer_scrolls_nothing() {
    for look in [Look::List, Look::Keys, Look::Text, Look::Bear, Look::Tiles] {
        let (window, _) = picker(look, &crowd(24));
        press(&window, Key::End);
        press(&window, Key::UpArrow);
        let before: Vec<_> = drawn_rows(&window)
            .iter()
            .map(|(_, one)| one.absolute_position().y)
            .collect();
        let shown = drawn_rows(&window)
            .into_iter()
            .map(|(row, one)| (row, one.absolute_position(), one.size()))
            .filter(|(_, at, size)| {
                at.y >= 110.0 && at.y + size.height < window.get_wanted_height() - 80.0
            })
            .map(|(row, at, _)| (row, at.x + 12.0, at.y + 4.0))
            .next()
            .expect("a destination in sight");
        move_to(&window, shown.1, shown.2);
        move_to(&window, shown.1 + 2.0, shown.2);
        assert_eq!(window.get_chosen_at(), shown.0 as i32, "{look:?}");
        let after: Vec<_> = drawn_rows(&window)
            .iter()
            .map(|(_, one)| one.absolute_position().y)
            .collect();
        assert_eq!(before, after, "{look:?}");
    }
}

#[test]
fn escape_puts_an_open_menu_away_before_the_picker() {
    let (window, heard) = picker(Look::List, &catalogue());
    window.set_more_open(true);
    press(&window, Key::Escape);
    assert!(!window.get_more_open());
    assert!(heard.asked.borrow().is_empty());
    press(&window, Key::Escape);
    assert_eq!(*heard.asked.borrow(), ["dismissed"]);
}

/// Where the «+N» of the first browser is drawn.
fn plus(window: &Picker, id: &str) -> (f32, f32) {
    let found = ElementHandle::find_by_element_id(window, id)
        .find(|one| one.size().width > 0.0)
        .expect("a +N");
    let (at, size) = (found.absolute_position(), found.size());
    (at.x + size.width / 2.0, at.y + size.height / 2.0)
}

#[test]
fn escape_puts_the_list_of_profiles_away_before_the_picker() {
    let profiles = ["a", "b", "c", "d", "e", "f"];
    let rows = destinations(&[
        browser("Chrome", &profiles, true),
        browser("Edge", &[], true),
        browser("Firefox", &[], true),
        browser("Brave", &[], true),
    ]);
    for (look, id) in [
        (Look::Bear, "CardsLook::more-box"),
        (Look::Tiles, "Tile::more-box"),
    ] {
        let (window, heard) = picker(look, &rows);
        let (x, y) = plus(&window, id);
        click(&window, x, y);
        press(&window, Key::Escape);
        assert!(
            heard.asked.borrow().is_empty(),
            "{look:?}: only the list goes"
        );
        press(&window, Key::Escape);
        assert_eq!(*heard.asked.borrow(), ["dismissed"], "{look:?}");
    }
}

#[test]
fn a_screen_reader_hears_the_sentence_and_finds_one_destination_chosen() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        press(&window, Key::Tab);
        press(&window, Key::End);
        let live = once(
            ElementQuery::from_root(&window)
                .match_descendants()
                .match_predicate(|one| one.accessible_live_region().is_some())
                .find_all(),
        );
        assert_eq!(live.len(), 1, "{look:?}");
        assert_eq!(
            live[0].accessible_label().as_deref(),
            Some("Esta dirección exacta se abrirá siempre en Firefox"),
            "{look:?}"
        );
        assert_eq!(selected(&window), [5], "{look:?}");
        assert!(
            drawn_rows(&window)
                .iter()
                .all(|(_, one)| one.accessible_item_selectable() == Some(true)),
            "{look:?}"
        );
    }
}

#[test]
fn a_screen_reader_knows_which_reach_is_chosen_in_the_track() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        press(&window, Key::Tab);
        let checked: Vec<_> = having(&window, AccessibleRole::RadioButton)
            .into_iter()
            .filter(|one| one.accessible_checked() == Some(true))
            .filter_map(|one| one.accessible_label())
            .collect();
        assert_eq!(checked, ["Esta URL"], "{look:?}");
    }
}

#[test]
fn what_a_link_cannot_do_is_not_drawn_and_the_keys_never_land_on_it() {
    let (window, _) = picker(Look::List, &catalogue());
    let words = spanish();
    dress(&window, &words, "https://example.com/", None, &catalogue());
    settle();
    let drawn: Vec<_> = having(&window, AccessibleRole::RadioButton)
        .into_iter()
        .filter_map(|one| one.accessible_label())
        .collect();
    assert_eq!(drawn, ["Solo esta vez", "Todo el sitio", "Esta URL"]);
    let seen = Rc::new(Cell::new(0));
    for _ in 0..7 {
        press(&window, Key::Tab);
        seen.set(seen.get().max(window.get_reach_index()));
    }
    assert_eq!(seen.get(), 3, "nothing behind «More» to reach either");
}

#[test]
fn the_buttons_of_the_header_say_the_key_that_does_the_same() {
    for look in LOOKS {
        let (window, _) = picker(look, &catalogue());
        let said = |label: &str| {
            ElementHandle::find_by_accessible_label(&window, label)
                .find_map(|one| one.accessible_description())
                .map(String::from)
        };
        assert_eq!(
            said("Abrir en privado").as_deref(),
            Some("Mayús"),
            "{look:?}"
        );
        assert_eq!(
            said("Copiar la dirección").as_deref(),
            Some("Ctrl C"),
            "{look:?}"
        );
        assert_eq!(said("Cerrar").as_deref(), Some("Esc"), "{look:?}");
    }
}
