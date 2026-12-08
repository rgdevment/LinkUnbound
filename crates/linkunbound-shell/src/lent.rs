use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

use linkunbound_shell::Notice;
use linkunbound_shell::platform::{Current, Focus};
use slint::ComponentHandle;
use slint::winit_030::winit::event::WindowEvent;
use slint::winit_030::{EventResult, WinitWindowAccessor};

use crate::{ByRule, Ui, announce, fire, pick, store, ui};

/// A notice not focused by then never will be: the browser goes with the link's own leave.
const FOCUS_COMES_WITHIN: Duration = Duration::from_millis(500);

thread_local! {
    static WAITING: RefCell<Option<ByRule>> = const { RefCell::new(None) };
}

pub fn waits_for_the_notice(ui: &Ui) -> bool {
    waits(
        Current.the_browser_waits_for_the_notice(),
        store().prefs().notify_on_rule,
        ui.picker.window().is_visible() || ui.notice.window().is_visible(),
    )
}

pub fn after_the_notice(ui: &Rc<Ui>, by_rule: ByRule) {
    go();
    announce(ui, &by_rule.fired);
    WAITING.with(|waiting| waiting.replace(Some(by_rule)));
    ui.notice_wait
        .start(slint::TimerMode::SingleShot, FOCUS_COMES_WITHIN, go);
}

/// A window of ours already up takes no keyboard on showing, so the link's leave stays alive.
const fn waits(compositor_asks: bool, notice_wanted: bool, ours_up: bool) -> bool {
    compositor_asks && notice_wanted && !ours_up
}

pub fn listen(notice: &Notice) {
    notice.window().on_winit_window_event(heard);
}

fn heard(window: &slint::Window, event: &WindowEvent) -> EventResult {
    if matches!(event, WindowEvent::Focused(true)) && is_waiting() {
        Current.notice_lends_its_focus(window);
        go();
    }
    EventResult::Propagate
}

fn is_waiting() -> bool {
    WAITING.with(|waiting| waiting.borrow().is_some())
}

/// A new link does not wait behind one still waiting, nor hand it its own leave.
pub fn go() {
    let Some(ui) = ui() else { return };
    ui.notice_wait.stop();
    let Some(by_rule) = WAITING.with(RefCell::take) else {
        return;
    };
    if fire(&by_rule) {
        ui.launched_at.set(Some(std::time::Instant::now()));
    } else {
        pick(&ui, by_rule.url, by_rule.source);
    }
}

#[cfg(test)]
mod tests {
    use super::{go, is_waiting, waits};

    #[test]
    fn only_a_compositor_that_asks_with_a_notice_wanted_and_nothing_of_ours_up_waits() {
        assert!(waits(true, true, false));
        assert!(!waits(false, true, false));
        assert!(!waits(true, false, false));
        assert!(!waits(true, true, true));
    }

    #[test]
    fn with_nothing_waiting_the_go_starts_nothing() {
        assert!(!is_waiting());
        go();
        assert!(!is_waiting());
    }
}
