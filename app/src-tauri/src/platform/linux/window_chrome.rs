use std::sync::Once;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crate::platform::{Current, WindowChrome};
use gtk::glib::{self, ControlFlow};
use gtk::prelude::*;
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
    use super::owed;
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{Current, WindowChrome};

    fn answers<C: WindowChrome>() {}

    #[test]
    fn linux_dresses_the_window_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<OtherLike>>();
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
