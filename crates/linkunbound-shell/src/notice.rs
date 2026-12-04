use std::rc::Rc;

use linkunbound_core::Strings;
use linkunbound_shell::Notice;
use linkunbound_shell::platform::{Current, Focus, Placing};
use slint::ComponentHandle;

use crate::{Ui, host, native_handle, physical, store, ui};

const NOTICE_SECONDS: i32 = 6;
const NOTICE_MARGIN: f32 = 16.0;

/// Never focused: it must not take the keyboard from whatever is being done.
pub fn flash(notice: &Notice, headline: String, reason: String, undo: Option<&str>) {
    notice.set_headline(headline.into());
    notice.set_reason(reason.into());
    notice.set_undo_label(undo.unwrap_or_default().into());
    notice.set_undoable(undo.is_some());
    notice.set_left(NOTICE_SECONDS);
    let _ = notice.show();
    if let Some(handle) = native_handle(notice.window()) {
        host::keep_off_the_taskbar(handle, linkunbound_shell::CLASSIC_CORNER);
        host::never_activates(handle);
    }
    in_the_corner(notice);
    if <Current as Focus>::YIELDS_AFTER_A_NOTICE
        && !ui().is_some_and(|ui| ui.picker.window().is_visible())
    {
        Current.let_whoever_opens_next_come_forward();
    }
}

/// Once, after the update: everybody moves to the bear. Settings opens on its own to tell what
/// the version brings, and the look can be changed there.
pub fn after_the_bear(state: &Rc<Ui>) {
    if moved_to_the_bear(&store()) {
        state.obey(&store().prefs());
    }
}

fn moved_to_the_bear(store: &linkunbound_core::Store) -> bool {
    let mut moved = false;
    let _ = store.edit_prefs(|prefs| {
        let before = prefs.schema_version;
        moved = prefs.meets_the_bear().is_some();
        prefs.schema_version != before
    });
    moved
}

pub fn noted(area: &'static str, what: &str) {
    linkunbound_core::note(store().dir(), area, what);
}

pub fn troubled(area: &'static str, what: &str, said: impl FnOnce(&Strings) -> (String, String)) {
    noted(area, what);
    let Some(ui) = ui() else { return };
    let (headline, reason) = said(&ui.words.get());
    ui.firing.replace(None);
    flash(&ui.notice, headline, reason, None);
    ui.count_down();
    if ui.picker.window().is_visible()
        && let Some(handle) = native_handle(ui.picker.window())
    {
        Current.take_the_keyboard(handle);
    }
}

/// The corner of the screen the click happened on, where a notice is looked for; left to the
/// window manager it opened wherever the last one did, usually another screen, and the six
/// seconds passed unseen.
fn in_the_corner(notice: &Notice) {
    let Some((cx, cy)) = Current.cursor() else {
        return;
    };
    let Some((x, y, width, height)) = Current.work_area_at(cx, cy) else {
        return;
    };
    let scale = if cfg!(target_os = "macos") {
        1.0
    } else {
        f64::from(notice.window().scale_factor())
    };
    let size = |logical: f32| physical(logical, scale);
    let at_x = x + width - size(notice.get_wanted_width()) - size(NOTICE_MARGIN);
    let at_y = y + height - size(notice.get_wanted_height()) - size(NOTICE_MARGIN);
    #[cfg(target_os = "macos")]
    notice
        .window()
        .set_position(slint::LogicalPosition::new(at_x as f32, at_y as f32));
    #[cfg(not(target_os = "macos"))]
    notice
        .window()
        .set_position(slint::PhysicalPosition::new(at_x, at_y));
}

#[cfg(test)]
mod tests {
    use super::{flash, moved_to_the_bear};
    use linkunbound_core::{PickerStyle, Store};
    use linkunbound_shell::Notice;

    /// A look chosen before the update moves to the bear once, and is left alone after that.
    #[test]
    fn the_bear_is_met_once() {
        let dir = std::env::temp_dir().join(format!("linkunbound-bear-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let store = Store::at(&dir);
        let _ = store.edit_prefs(|prefs| {
            prefs.picker_style = PickerStyle::Sheet;
            prefs.schema_version = 0;
            true
        });
        assert!(moved_to_the_bear(&store));
        assert_eq!(store.prefs().picker_style, PickerStyle::Bear);

        let _ = store.edit_prefs(|prefs| {
            prefs.picker_style = PickerStyle::Compact;
            true
        });
        assert!(!moved_to_the_bear(&store), "once is enough");
        assert_eq!(store.prefs().picker_style, PickerStyle::Compact);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_notice_about_trouble_offers_nothing_to_undo() {
        i_slint_backend_testing::init_no_event_loop();
        let notice = Notice::new().expect("a notice");

        flash(&notice, "Opened".into(), "by a rule".into(), Some("Undo"));
        assert!(notice.get_undoable());
        assert_eq!(notice.get_undo_label(), "Undo");

        flash(
            &notice,
            "The rule could not open Firefox".into(),
            "why".into(),
            None,
        );
        assert!(!notice.get_undoable());
        assert_eq!(notice.get_headline(), "The rule could not open Firefox");
    }
}
