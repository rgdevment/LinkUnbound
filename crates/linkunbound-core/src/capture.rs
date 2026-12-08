/// Only for its `log` feature, which hands what `tracing` says to the observer.
use tracing as _;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use crate::journal::{Level, kept_dir, written};

pub const PANICKED: &str = "panic in thread";

/// A message formatted while running can carry a slice of a link: only a literal one is kept.
pub const WITHHELD: &str = "its message was put together while running, so it is left out";

const FRAMES: usize = 48;

const IMAGE_AT_MOST: usize = 0x1000_0000;

/// `base` is where the program's image starts, for a platform whose stack walk does not say.
pub fn catch_panics(base: fn() -> Option<usize>) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if cfg!(debug_assertions) && std::io::IsTerminal::is_terminal(&std::io::stderr()) {
            before(info);
        }
        let at = info
            .location()
            .map(|at| (at.file(), at.line(), at.column()));
        let thread = std::thread::current();
        let frames = frames_of(&backtrace::Backtrace::new_unresolved(), base());
        let line = panic_line(thread.name(), at, &said_in(info.payload()), &frames);
        if let Some(dir) = kept_dir() {
            written(&dir, Level::Error, "panic", &line);
        }
    }));
}

#[must_use]
pub fn panic_line(
    thread: Option<&str>,
    at: Option<(&str, u32, u32)>,
    said: &str,
    frames: &str,
) -> String {
    let whose = thread.unwrap_or("without a name");
    let place = at.map_or_else(
        || "an unknown place".to_owned(),
        |(file, line, column)| format!("{file}:{line}:{column}"),
    );
    format!("{PANICKED} '{whose}' at {place}: {said} · frames {frames}")
}

#[must_use]
pub fn said_in(payload: &(dyn std::any::Any + Send)) -> String {
    if let Some(said) = payload.downcast_ref::<&'static str>() {
        return (*said).to_owned();
    }
    if payload.is::<String>() {
        return WITHHELD.to_owned();
    }
    "with nothing said".to_owned()
}

fn frames_of(trace: &backtrace::Backtrace, base: Option<usize>) -> String {
    let places: Vec<(usize, Option<usize>)> = trace
        .frames()
        .iter()
        .map(|frame| {
            (
                frame.ip() as usize,
                frame.module_base_address().map(|base| base as usize),
            )
        })
        .collect();
    offsets(&places, base)
}

/// The first frame is the stack walk itself, so its image is the one called ours.
#[must_use]
pub fn offsets(places: &[(usize, Option<usize>)], base: Option<usize>) -> String {
    let ours = places.first().and_then(|(_, base)| *base).or(base);
    let said: Vec<String> = places
        .iter()
        .take(FRAMES)
        .map(|(ip, its)| match ours {
            Some(ours) if its.is_none_or(|its| its == ours) && within(*ip, ours) => {
                format!("+{:x}", ip - ours)
            }
            _ => "?".to_owned(),
        })
        .collect();
    if said.is_empty() {
        return "none".to_owned();
    }
    said.join(" ")
}

fn within(ip: usize, base: usize) -> bool {
    ip >= base && ip - base < IMAGE_AT_MOST
}

pub const LIBRARY_WARNED: &str = "a library warned";
pub const LIBRARY_FAILED: &str = "a library failed";
pub const LIBRARIES_SAID_TOO_MUCH: &str =
    "the libraries said too much, so the rest of this run is not written down";

const HEARD_AT_MOST: usize = 200;
const SAID_AT_MOST: usize = 300;

/// Not every library: a parser or a font loader would put what it read in its warning.
pub const HEARD_FROM: [&str; 14] = [
    "tauri",
    "tauri_runtime_wry",
    "tauri_utils",
    "tauri_plugin_updater",
    "tauri_plugin_single_instance",
    "tao",
    "winit",
    "softbuffer",
    "arboard",
    "reqwest",
    "rustls_platform_verifier",
    "hyper_util",
    "h2",
    "webbrowser",
];

#[must_use]
pub fn heard_from(target: &str) -> bool {
    let root = target.split("::").next().unwrap_or(target);
    HEARD_FROM.contains(&root)
}

