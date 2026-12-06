use std::path::Path;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use gtk::glib;
use gtk::glib::prelude::ObjectExt;
use tauri::plugin::TauriPlugin;
use tauri::{Manager, Runtime, Webview};

/// `1` draws the safe way, `0` leaves WebKit as it comes, unset lets tabear decide.
pub const ASKED: &str = "LINKUNBOUND_SAFE_GRAPHICS";
const DMABUF: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
const COMPOSITING: &str = "WEBKIT_DISABLE_COMPOSITING_MODE";
/// Only NVIDIA's own driver writes it, the one WebKit's DMA-BUF renderer fails on.
const NVIDIA: &str = "/proc/driver/nvidia/version";
const REMEMBERED: &str = "safe-graphics";
const VERSION: &str = env!("CARGO_PKG_VERSION");

const TOO_MANY: usize = 3;
const WITHIN: Duration = Duration::from_secs(120);
/// One web process can die under several windows at once: that is one crash.
const SAME_MOMENT: Duration = Duration::from_secs(1);

static CRASHES: Mutex<Crashes> = Mutex::new(Crashes::new());

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    Decide,
    Safe,
    AsItComes,
}

fn asked(said: Option<&str>) -> Asked {
    match said.map(|s| s.trim().to_ascii_lowercase()).as_deref() {
        Some("1" | "true" | "yes" | "on") => Asked::Safe,
        Some("0" | "false" | "no" | "off") => Asked::AsItComes,
        _ => Asked::Decide,
    }
}

fn asked_now() -> Asked {
    asked(std::env::var(ASKED).ok().as_deref())
}

fn wanted(
    asked: Asked,
    nvidia: bool,
    remembered: bool,
    already: impl Fn(&str) -> bool,
) -> Vec<&'static str> {
    let names: &[&'static str] = match asked {
        Asked::AsItComes => &[],
        Asked::Safe => &[DMABUF, COMPOSITING],
        Asked::Decide if remembered => &[DMABUF, COMPOSITING],
        Asked::Decide if nvidia => &[DMABUF],
        Asked::Decide => &[],
    };
    names
        .iter()
        .copied()
        .filter(|name| !already(name))
        .collect()
}

/// Kept per version, so an update tries the usual way again.
fn remembered_in(dir: &Path, version: &str) -> bool {
    std::fs::read_to_string(dir.join(REMEMBERED)).is_ok_and(|kept| kept.trim() == version)
}

fn remember_in(dir: &Path, version: &str) -> bool {
    std::fs::create_dir_all(dir).is_ok() && std::fs::write(dir.join(REMEMBERED), version).is_ok()
}

pub fn prepare() {
    let names = wanted(
        asked_now(),
        Path::new(NVIDIA).exists(),
        remembered_in(&linkunbound_core::data_dir(), VERSION),
        |name| std::env::var_os(name).is_some(),
    );
    for name in names {
        put(name);
    }
}

