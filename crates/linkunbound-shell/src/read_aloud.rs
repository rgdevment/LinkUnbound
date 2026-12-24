//! What a screen reader is told of the picker: the item it follows, the lists and the controls.

use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use i_slint_backend_testing::{
    AccessibleLiveness, AccessibleRole, ElementHandle, ElementQuery, ElementRoot,
};
use linkunbound_core::{Browser, Language, Profile, Strings};
use slint::platform::{Key, WindowEvent};
use slint::{ComponentHandle, Model, SharedString};

use crate::{
    Listed, Look, Notice, Picker, Strip, destinations, drawn_look, dress, show_strip, steer,
};

const LOOKS: [Look; 7] = [
    Look::Bear,
    Look::List,
    Look::Tiles,
    Look::Compact,
    Look::Keys,
    Look::Orbit,
    Look::Text,
];

const LINK: &str = "https://docs.example.com/guias/uno?x=1";

fn spanish() -> Strings {
    Language::of_code("es").expect("es is embedded").strings()
}

fn browser(name: &str, profiles: usize, private: bool) -> Browser {
    Browser {
        id: name.to_owned(),
        name: name.to_owned(),
        exe: format!("{name}.exe"),
        profiles: (1..=profiles)
            .map(|at| Profile {
                id: format!("p{at}"),
                name: format!("Perfil {at}"),
                ..Default::default()
            })
            .collect(),
        private_flag: private.then(|| "--incognito".to_owned()),
        ..Default::default()
    }
}

/// Six profiles, three, and two browsers without; two of the five open no private windows.
fn mixed() -> Vec<Browser> {
    vec![
        browser("Chrome", 6, true),
        browser("Edge", 3, true),
        browser("Vivaldi", 0, false),
        browser("Firefox", 0, true),
        browser("Opera", 3, false),
    ]
}

/// The mixed ones, nine destinations so Orbit keeps some behind a «+N», and few enough rows for
/// Orbit to draw them ungrouped.
fn catalogues() -> Vec<Vec<Listed>> {
    let mut nine = mixed();
    nine.extend((1..=5).map(|at| browser(&format!("Otro {at}"), 0, true)));
    vec![
        destinations(&mixed()),
        destinations(&nine),
        destinations(&mixed()[1..]),
    ]
}

/// The look asked for, or the one the resident draws in its place for these rows.
fn picker(look: Look, rows: &[Listed], grouped: bool) -> (Picker, Look) {
    thread_local!(static BACKEND: () = i_slint_backend_testing::init_no_event_loop());
    BACKEND.with(|()| ());
    let drawn = drawn_look(look, rows, grouped);
    let window = Picker::new().expect("a window");
    window.set_look(drawn);
    window.set_group_profiles(grouped);
    window.set_halo(0.0);
    dress(&window, &spanish(), LINK, Some("Slack"), rows);
    steer(&window);
    window.show().expect("shown");
    window.window().set_size(slint::LogicalSize::new(
        window.get_wanted_width(),
        window.get_wanted_height(),
    ));
    window
        .window()
        .dispatch_event(WindowEvent::WindowActiveChanged(true));
    settle();
    (window, drawn)
}

/// Lets what changed reach what is drawn: a choice may unfold a line and then scroll to it.
fn settle() {
    for _ in 0..3 {
        i_slint_backend_testing::mock_elapsed_time(Duration::from_millis(200));
    }
}

fn press(window: &Picker, key: Key) {
    let text = SharedString::from(key);
    window
        .window()
        .dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
    window
        .window()
        .dispatch_event(WindowEvent::KeyReleased { text });
    settle();
}

fn elements(window: &impl ElementRoot) -> Vec<ElementHandle> {
    ElementQuery::from_root(window).find_all()
}

fn having(window: &impl ElementRoot, role: AccessibleRole) -> Vec<ElementHandle> {
    elements(window)
        .into_iter()
        .filter(|one| one.accessible_role() == Some(role))
        .collect()
}

fn selected(window: &Picker) -> Vec<ElementHandle> {
    elements(window)
        .into_iter()
        .filter(|one| one.accessible_item_selected() == Some(true))
        .collect()
}

fn label_of(one: &ElementHandle) -> String {
    one.accessible_label().map(String::from).unwrap_or_default()
}

fn said(found: &[ElementHandle]) -> Vec<(Option<AccessibleRole>, Option<usize>, String)> {
    found
        .iter()
        .map(|one| {
            (
                one.accessible_role(),
                one.accessible_item_index(),
                label_of(one),
            )
        })
        .collect()
}

