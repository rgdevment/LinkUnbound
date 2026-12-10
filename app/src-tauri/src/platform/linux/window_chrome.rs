use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::platform::{Current, WindowChrome};
use gtk::glib::{self, ControlFlow};
use gtk::prelude::*;
use linkunbound_linux::session::{self, Backend};
use tauri::{Runtime, WebviewWindow};

/// tao is built without D-Bus here, so under «System» GTK's dark preference follows the portal.
static FOLLOWING_THE_PORTAL: AtomicBool = AtomicBool::new(false);
static PORTAL_ASKED: AtomicBool = AtomicBool::new(false);
const LOOK_AGAIN: Duration = Duration::from_secs(1);

impl WindowChrome for Current {
    fn dress<R: Runtime>(&self, window: &WebviewWindow<R>, dark: Option<bool>) {
        FOLLOWING_THE_PORTAL.store(dark.is_none(), Ordering::Release);
        let target = window.clone();
        let _ = window.run_on_main_thread(move || {
            if let Ok(window) = target.gtk_window() {
                let_the_buttons_take_their_clicks(&window);
            }
            follow_the_portal();
        });
    }

    fn drop_the_title_icon<R: Runtime>(&self, _window: &WebviewWindow<R>) {}

    fn bring_forward<R: Runtime>(&self, window: &WebviewWindow<R>, leave: Option<&str>) {
        let target = window.clone();
        let leave = leave.map(str::to_owned);
        let _ = window.run_on_main_thread(move || {
            if let Ok(window) = target.gtk_window() {
                come_forward(&window, leave.as_deref());
            }
        });
    }

    fn places_the_picker(&self) -> bool {
        session::current().backend != Backend::Wayland
    }

    /// Mutter puts a window that did not get the focus below the one that has it, and only a
    /// transient one stays over its parent; GTK lets go of it when the parent goes.
    fn keep_over<R: Runtime>(&self, window: &WebviewWindow<R>, under: &WebviewWindow<R>) {
        let (child, parent) = (window.clone(), under.clone());
        let _ = window.run_on_main_thread(move || {
            if let (Ok(child), Ok(parent)) = (child.gtk_window(), parent.gtk_window()) {
                child.set_transient_for(Some(&parent));
            }
        });
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Ask<'a> {
    /// X11: `set_focus` stamps its ask with the last input settings itself saw, which the window
    /// manager's focus-stealing guard puts behind whatever the person touched since, and the
    /// window is only marked as wanting attention. The server's time now is after all of that.
    AtTheServerTime,
    /// Wayland: no client may raise itself; the compositor decides with the input's own token.
    WithTheLeave(&'a str),
    /// Wayland with no token: GTK's own ask names an input long past, and is refused.
    Nothing,
}

fn ask(on_x11: bool, leave: Option<&str>) -> Ask<'_> {
    match leave.filter(|leave| !leave.trim().is_empty()) {
        _ if on_x11 => Ask::AtTheServerTime,
        Some(leave) => Ask::WithTheLeave(leave),
        None => Ask::Nothing,
    }
}

/// Decided by the backend GDK drew the window with, which is the one asked.
fn is_x11(display_type: &str) -> bool {
    display_type == "GdkX11Display"
}

fn come_forward(window: &gtk::ApplicationWindow, leave: Option<&str>) {
    let on_x11 = is_x11(WidgetExt::display(window).type_().name());
    match ask(on_x11, leave) {
        Ask::AtTheServerTime => {
            if let Some(time) = linkunbound_linux::focus::x11_server_time() {
                window.present_with_time(time);
            }
        }
        // On a mapped window GTK hands it to `xdg_activation_v1.activate` at once; on one not
        // mapped yet, when it maps.
        Ask::WithTheLeave(leave) => window.set_startup_id(leave),
        Ask::Nothing => {}
    }
}

/// tao 0.35 keeps an event box above the Wayland header bar that swallows its clicks (tao#1218).
fn let_the_buttons_take_their_clicks(window: &gtk::ApplicationWindow) {
    if let Some(cover) = window
        .titlebar()
        .and_then(|bar| bar.downcast::<gtk::EventBox>().ok())
    {
        cover.set_above_child(false);
    }
}

fn follow_the_portal() {
    static WATCHING: Once = Once::new();
    WATCHING.call_once(|| {
        std::thread::spawn(|| {
            let _ = linkunbound_linux::appearance::prefers_dark();
            PORTAL_ASKED.store(true, Ordering::Release);
            glib::MainContext::default().invoke(look_at_the_portal);
        });
        glib::timeout_add_local(LOOK_AGAIN, || {
            look_at_the_portal();
            ControlFlow::Continue
        });
    });
    // Idle, so a theme set back to «System» has gone through tao first: it resets the preference.
    glib::idle_add_local_once(look_at_the_portal);
}

fn look_at_the_portal() {
    let following = FOLLOWING_THE_PORTAL.load(Ordering::Acquire);
    let Some(settings) = gtk::Settings::default().filter(|_| following) else {
        return;
    };
    let heard = PORTAL_ASKED
        .load(Ordering::Acquire)
        .then(linkunbound_linux::appearance::prefers_dark)
        .flatten();
    if let Some(dark) = owed(
        following,
        heard,
        settings.is_gtk_application_prefer_dark_theme(),
    ) {
        settings.set_gtk_application_prefer_dark_theme(dark);
    }
}

fn owed(following: bool, heard: Option<bool>, now: bool) -> Option<bool> {
    following
        .then_some(heard)
        .flatten()
        .filter(|dark| *dark != now)
}

#[cfg(test)]
mod tests {
    use super::{Ask, ask, is_x11, owed};
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, WindowChrome};

    fn answers<C: WindowChrome>() {}

    #[test]
    fn linux_dresses_the_window_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<OtherLike>>();
    }

    #[test]
    fn on_x11_the_window_asks_at_the_server_s_time_with_or_without_a_leave() {
        assert_eq!(ask(true, None), Ask::AtTheServerTime);
        assert_eq!(ask(true, Some("kwin-4")), Ask::AtTheServerTime);
    }

    #[test]
    fn on_wayland_only_a_leave_can_bring_the_window_up() {
        assert_eq!(ask(false, Some("kwin-4")), Ask::WithTheLeave("kwin-4"));
        assert_eq!(ask(false, None), Ask::Nothing);
        assert_eq!(ask(false, Some(" ")), Ask::Nothing);
    }

    #[test]
    fn only_gdk_s_x11_display_counts_as_x11() {
        assert!(is_x11("GdkX11Display"));
        assert!(!is_x11("GdkWaylandDisplay"));
        assert!(!is_x11(""));
    }

    #[test]
    fn under_system_gtk_is_told_the_portals_answer_only_when_it_differs() {
        assert_eq!(owed(true, Some(true), false), Some(true));
        assert_eq!(owed(true, Some(false), true), Some(false));
        assert_eq!(owed(true, Some(true), true), None);
        assert_eq!(owed(true, Some(false), false), None);
    }

    #[test]
    fn a_chosen_theme_or_a_silent_portal_leaves_gtk_alone() {
        assert_eq!(owed(false, Some(true), false), None);
        assert_eq!(owed(false, Some(false), true), None);
        assert_eq!(owed(true, None, false), None);
        assert_eq!(owed(true, None, true), None);
    }
}
