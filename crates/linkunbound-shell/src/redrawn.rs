use std::cell::RefCell;

use linkunbound_core::Strings;
use linkunbound_shell::{Listed, Picker};
use slint::ComponentHandle;

use crate::{Shown, dress, look, physical_icon_side, rows, ui};

/// A window reports a scale of one until it exists, which on Wayland is only after `show()`.
pub fn just_shown(picker: &Picker, words: &Strings, shown: &RefCell<Shown>) {
    let Some((side, redrawn)) = at_the_side_now(picker, shown) else {
        return;
    };
    look::put_in_place(picker);
    let held = shown.borrow();
    if let Some(url) = held.url.as_deref() {
        let label = held.source.as_ref().map(|origin| origin.label.as_str());
        dress(picker, words, url, label, &redrawn);
    }
    drop(held);
    kept(shown, side, redrawn);
}

/// What the person chose stays as it was: only the icons change.
fn icons_only(picker: &Picker, shown: &RefCell<Shown>) {
    if let Some((side, redrawn)) = at_the_side_now(picker, shown) {
        linkunbound_shell::show_rows(picker, &redrawn);
        kept(shown, side, redrawn);
    }
}

fn at_the_side_now(picker: &Picker, shown: &RefCell<Shown>) -> Option<(Option<u32>, Vec<Listed>)> {
    let side = physical_icon_side(picker);
    let held = shown.borrow();
    if held.rows.is_empty() || held.icon_side == side {
        return None;
    }
    Some((side, rows(side, held.url.as_deref().unwrap_or_default())))
}

fn kept(shown: &RefCell<Shown>, side: Option<u32>, redrawn: Vec<Listed>) {
    let mut held = shown.borrow_mut();
    held.rows = redrawn;
    held.icon_side = side;
    drop(held);
    if let Some(ui) = ui() {
        ui.refresh_strip();
    }
}

pub fn after_the_listener() {
    slint::Timer::single_shot(std::time::Duration::ZERO, || {
        if let Some(ui) = ui()
            && ui.picker.window().is_visible()
        {
            look::put_in_place_again(&ui.picker);
            icons_only(&ui.picker, &ui.shown);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{after_the_listener, icons_only, just_shown};
    use crate::{Shown, physical_icon_side};
    use linkunbound_core::Language;
    use linkunbound_shell::{Listed, Picker};
    use std::cell::RefCell;

    fn chrome() -> Listed {
        Listed {
            browser_id: "chrome".to_owned(),
            profile_id: None,
            name: "Chrome".to_owned(),
            profile: String::new(),
            icon: None,
            can_private: false,
            key: None,
            ..Default::default()
        }
    }

    #[test]
    fn icons_already_at_the_window_s_side_or_none_at_all_are_left_alone() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = Picker::new().expect("a window");
        let words = Language::of_code("en").expect("en is embedded").strings();
        let side = physical_icon_side(&picker);
        let shown = RefCell::new(Shown {
            rows: vec![chrome()],
            icon_side: side,
            ..Shown::default()
        });
        just_shown(&picker, &words, &shown);
        icons_only(&picker, &shown);
        assert_eq!(shown.borrow().rows[0].browser_id, "chrome");
        let none = RefCell::new(Shown {
            icon_side: side.map(|s| s + 1),
            ..Shown::default()
        });
        just_shown(&picker, &words, &none);
        icons_only(&picker, &none);
        assert_eq!(none.borrow().icon_side, side.map(|s| s + 1));
        after_the_listener();
    }
}
