use linkunbound_linux::portal::APP_ID;
use linkunbound_linux::session::{self, Backend};

use crate::platform::{AppLifecycle, Current};
use tauri::{AppHandle, Runtime};

/// GTK draws on the display server the session chose, and names itself like tabear's `.desktop`
/// so the desktop shows its icon; WebKit is told how to draw. All of it runs before tao starts GTK.
impl AppLifecycle for Current {
    fn before_the_window(&self) {
        if let Some(backends) = allowed_backends(session::current().backend) {
            gdk::set_allowed_backends(backends);
        }
        gtk::glib::set_prgname(Some(APP_ID));
        super::webkit::prepare();
    }

    fn started<R: Runtime>(&self, app: &AppHandle<R>, errand: bool) {
        if !errand {
            let _ = app.plugin(super::webkit::watching());
            std::thread::spawn(super::updates::renew_the_resident);
        }
    }
}

/// Wayland keeps X11 behind it for GTK; X11 asked, even over Wayland, stays X11. With no
/// display GTK is left to fail on its own words.
fn allowed_backends(backend: Backend) -> Option<&'static str> {
    match backend {
        Backend::Wayland => Some("wayland,x11"),
        Backend::X11 => Some("x11"),
        Backend::None => None,
    }
}

#[cfg(test)]
mod tests {
    use super::{Backend, allowed_backends};
    use crate::platform::fake::{self, OtherLike};
    use crate::platform::{AppLifecycle, Current};

    fn answers<C: AppLifecycle>() {}

    #[test]
    fn linux_prepares_webkit_on_the_same_surface_as_its_double() {
        answers::<Current>();
        answers::<fake::System<OtherLike>>();
    }

    /// Wayland keeps X11 as a fallback, X11 stays alone, and no display leaves GTK unrestricted.
    #[test]
    fn gtk_is_allowed_wayland_then_x11_on_wayland_only_x11_on_x11_and_left_alone_with_no_display() {
        assert_eq!(allowed_backends(Backend::Wayland), Some("wayland,x11"));
        assert_eq!(allowed_backends(Backend::X11), Some("x11"));
        assert_eq!(allowed_backends(Backend::None), None);
    }
}