#[allow(unsafe_code)]
fn put(name: &str) {
    // SAFETY: `run` calls this first, while the process has a single thread.
    unsafe { std::env::set_var(name, "1") };
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Next {
    Again,
    Reload,
    Safer,
    GiveUp,
}

#[derive(Debug, Default)]
struct Crashes {
    seen: Vec<Instant>,
}

impl Crashes {
    const fn new() -> Self {
        Self { seen: Vec::new() }
    }

    fn crashed(&mut self, now: Instant, out_of_ways: bool) -> Next {
        if self
            .seen
            .last()
            .is_some_and(|then| now.saturating_duration_since(*then) < SAME_MOMENT)
        {
            return Next::Again;
        }
        self.seen
            .retain(|then| now.saturating_duration_since(*then) < WITHIN);
        self.seen.push(now);
        match (self.seen.len() < TOO_MANY, out_of_ways) {
            (true, _) => Next::Reload,
            (false, false) => Next::Safer,
            (false, true) => Next::GiveUp,
        }
    }
}

fn out_of_ways(asked: Asked, compositing_off: bool) -> bool {
    asked == Asked::AsItComes || compositing_off
}

fn turned_on(value: Option<&std::ffi::OsStr>) -> bool {
    value.is_some_and(|value| value != "0")
}

/// Each webview, once, as it is built: dressing runs again on every theme change.
pub fn watching<R: Runtime>() -> TauriPlugin<R> {
    tauri::plugin::Builder::new("webkit-watch")
        .on_webview_ready(|webview| watch(&webview))
        .build()
}

fn watch<R: Runtime>(window: &Webview<R>) {
    let held = window.clone();
    let _ = window.with_webview(move |webview| {
        webview
            .inner()
            .connect_local("web-process-terminated", false, move |_| {
                let out = out_of_ways(
                    asked_now(),
                    turned_on(std::env::var_os(COMPOSITING).as_deref()),
                );
                let next = CRASHES.lock().map_or(Next::Reload, |mut crashes| {
                    crashes.crashed(Instant::now(), out)
                });
                let window = held.clone();
                glib::idle_add_local_once(move || after(&window, next));
                None
            });
    });
}

fn after<R: Runtime>(window: &Webview<R>, next: Next) {
    let dir = linkunbound_core::data_dir();
    let say = |what| linkunbound_core::note(&dir, "webkit", what);
    let updating = window.state::<crate::Updating>().0.is_held();
    match next {
        Next::Again => {
            let _ = window.reload();
        }
        Next::Safer | Next::GiveUp if updating => {
            say("web process kept ending during an update; page reloaded");
            let _ = window.reload();
        }
        Next::Reload => {
            say("web process ended; page reloaded");
            let _ = window.reload();
        }
        Next::Safer if remember_in(&dir, VERSION) => {
            say("web process kept ending; restarting in safe graphics mode");
            window.app_handle().request_restart();
        }
        Next::Safer => {
            say("web process kept ending; safe graphics mode could not be kept; closing");
            window.app_handle().exit(1);
        }
        Next::GiveUp => {
            say("web process kept ending in safe graphics mode too; closing");
            window.app_handle().exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Asked, COMPOSITING, Crashes, DMABUF, Next, SAME_MOMENT, TOO_MANY, WITHIN, asked,
        out_of_ways, remember_in, remembered_in, turned_on, wanted,
    };
    use std::time::{Duration, Instant};

    #[test]
    fn the_person_turns_it_on_off_or_leaves_it_to_tabear() {
        assert_eq!(asked(Some("1")), Asked::Safe);
        assert_eq!(asked(Some(" On ")), Asked::Safe);
        assert_eq!(asked(Some("0")), Asked::AsItComes);
        assert_eq!(asked(Some("false")), Asked::AsItComes);
        assert_eq!(asked(Some("")), Asked::Decide);
        assert_eq!(asked(None), Asked::Decide);
    }

    #[test]
    fn nvidia_gets_only_the_dmabuf_renderer_turned_off() {
        assert_eq!(wanted(Asked::Decide, true, false, |_| false), [DMABUF]);
        assert!(wanted(Asked::Decide, false, false, |_| false).is_empty());
    }

    #[test]
    fn safe_mode_also_turns_compositing_off() {
        let both = [DMABUF, COMPOSITING];
        assert_eq!(wanted(Asked::Safe, false, false, |_| false), both);
        assert_eq!(wanted(Asked::Decide, false, true, |_| false), both);
    }

    #[test]
    fn as_it_comes_wins_over_the_driver_and_a_remembered_crash() {
        assert!(wanted(Asked::AsItComes, true, true, |_| false).is_empty());
    }

    #[test]
    fn a_variable_already_set_is_left_alone() {
        assert_eq!(
            wanted(Asked::Safe, true, false, |name| name == DMABUF),
            [COMPOSITING]
        );
    }

    #[test]
    fn a_crash_is_remembered_only_for_the_version_it_happened_in() {
        let dir = std::env::temp_dir().join(format!("lu-webkit-{}", std::process::id()));
        assert!(!remembered_in(&dir, "2.15.0"));
        assert!(remember_in(&dir, "2.15.0"));
        assert!(remembered_in(&dir, "2.15.0"));
        assert!(!remembered_in(&dir, "2.16.0"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_crash_now_and_then_only_reloads() {
        let mut crashes = Crashes::default();
        let start = Instant::now();
        for at in 0..10 {
            assert_eq!(crashes.crashed(start + WITHIN * at, false), Next::Reload);
        }
    }

    #[test]
    fn crashes_close_together_move_to_safe_mode_then_give_up() {
        let start = Instant::now();
        let close = |out_of_ways| {
            let mut crashes = Crashes::default();
            let mut last = Next::Reload;
            for at in 0..TOO_MANY {
                last = crashes.crashed(start + Duration::from_secs(at as u64), out_of_ways);
            }
            last
        };
        assert_eq!(close(false), Next::Safer);
        assert_eq!(close(true), Next::GiveUp);
    }

    fn scratch(name: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("lu-webkit-{name}-{}", std::process::id()))
    }

    #[test]
    fn a_marker_with_spaces_or_a_newline_still_counts() {
        let dir = scratch("trim");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("safe-graphics"),
            "  2.15.0 
",
        )
        .unwrap();
        assert!(remembered_in(&dir, "2.15.0"));
        assert!(!remembered_in(&dir, "2.15"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_empty_marker_remembers_nothing() {
        let dir = scratch("empty");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("safe-graphics"), "").unwrap();
        assert!(!remembered_in(&dir, "2.15.0"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_missing_folder_is_created_and_one_that_cannot_be_is_refused() {
        let dir = scratch("nested").join("a").join("b");
        assert!(remember_in(&dir, "2.15.0"));
        assert!(remembered_in(&dir, "2.15.0"));
        let _ = std::fs::remove_dir_all(scratch("nested"));

        let file = scratch("file");
        std::fs::write(&file, "x").unwrap();
        assert!(!remember_in(&file.join("inside"), "2.15.0"));
        assert!(!remembered_in(&file.join("inside"), "2.15.0"));
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn remembering_again_replaces_the_old_version() {
        let dir = scratch("again");
        assert!(remember_in(&dir, "2.15.0"));
        assert!(remember_in(&dir, "2.16.0"));
        assert!(!remembered_in(&dir, "2.15.0"));
        assert!(remembered_in(&dir, "2.16.0"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_is_wanted_when_every_variable_is_already_set() {
        assert!(wanted(Asked::Safe, true, true, |_| true).is_empty());
        assert!(wanted(Asked::Decide, true, false, |_| true).is_empty());
        assert_eq!(
            wanted(Asked::Decide, false, true, |name| name == COMPOSITING),
            [DMABUF]
        );
    }

    #[test]
    fn a_remembered_crash_beats_the_driver_check() {
        let both = [DMABUF, COMPOSITING];
        assert_eq!(wanted(Asked::Decide, true, true, |_| false), both);
    }

    #[test]
    fn a_crash_exactly_one_window_old_no_longer_counts() {
        let start = Instant::now();
        let mut crashes = Crashes::default();
        assert_eq!(crashes.crashed(start, false), Next::Reload);
        assert_eq!(
            crashes.crashed(start + Duration::from_secs(60), false),
            Next::Reload
        );
        assert_eq!(crashes.crashed(start + WITHIN, false), Next::Reload);
    }

    #[test]
    fn a_crash_just_inside_the_window_still_counts() {
        let start = Instant::now();
        let mut crashes = Crashes::default();
        assert_eq!(crashes.crashed(start, false), Next::Reload);
        assert_eq!(
            crashes.crashed(start + Duration::from_secs(60), false),
            Next::Reload
        );
        let edge = start + WITHIN - Duration::from_millis(1);
        assert_eq!(crashes.crashed(edge, false), Next::Safer);
    }

    #[test]
    fn once_out_of_ways_each_new_crash_gives_up() {
        let start = Instant::now();
        let mut crashes = Crashes::new();
        for at in 0..TOO_MANY - 1 {
            crashes.crashed(start + Duration::from_secs(at as u64), true);
        }
        let now = start + Duration::from_secs(TOO_MANY as u64);
        assert_eq!(crashes.crashed(now, true), Next::GiveUp);
        let after = now + SAME_MOMENT;
        assert_eq!(crashes.crashed(after, true), Next::GiveUp);
    }

    #[test]
    fn a_new_tracker_is_empty_and_equals_the_default() {
        assert!(Crashes::new().seen.is_empty());
        assert!(Crashes::default().seen.is_empty());
        assert_eq!(Crashes::new().crashed(Instant::now(), false), Next::Reload);
    }

    #[test]
    fn the_same_web_process_dying_under_several_windows_counts_once() {
        let start = Instant::now();
        let mut crashes = Crashes::new();
        assert_eq!(crashes.crashed(start, false), Next::Reload);
        for ms in [0, 1, 500, 999] {
            let now = start + Duration::from_millis(ms);
            assert_eq!(crashes.crashed(now, false), Next::Again);
        }
        assert_eq!(crashes.seen.len(), 1);
    }

    #[test]
    fn a_crash_exactly_one_same_moment_later_is_a_new_one() {
        let start = Instant::now();
        let mut crashes = Crashes::new();
        crashes.crashed(start, false);
        assert_eq!(crashes.crashed(start + SAME_MOMENT, false), Next::Reload);
        assert_eq!(crashes.seen.len(), 2);
    }

    #[test]
    fn again_is_measured_from_the_last_counted_crash_not_the_last_seen() {
        let start = Instant::now();
        let mut crashes = Crashes::new();
        crashes.crashed(start, false);
        let half = SAME_MOMENT / 2;
        assert_eq!(crashes.crashed(start + half, false), Next::Again);
        assert_eq!(crashes.crashed(start + SAME_MOMENT, false), Next::Reload);
    }

    #[test]
    fn three_windows_dying_together_do_not_trigger_safe_mode() {
        let start = Instant::now();
        let mut crashes = Crashes::new();
        let results: Vec<Next> = (0..TOO_MANY * 2)
            .map(|_| crashes.crashed(start, false))
            .collect();
        assert_eq!(results[0], Next::Reload);
        assert!(results[1..].iter().all(|next| *next == Next::Again));
    }

    #[test]
    fn composition_turned_off_with_zero_is_not_safe_mode() {
        use std::ffi::OsStr;
        assert!(!turned_on(None));
        assert!(!turned_on(Some(OsStr::new("0"))));
        assert!(turned_on(Some(OsStr::new("1"))));
        assert!(turned_on(Some(OsStr::new(""))));
        assert!(turned_on(Some(OsStr::new("true"))));
    }

    #[test]
    fn old_crashes_are_forgotten_so_a_calm_spell_starts_over() {
        let start = Instant::now();
        let mut crashes = Crashes::default();
        for at in 0..TOO_MANY {
            crashes.crashed(start + Duration::from_secs(at as u64), false);
        }
        let later = start + WITHIN * 2;
        assert_eq!(crashes.crashed(later, false), Next::Reload);
    }

    #[test]
    fn a_clock_that_goes_back_does_not_forget_crashes() {
        let start = Instant::now() + WITHIN;
        let mut crashes = Crashes::new();
        crashes.crashed(start, false);
        crashes.crashed(start + Duration::from_secs(5), false);
        assert_eq!(crashes.crashed(start, false), Next::Again);
        assert_eq!(
            crashes.crashed(start + Duration::from_secs(6), false),
            Next::Safer
        );
    }

    #[test]
    fn the_word_for_asking_ignores_case_and_odd_words() {
        assert_eq!(asked(Some("TRUE")), Asked::Safe);
        assert_eq!(asked(Some("Off")), Asked::AsItComes);
        assert_eq!(asked(Some("maybe")), Asked::Decide);
        assert_eq!(asked(Some("2")), Asked::Decide);
    }

    #[test]
    fn nothing_is_left_once_safe_mode_is_on_or_was_turned_down() {
        assert!(out_of_ways(Asked::Decide, true));
        assert!(out_of_ways(Asked::AsItComes, false));
        assert!(!out_of_ways(Asked::Decide, false));
        assert!(!out_of_ways(Asked::Safe, false));
    }
}
