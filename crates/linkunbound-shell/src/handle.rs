//! The window the system knows the picker by, and what its focus is asked about.

use linkunbound_shell::platform::{Current, Focus, NO_WINDOW};

/// The system's own window (an XID on X11, also what Focus takes the keyboard with), which winit hides.
pub fn native_handle(window: &slint::Window) -> Option<isize> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match window.window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(win32) => Some(win32.hwnd.get()),
        RawWindowHandle::AppKit(appkit) => Some(appkit.ns_view.as_ptr() as isize),
        RawWindowHandle::Xlib(xlib) => isize::try_from(xlib.window).ok(),
        _ => None,
    }
}

/// What the picker's focus is asked about; nothing where the system can say nothing of it.
pub fn asked_about(window: &slint::Window) -> Option<isize> {
    or_what_is_heard::<Current>(native_handle(window))
}

/// Wayland names no window, yet the picker hears its own focus: the stand-in asks after that,
/// which is false until the picker has held the focus, so nothing is armed before it.
fn or_what_is_heard<F: Focus>(handle: Option<isize>) -> Option<isize> {
    handle.or(F::HEARS_ITS_OWN_FOCUS.then_some(NO_WINDOW))
}

/// Whether the front is the picker's or the notice's. Where only the picker's own focus is heard,
/// a notice that came up over it took the focus without the person giving it away.
pub fn front_is_ours(notice: &slint::Window) -> bool {
    or_the_notice(&Current, notice.is_visible())
}

fn or_the_notice<F: Focus>(system: &F, notice_up: bool) -> bool {
    system.front_is_ours() || (F::HEARS_ITS_OWN_FOCUS && notice_up)
}

#[cfg(test)]
mod tests {
    use super::{asked_about, front_is_ours, or_the_notice, or_what_is_heard};
    use linkunbound_shell::platform::fake::{self, MacLike, OtherLike, WindowsLike};
    use linkunbound_shell::platform::{Current, Focus, NO_WINDOW};
    use slint::ComponentHandle;

    #[test]
    fn a_handle_the_system_gave_is_kept_where_nothing_is_heard() {
        assert_eq!(
            or_what_is_heard::<fake::System<WindowsLike>>(Some(7)),
            Some(7)
        );
        assert_eq!(or_what_is_heard::<fake::System<MacLike>>(Some(7)), Some(7));
        assert_eq!(
            or_what_is_heard::<fake::System<OtherLike>>(Some(7)),
            Some(7)
        );
    }

    #[test]
    fn no_handle_stays_nothing_where_the_picker_does_not_hear_its_focus() {
        assert_eq!(or_what_is_heard::<fake::System<WindowsLike>>(None), None);
        assert_eq!(or_what_is_heard::<fake::System<MacLike>>(None), None);
        assert_eq!(or_what_is_heard::<fake::System<OtherLike>>(None), None);
    }

    #[test]
    fn no_handle_becomes_the_stand_in_only_where_the_picker_hears_its_focus() {
        let heard = <Current as Focus>::HEARS_ITS_OWN_FOCUS;
        assert_eq!(
            or_what_is_heard::<Current>(None),
            heard.then_some(NO_WINDOW)
        );
        assert_eq!(or_what_is_heard::<Current>(Some(7)), Some(7));
    }

    #[test]
    fn a_window_no_backend_names_is_asked_about_only_where_its_focus_is_heard() {
        i_slint_backend_testing::init_no_event_loop();
        let picker = crate::Picker::new().expect("a window");
        assert_eq!(
            asked_about(picker.window()),
            <Current as Focus>::HEARS_ITS_OWN_FOCUS.then_some(NO_WINDOW)
        );
    }

    #[test]
    fn a_notice_over_the_picker_is_ours_only_where_the_picker_hears_its_focus_alone() {
        let elsewhere = fake::System::<WindowsLike>::new().with_front(9, false);
        assert!(!or_the_notice(&elsewhere, true));
        assert!(!or_the_notice(
            &fake::System::<MacLike>::new().with_front(9, false),
            true
        ));
        let picker = fake::System::<OtherLike>::new().with_front(9, true);
        assert!(or_the_notice(&picker, false));
        assert_eq!(
            or_the_notice(&Current, true),
            Current.front_is_ours() || <Current as Focus>::HEARS_ITS_OWN_FOCUS
        );
    }

    #[test]
    fn a_hidden_notice_leaves_the_front_to_the_system() {
        i_slint_backend_testing::init_no_event_loop();
        let notice = crate::Notice::new().expect("a window");
        assert_eq!(front_is_ours(notice.window()), Current.front_is_ours());
    }
}