#[must_use]
pub fn library_line(failed: bool, target: &str, said: &str) -> String {
    let what = if failed {
        LIBRARY_FAILED
    } else {
        LIBRARY_WARNED
    };
    let said: String = said
        .chars()
        .map(|one| if one.is_control() { ' ' } else { one })
        .take(SAID_AT_MOST)
        .collect();
    format!("{what}, {target}: {said}")
}

struct Listener {
    heard: AtomicUsize,
}

impl log::Log for Listener {
    fn enabled(&self, meta: &log::Metadata) -> bool {
        meta.level() <= log::Level::Warn && heard_from(meta.target())
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let Some(dir) = kept_dir() else { return };
        let heard = self.heard.fetch_add(1, Ordering::Relaxed);
        let failed = record.level() == log::Level::Error;
        if heard < HEARD_AT_MOST {
            let line = library_line(failed, record.target(), &record.args().to_string());
            let level = if failed { Level::Error } else { Level::Warn };
            written(&dir, level, "library", &line);
        } else if heard == HEARD_AT_MOST {
            written(&dir, Level::Warn, "library", LIBRARIES_SAID_TOO_MUCH);
        }
    }

    fn flush(&self) {}
}

pub fn listen_to_libraries() {
    let listener = Listener {
        heard: AtomicUsize::new(0),
    };
    if log::set_boxed_logger(Box::new(listener)).is_ok() {
        log::set_max_level(log::LevelFilter::Warn);
    }
}

pub const SLOW_PICKER: &str = "showing the picker";
pub const SLOW_LAUNCH: &str = "starting a browser";

/// Above the slowest normal case measured: a cold start drew the picker in 956 ms and first ran a
/// browser in 637 ms; warm, 27 ms and 4 ms.
pub const PICKER_SLOW_AFTER: Duration = Duration::from_millis(1500);
pub const LAUNCH_SLOW_AFTER: Duration = Duration::from_millis(1000);

const SLOW_AT_MOST: usize = 20;
static SLOW_SAID: AtomicUsize = AtomicUsize::new(0);

/// Never which link or browser, and capped: on a slow machine it would date every opening.
pub fn slow(what: &'static str, took: Duration, after: Duration) {
    let Some(line) = slow_line(what, took, after) else {
        return;
    };
    if SLOW_SAID.fetch_add(1, Ordering::Relaxed) >= SLOW_AT_MOST {
        return;
    }
    if let Some(dir) = kept_dir() {
        written(&dir, Level::Warn, "slow", &line);
    }
}

#[must_use]
pub fn slow_line(what: &str, took: Duration, after: Duration) -> Option<String> {
    (took >= after).then(|| format!("{what} took {} ms", took.as_millis()))
}

#[cfg(test)]
mod tests {
    use super::{
        HEARD_FROM, WITHHELD, heard_from, library_line, offsets, panic_line, said_in, slow_line,
    };
    use crate::journal::scrubbed;
    use std::time::Duration;

    const BASE: usize = 0x7ff6_0000_0000;

    #[test]
    fn frames_of_our_own_image_are_written_as_offsets_in_hex() {
        let places = [
            (BASE + 0x1a2b, Some(BASE)),
            (BASE + 0x10, Some(BASE)),
            (BASE + 0xff, None),
        ];
        assert_eq!(offsets(&places, None), "+1a2b +10 +ff");
    }

    #[test]
    fn frames_of_other_modules_or_far_from_the_base_are_only_a_question_mark() {
        let other = 0x7ffa_0000_0000;
        let places = [
            (BASE + 0x20, Some(BASE)),
            (other + 0x20, Some(other)),
            (BASE + 0x1000_0000, Some(BASE)),
            (BASE + 0x0fff_ffff, Some(BASE)),
            (BASE - 1, Some(BASE)),
        ];
        assert_eq!(offsets(&places, None), "+20 ? ? +fffffff ?");
    }

    #[test]
    fn no_more_than_forty_eight_frames_are_written() {
        let places: Vec<(usize, Option<usize>)> =
            (0..100).map(|n| (BASE + n, Some(BASE))).collect();
        assert_eq!(offsets(&places, None).split(' ').count(), 48);
    }

    #[test]
    fn a_stack_without_frames_says_none() {
        assert_eq!(offsets(&[], Some(BASE)), "none");
    }