#[test]
fn a_screen_reader_finds_exactly_one_selected_item_wherever_the_choice_is() {
    let mut wrong = Vec::new();
    let mut stood_for = Vec::new();
    for rows in catalogues() {
        for look in LOOKS {
            for grouped in [true, false] {
                let (window, drawn) = picker(look, &rows, grouped);
                let shut = (0..rows.len()).filter(|&at| !rows[at].can_private);
                let open = (0..rows.len()).map(|at| (at, false));
                for (at, private) in open.chain(shut.map(|at| (at, true))) {
                    window.set_chosen_at(i32::try_from(at).expect("few rows"));
                    window.set_private_on(private);
                    settle();
                    let found = selected(&window);
                    let right = match found.as_slice() {
                        [one] if label_of(one).is_empty() => false,
                        [one] if one.accessible_role() == Some(AccessibleRole::ListItem) => {
                            one.accessible_item_index() == Some(at)
                        }
                        [one] => {
                            let more = matches!(drawn, Look::Bear | Look::Tiles)
                                && one.accessible_role() == Some(AccessibleRole::Button)
                                && label_of(one).contains('+');
                            if more {
                                stood_for.push((drawn, grouped));
                            }
                            more
                        }
                        _ => false,
                    };
                    if !right {
                        wrong.push(format!(
                            "{look:?} as {drawn:?}, grouped {grouped}, {} rows, on {at}, private {private}: {:?}",
                            rows.len(),
                            said(&found)
                        ));
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    for look in [Look::Bear, Look::Tiles] {
        assert!(
            stood_for.contains(&(look, true)),
            "{look:?}: no row was ever behind a «+N», so that was not tried"
        );
    }
}

#[test]
fn every_look_has_a_list_of_every_row_and_items_that_name_their_browser() {
    for rows in catalogues() {
        for look in LOOKS {
            for grouped in [true, false] {
                let (window, drawn) = picker(look, &rows, grouped);
                let case = format!("{look:?} as {drawn:?}, grouped {grouped}");
                let counts: Vec<_> = having(&window, AccessibleRole::List)
                    .iter()
                    .filter_map(ElementHandle::accessible_item_count)
                    .collect();
                assert_eq!(counts, [rows.len()], "{case}");
                for private in [false, true] {
                    window.set_private_on(private);
                    settle();
                    let items = having(&window, AccessibleRole::ListItem);
                    assert!(!items.is_empty(), "{case}");
                    for item in items {
                        let at = item.accessible_item_index().expect("a row of its own");
                        let row = &rows[at];
                        let label = label_of(&item);
                        assert!(
                            label.contains(&row.shown_name()),
                            "{case}: row {at} of {} is read as «{label}»",
                            row.name
                        );
                        assert_eq!(
                            item.accessible_enabled(),
                            Some(!private || row.can_private),
                            "{case}: private {private}, «{label}»"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn every_look_reads_the_private_switch_and_the_copy_and_close_buttons() {
    let words = spanish();
    let rows = destinations(&mixed());
    for look in LOOKS {
        let (window, _) = picker(look, &rows, true);
        for on in [false, true] {
            window.set_private_on(on);
            settle();
            let boxes = having(&window, AccessibleRole::Checkbox);
            assert_eq!(boxes.len(), 1, "{look:?}");
            assert_eq!(label_of(&boxes[0]), words.picker_private, "{look:?}");
            assert_eq!(boxes[0].accessible_checked(), Some(on), "{look:?}");
        }
        let buttons: Vec<_> = having(&window, AccessibleRole::Button)
            .iter()
            .map(label_of)
            .collect();
        for wanted in [words.picker_copy, words.picker_close] {
            assert!(
                buttons.iter().any(|label| label == wanted),
                "{look:?}: no «{wanted}» among {buttons:?}"
            );
        }
    }
}

#[test]
fn every_look_but_orbit_reads_one_reach_checked_among_radio_buttons() {
    let rows = destinations(&mixed());
    for look in LOOKS.into_iter().filter(|look| *look != Look::Orbit) {
        let (window, _) = picker(look, &rows, true);
        for reach in window.get_reaches().iter() {
            window.set_reach_index(reach.index);
            settle();
            let checked: Vec<_> = having(&window, AccessibleRole::RadioButton)
                .iter()
                .filter(|one| one.accessible_checked() == Some(true))
                .map(label_of)
                .collect();
            assert_eq!(checked, [reach.label.to_string()], "{look:?}");
        }
    }
}

#[test]
fn orbit_reads_the_reach_on_a_button_whose_action_moves_to_the_next_one() {
    let (window, drawn) = picker(Look::Orbit, &destinations(&mixed()), true);
    assert_eq!(drawn, Look::Orbit);
    let dead: Vec<bool> = window
        .get_all_reaches()
        .iter()
        .map(|one| one.dead)
        .collect();
    let mut turned = 0;
    loop {
        let held = window.get_reach_index();
        let full = window.get_reach_said().to_string();
        let turns: Vec<_> = having(&window, AccessibleRole::Button)
            .into_iter()
            .filter(|one| label_of(one).ends_with(&format!(": {full}")))
            .collect();
        assert_eq!(turns.len(), 1, "on «{full}»");
        let next = crate::next_live(&dead, held, 1);
        if next == held {
            break;
        }
        turns[0].invoke_accessible_default_action();
        settle();
        assert_eq!(window.get_reach_index(), next);
        assert_ne!(window.get_reach_said().to_string(), full);
        turned += 1;
    }
    assert!(turned > 3, "the ones behind «More» too: {turned}");
}

fn live(window: &Picker) -> String {
    let found: Vec<_> = elements(window)
        .into_iter()
        .filter(|one| {
            one.accessible_live_region()
                .is_some_and(|how| how != AccessibleLiveness::Off)
        })
        .collect();
    assert_eq!(found.len(), 1, "one live region: {:?}", said(&found));
    assert_eq!(
        found[0].accessible_live_region(),
        Some(AccessibleLiveness::Polite)
    );
    let label = label_of(&found[0]);
    let read_out = window.get_read_out();
    assert!(!read_out.is_empty());
    assert!(
        label.contains(read_out.as_str()),
        "«{label}» does not say «{read_out}»"
    );
    label
}

#[test]
fn every_look_has_one_polite_live_region_that_follows_the_choice_and_the_reach() {
    let rows = destinations(&mixed());
    for look in LOOKS {
        for grouped in [true, false] {
            let (window, _) = picker(look, &rows, grouped);
            let first = live(&window);
            window.set_chosen_at(i32::try_from(rows.len() - 1).expect("few rows"));
            settle();
            let last = live(&window);
            assert_ne!(first, last, "{look:?}, grouped {grouped}");
            window.set_reach_index(3);
            settle();
            assert_ne!(last, live(&window), "{look:?}, grouped {grouped}");
        }
    }
}

#[test]
fn the_selected_item_is_the_update_button_the_keys_rest_on() {
    let words = spanish();
    let strip = Strip {
        stage: "offer",
        line: "Hay una versión nueva".to_owned(),
        detail: String::new(),
        button: "Actualizar".to_owned(),
        far: 0,
    };
    for look in LOOKS {
        let (window, drawn) = picker(look, &destinations(&mixed()), true);
        window.set_update_link("Novedades".into());
        show_strip(&window, Some(&strip));
        settle();
        press(&window, Key::UpArrow);
        let steps = [
            (None, "Actualizar"),
            (Some(Key::RightArrow), words.update_later),
            (Some(Key::LeftArrow), "Actualizar"),
            (Some(Key::LeftArrow), "Novedades"),
        ];
        for (key, wanted) in steps {
            if let Some(key) = key {
                press(&window, key);
            }
            assert!(window.get_in_strip(), "{look:?}");
            let found = selected(&window);
            assert_eq!(
                said(&found),
                [(Some(AccessibleRole::Button), None, wanted.to_owned())],
                "{look:?} as {drawn:?}"
            );
            live(&window);
        }
    }
}

#[test]
fn the_selected_item_is_the_card_that_adds_a_browser_while_the_keys_are_on_it() {
    let words = spanish();
    for browsers in [1, 2] {
        let all = [browser("Edge", 0, true), browser("Firefox", 0, true)];
        let rows = destinations(&all[..browsers]);
        let (window, _) = picker(Look::Bear, &rows, true);
        window.set_chosen_at(i32::try_from(rows.len()).expect("few rows"));
        settle();
        assert!(window.get_on_add(), "{browsers} browsers");
        assert_eq!(
            said(&selected(&window)),
            [(
                Some(AccessibleRole::Button),
                None,
                format!("{} {}", words.picker_add, words.picker_add_more)
            )],
            "{browsers} browsers"
        );
    }
}

#[test]
fn the_profiles_behind_more_hang_from_their_card_when_a_reader_opens_them() {
    let (window, _) = picker(Look::Bear, &destinations(&mixed()), true);
    let more = having(&window, AccessibleRole::Button)
        .into_iter()
        .find(|one| label_of(one).starts_with("Chrome +"))
        .expect("a «+N» on the first card");
    more.invoke_accessible_default_action();
    settle();
    let list = ElementHandle::find_by_element_id(&window, "CardsLook::popup")
        .next()
        .expect("the list");
    let card = ElementHandle::find_by_element_id(&window, "CardsLook::card")
        .next()
        .expect("the first card");
    assert_eq!(list.absolute_position().x, card.absolute_position().x);
}

#[test]
fn expanding_what_says_it_expands_opens_it_and_never_closes_it() {
    let mut nine = mixed();
    nine.extend((1..=4).map(|at| browser(&format!("Otro {at}"), 0, true)));
    for look in [Look::Bear, Look::Orbit] {
        let (window, drawn) = picker(look, &destinations(&nine), true);
        assert_eq!(drawn, look);
        let closed = |window: &Picker| {
            elements(window).into_iter().find(|one| {
                one.accessible_expandable() == Some(true)
                    && one.accessible_expanded() == Some(false)
            })
        };
        let opener = closed(&window).expect("something to expand");
        for _ in 0..2 {
            opener.invoke_accessible_expand_action();
            settle();
            assert_eq!(opener.accessible_expanded(), Some(true), "{look:?}");
        }
    }
}

fn notice(undoable: bool) -> Notice {
    i_slint_backend_testing::init_no_event_loop();
    let words = spanish();
    let window = Notice::new().expect("a notice");
    window.set_headline("Abierto en Firefox".into());
    window.set_reason("Por una regla de docs.example.com".into());
    window.set_spoken("Abierto en Firefox. Por una regla de docs.example.com".into());
    window.set_undo_label(words.notice_undo.into());
    window.set_close_label(words.picker_close.into());
    window.set_undoable(undoable);
    window.show().expect("shown");
    window.window().set_size(slint::LogicalSize::new(
        window.get_wanted_width(),
        window.get_wanted_height(),
    ));
    settle();
    window
}

#[test]
fn the_notice_names_its_undo_and_close_buttons_and_each_does_only_its_own_work() {
    let words = spanish();
    let window = notice(true);
    let undone = Rc::new(Cell::new(0));
    let dismissed = Rc::new(Cell::new(0));
    let count = Rc::clone(&undone);
    window.on_undo(move || count.set(count.get() + 1));
    let count = Rc::clone(&dismissed);
    window.on_dismissed(move || count.set(count.get() + 1));

    let buttons = having(&window, AccessibleRole::Button);
    let names: Vec<_> = buttons.iter().map(label_of).collect();
    assert_eq!(names, [words.notice_undo, words.picker_close]);

    buttons[0].invoke_accessible_default_action();
    assert_eq!((undone.get(), dismissed.get()), (1, 0));
    buttons[1].invoke_accessible_default_action();
    assert_eq!((undone.get(), dismissed.get()), (1, 1));
}

#[test]
fn a_notice_with_nothing_to_undo_has_only_the_close_button() {
    let window = notice(false);
    let names: Vec<_> = having(&window, AccessibleRole::Button)
        .iter()
        .map(label_of)
        .collect();
    assert_eq!(names, [spanish().picker_close]);
}

#[test]
fn the_notice_has_one_polite_live_region_that_says_what_is_spoken() {
    let window = notice(true);
    let found: Vec<_> = elements(&window)
        .into_iter()
        .filter(|one| {
            one.accessible_live_region()
                .is_some_and(|how| how != AccessibleLiveness::Off)
        })
        .collect();
    assert_eq!(found.len(), 1, "one live region: {:?}", said(&found));
    assert_eq!(
        found[0].accessible_live_region(),
        Some(AccessibleLiveness::Polite)
    );
    assert_eq!(label_of(&found[0]), window.get_spoken().as_str());
}

#[test]
fn a_long_site_goes_on_under_the_first_line_and_never_past_the_notice() {
    let window = notice(true);
    let tall = |site: &str| {
        window.set_reason(spanish().notice_by_rule(site).into());
        settle();
        ElementHandle::find_by_element_id(&window, "Notice::why")
            .next()
            .expect("the reason")
            .size()
            .height
    };
    let one_line = tall("a.es");
    assert!(tall("remember.example.com") > one_line * 1.5);
    assert!(tall(&"muy.largo.".repeat(25)) <= 45.0);
}

#[test]
fn the_countdown_of_the_notice_is_never_read_and_changes_nothing_that_is() {
    let window = notice(true);
    let labels = |left: i32| {
        window.set_left(left);
        settle();
        let labels: Vec<_> = elements(&window).iter().map(label_of).collect();
        assert!(
            !labels.contains(&left.to_string()),
            "the countdown {left} is read: {labels:?}"
        );
        labels
    };
    let first = labels(6);
    for left in [5, 1, 0] {
        assert_eq!(labels(left), first, "with {left} left");
    }
}
