//! X11 or Wayland, decided once per process and kept for the rest of its life.

use std::ffi::OsStr;
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// The display server this process talks to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Wayland,
    X11,
    /// Neither answers: no window is opened.
    None,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Session {
    pub backend: Backend,
    /// A Wayland compositor answers, whatever the backend: X11 forced over it runs on XWayland.
    pub wayland_underneath: bool,
    /// `TABEAR_SESSION` chose the backend, for the About window.
    pub forced: bool,
}

impl Session {
    /// The pointer, `XGrabKey` and other people's windows: only on a real X11 session, never
    /// past a Wayland compositor.
    pub fn x11_only_features(&self) -> bool {
        self.backend == Backend::X11 && !self.wayland_underneath
    }

    pub fn name(&self) -> &'static str {
        match self.backend {
            Backend::Wayland => "wayland",
            Backend::X11 => "x11",
            Backend::None => "none",
        }
    }
}

/// What the environment says, read once so the decision can be tested without touching it.
#[derive(Debug, Default)]
pub struct Seen<'a> {
    pub asked: Option<&'a OsStr>,
    pub wayland_display: Option<&'a OsStr>,
    pub runtime_dir: Option<&'a Path>,
    pub display: Option<&'a OsStr>,
}

/// The session of this process, decided on the first call.
pub fn current() -> Session {
    static DECIDED: OnceLock<Session> = OnceLock::new();
    *DECIDED.get_or_init(|| {
        let asked = std::env::var_os("TABEAR_SESSION");
        let wayland_display = std::env::var_os("WAYLAND_DISPLAY");
        let runtime_dir = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from);
        let display = std::env::var_os("DISPLAY");
        decide(&Seen {
            asked: asked.as_deref(),
            wayland_display: wayland_display.as_deref(),
            runtime_dir: runtime_dir.as_deref(),
            display: display.as_deref(),
        })
    })
}

/// A backend asked by hand wins when its display is there; otherwise Wayland, then X11.
pub fn decide(seen: &Seen<'_>) -> Session {
    let wayland = wayland_answers(seen.wayland_display, seen.runtime_dir);
    let x11 = seen.display.is_some_and(|display| !display.is_empty());
    let asked = match seen.asked.and_then(OsStr::to_str) {
        Some("wayland") if wayland => Some(Backend::Wayland),
        Some("x11") if x11 => Some(Backend::X11),
        _ => None,
    };
    let backend = asked.unwrap_or(if wayland {
        Backend::Wayland
    } else if x11 {
        Backend::X11
    } else {
        Backend::None
    });
    Session {
        backend,
        wayland_underneath: wayland,
        forced: asked.is_some(),
    }
}

/// The socket is a full path, or a name under `XDG_RUNTIME_DIR`; it counts only if it connects.
fn wayland_answers(name: Option<&OsStr>, runtime_dir: Option<&Path>) -> bool {
    let Some(name) = name.filter(|name| !name.is_empty()) else {
        return false;
    };
    let name = Path::new(name);
    let socket = if name.is_absolute() {
        name.to_path_buf()
    } else if let Some(dir) = runtime_dir {
        dir.join(name)
    } else {
        return false;
    };
    UnixStream::connect(socket).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;

    /// A compositor of our own: a socket that accepts, in a folder nobody else uses.
    struct Compositor {
        dir: PathBuf,
        _listener: UnixListener,
    }

    impl Compositor {
        fn new(tag: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("lub-session-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("a runtime folder");
            let listener = UnixListener::bind(dir.join("wayland-9")).expect("a socket");
            Self {
                dir,
                _listener: listener,
            }
        }
    }

    impl Drop for Compositor {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn os(text: &str) -> Option<&OsStr> {
        Some(OsStr::new(text))
    }

    #[test]
    fn a_compositor_that_answers_wins_over_x11() {
        let compositor = Compositor::new("wins");
        let session = decide(&Seen {
            wayland_display: os("wayland-9"),
            runtime_dir: Some(&compositor.dir),
            display: os(":0"),
            ..Seen::default()
        });
        assert_eq!(session.backend, Backend::Wayland);
        assert!(session.wayland_underneath);
        assert!(!session.forced);
        assert!(!session.x11_only_features());
        assert_eq!(session.name(), "wayland");
    }

    #[test]
    fn a_full_path_to_the_socket_needs_no_runtime_folder() {
        let compositor = Compositor::new("full");
        let full = compositor.dir.join("wayland-9");
        let session = decide(&Seen {
            wayland_display: Some(full.as_os_str()),
            ..Seen::default()
        });
        assert_eq!(session.backend, Backend::Wayland);
    }

    #[test]
    fn a_socket_that_does_not_answer_leaves_x11() {
        let compositor = Compositor::new("silent");
        let session = decide(&Seen {
            wayland_display: os("wayland-0"),
            runtime_dir: Some(&compositor.dir),
            display: os(":0"),
            ..Seen::default()
        });
        assert_eq!(session.backend, Backend::X11);
        assert!(!session.wayland_underneath);
        assert!(session.x11_only_features());
        assert_eq!(session.name(), "x11");
    }

    #[test]
    fn a_name_with_no_runtime_folder_or_an_empty_one_is_no_compositor() {
        for name in ["wayland-9", ""] {
            let session = decide(&Seen {
                wayland_display: os(name),
                display: os(":0"),
                ..Seen::default()
            });
            assert_eq!(session.backend, Backend::X11);
        }
    }

    #[test]
    fn x11_asked_over_wayland_keeps_the_x11_only_features_off() {
        let compositor = Compositor::new("forced");
        let session = decide(&Seen {
            asked: os("x11"),
            wayland_display: os("wayland-9"),
            runtime_dir: Some(&compositor.dir),
            display: os(":1"),
        });
        assert_eq!(session.backend, Backend::X11);
        assert!(session.forced);
        assert!(session.wayland_underneath);
        assert!(!session.x11_only_features());
    }

    #[test]
    fn wayland_asked_on_x11_alone_or_an_unknown_ask_is_ignored() {
        for asked in ["wayland", "mir", ""] {
            let session = decide(&Seen {
                asked: os(asked),
                display: os(":0"),
                ..Seen::default()
            });
            assert_eq!(session.backend, Backend::X11);
            assert!(!session.forced);
        }
    }

    #[test]
    fn wayland_asked_where_it_answers_is_forced() {
        let compositor = Compositor::new("asked");
        let session = decide(&Seen {
            asked: os("wayland"),
            wayland_display: os("wayland-9"),
            runtime_dir: Some(&compositor.dir),
            display: os(":0"),
        });
        assert_eq!(session.backend, Backend::Wayland);
        assert!(session.forced);
    }

    #[test]
    fn with_no_display_at_all_no_window_is_opened() {
        for display in [None, os("")] {
            let session = decide(&Seen {
                display,
                ..Seen::default()
            });
            assert_eq!(session.backend, Backend::None);
            assert!(!session.x11_only_features());
            assert_eq!(session.name(), "none");
        }
    }

    #[test]
    fn the_session_is_decided_once() {
        assert_eq!(current(), current());
    }
}