    #[test]
    fn the_given_base_is_used_only_when_the_first_frame_has_no_module() {
        let places = [(BASE + 0x30, None), (BASE + 0x40, None)];
        assert_eq!(offsets(&places, Some(BASE)), "+30 +40");
        assert_eq!(offsets(&places, None), "? ?");
        let places = [(BASE + 0x30, Some(BASE)), (BASE + 0x40, None)];
        assert_eq!(offsets(&places, Some(BASE + 0x10)), "+30 +40");
        let places = [(0x500 + 0x30, Some(0x500)), (BASE + 0x40, None)];
        assert_eq!(offsets(&places, Some(BASE)), "+30 ?");
    }

    #[test]
    fn a_literal_message_is_kept_and_a_formatted_one_is_withheld() {
        let literal: Box<dyn std::any::Any + Send> = Box::new("boom");
        assert_eq!(said_in(literal.as_ref()), "boom");
        let formatted: Box<dyn std::any::Any + Send> =
            Box::new(String::from("https://x.example/secret"));
        assert_eq!(said_in(formatted.as_ref()), WITHHELD);
        let other: Box<dyn std::any::Any + Send> = Box::new(7_u32);
        assert_eq!(said_in(other.as_ref()), "with nothing said");
    }

    #[test]
    fn a_panic_line_says_thread_place_message_and_frames() {
        assert_eq!(
            panic_line(Some("worker"), Some(("src/a.rs", 3, 9)), "boom", "+1 +2"),
            "panic in thread 'worker' at src/a.rs:3:9: boom · frames +1 +2"
        );
        assert_eq!(
            panic_line(None, None, "boom", "none"),
            "panic in thread 'without a name' at an unknown place: boom · frames none"
        );
    }

    #[test]
    fn a_library_line_is_cut_by_characters_and_loses_its_control_characters() {
        let long = "ñ".repeat(400);
        let line = library_line(false, "tauri", &long);
        assert_eq!(
            line,
            format!("a library warned, tauri: {}", "ñ".repeat(300))
        );
        assert_eq!(
            library_line(true, "h2", "a\r\nb\tc\u{7}d"),
            "a library failed, h2: a  b c d"
        );
        assert_eq!(library_line(false, "h2", &"a".repeat(300)).len(), 22 + 300);
    }

    #[test]
    fn only_the_listed_libraries_are_heard_by_their_root() {
        assert!(heard_from("tauri"));
        assert!(heard_from("tauri::manager"));
        assert!(heard_from("tauri_runtime_wry::window"));
        assert!(!heard_from("html5ever"));
        assert!(!heard_from("html5ever::tokenizer"));
        assert!(!heard_from("tauriX"));
        assert!(!heard_from("tauri_extra"));
        assert!(!heard_from(""));
        for root in HEARD_FROM {
            assert!(heard_from(root), "{root}");
        }
    }

    #[test]
    fn a_slow_line_is_written_only_from_the_threshold_on() {
        let after = Duration::from_millis(500);
        assert_eq!(slow_line("x", Duration::from_millis(499), after), None);
        assert_eq!(
            slow_line("starting a browser", Duration::from_millis(500), after),
            Some("starting a browser took 500 ms".to_owned())
        );
        assert_eq!(
            slow_line("starting a browser", Duration::from_millis(812), after),
            Some("starting a browser took 812 ms".to_owned())
        );
    }

    #[test]
    fn the_real_lines_of_each_new_area_stay_readable_after_scrubbing() {
        let homes = [r"C:\Users\Ana".to_owned()];
        for line in [
            panic_line(
                Some("main"),
                Some(("crates/linkunbound-shell/src/main.rs", 12, 5)),
                "boom",
                "+1a +2b ?",
            ),
            panic_line(
                Some("main"),
                Some((r"src\main.rs", 3, 9)),
                "with nothing said",
                "none",
            ),
            panic_line(Some("main"), Some(("src/a.rs", 1, 1)), WITHHELD, "+1"),
            library_line(false, "tauri::manager", "window not found: main"),
            "a library warned, tauri::manager: window not found: main".to_owned(),
            "started 2.18.0".to_owned(),
            "tabear was updated from 2.17.0 to 2.18.0".to_owned(),
            "starting a browser took 812 ms".to_owned(),
            "showing the picker took 1200 ms".to_owned(),
        ] {
            assert_eq!(scrubbed(&line, &homes), line);
            assert_eq!(scrubbed(&line, &[]), line);
        }
    }
}
