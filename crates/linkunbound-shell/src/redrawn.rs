use std::cell::RefCell;

use linkunbound_core::Strings;
use linkunbound_shell::Picker;
use slint::ComponentHandle;

use crate::{Shown, dress, look, physical_icon_side, rows, ui};

/// A window reports a scale of one until it exists, which on Wayland is only after `show()`.
pub fn for_the_scale(picker: &Picker, words: &Strings, shown: &RefCell<Shown>) {
    let drawn_at = physical_icon_side(picker);
    let held = shown.borrow();
    if held.rows.is_empty() || held.icon_side == drawn_at {
        return;
    }
    look::put_in_place(picker);
    let redrawn = rows(drawn_at, held.url.as_deref().unwrap_or_default());
    if let Some(url) = held.url.as_deref() {
        let label = held.source.as_ref().map(|origin| origin.label.as_str());
        dress(picker, words, url, label, &redrawn);
    }
    drop(held);
    let mut held = shown.borrow_mut();
    held.rows = redrawn;
    held.icon_side = drawn_at;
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
            for_the_scale(&ui.picker, &ui.words.get(), &ui.shown);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::{after_the_listener, for_the_scale};
    use crate::{Shown, physical_icon_side};
    use linkunbound_core::Language;
    use linkunbound_shell::{Listed, Picker};
    use std::cell::RefCell;

    #[test]
    fn icons_already_at_the_window_s_side_or_none_at_all_are_left_alone() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = Picker::new().expect("a window");
        let words = Language::of_code("en").expect("en is embedded").strings();
        let side = physical_icon_side(&picker);
        let row = Listed {
            browser_id: "chrome".to_owned(),
            profile_id: None,
            name: "Chrome".to_owned(),
            profile: String::new(),
            icon: None,
            can_private: false,
            key: None,
        };
        let shown = RefCell::new(Shown {
            rows: vec![row],
            icon_side: side,
            ..Shown::default()
        });
        for_the_scale(&picker, &words, &shown);
        assert_eq!(shown.borrow().rows[0].browser_id, "chrome");
        let none = RefCell::new(Shown {
            icon_side: side + 1,
            ..Shown::default()
        });
        for_the_scale(&picker, &words, &none);
        assert_eq!(none.borrow().icon_side, side + 1);
        after_the_listener();
    }
}
