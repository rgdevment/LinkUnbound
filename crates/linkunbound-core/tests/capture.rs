use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::time::Duration;

use linkunbound_core::capture::{
    LIBRARIES_SAID_TOO_MUCH, WITHHELD, catch_panics, listen_to_libraries, slow,
};
use linkunbound_core::journal::{self, Entry, LOG, Level, Role, entries};

struct Scratch<'a>(&'a Path);

static DIR: OnceLock<PathBuf> = OnceLock::new();

fn folder() -> PathBuf {
    DIR.get().cloned().unwrap_or_default()
}

fn of_area<'a>(read: &'a [Entry], area: &str) -> Vec<&'a Entry> {
    read.iter().filter(|one| one.area == area).collect()
}

fn raw(dir: &Path) -> String {
    std::fs::read_to_string(dir.join(LOG)).expect("the log")
}

#[test]
fn what_panics_libraries_and_slow_openings_say_reaches_the_log_without_secrets() {
    let scratch = tempfile::tempdir().expect("a scratch folder");
    DIR.set(scratch.path().to_path_buf()).expect("set once");
    journal::keep(folder, Role::Settings);
    catch_panics(|| None);
    listen_to_libraries();
    let outcome = std::panic::catch_unwind(|| checked(&folder()));
    if let Err(why) = outcome {
        let kept = raw(&folder());
        let tail: Vec<&str> = kept.lines().rev().take(8).collect();
        eprintln!(
            "the log ended with:
{}",
            tail.join(
                "
"
            )
        );
        std::panic::resume_unwind(why);
    }
}

fn checked(dir: &Path) {
    let scratch = Scratch(dir);

    let literal = std::panic::catch_unwind(|| {
        panic!("literal message");
    });
    assert!(literal.is_err());
    let secret = String::from("https://canary-host.example/secret-path?token=CANARY123");
    let formatted = std::thread::Builder::new()
        .name("canary-worker".to_owned())
        .spawn(move || {
            panic!(r"could not open {secret} for C:\Users\CanaryUser\x.txt");
        })
        .expect("a thread")
        .join();
    assert!(formatted.is_err());

    let read = entries(scratch.0);
    let panics = of_area(&read, "panic");
    assert_eq!(panics.len(), 2, "{read:?}");
    assert!(
        panics
            .iter()
            .all(|one| one.level == Level::Error && one.role == 's')
    );
    assert!(
        panics[0].text.contains("literal message"),
        "{}",
        panics[0].text
    );
    assert!(panics[0].text.contains("capture.rs:"), "{}", panics[0].text);
    assert!(panics[0].text.contains(" · frames "), "{}", panics[0].text);
    assert!(
        !panics[0].text.ends_with("frames none"),
        "{}",
        panics[0].text
    );
    assert!(
        panics[1]
            .text
            .starts_with("panic in thread 'canary-worker' at "),
        "{}",
        panics[1].text
    );
    assert!(panics[1].text.contains(WITHHELD), "{}", panics[1].text);

    log::warn!(target: "tauri::manager", "window not found, see https://canary-host.example/secret-path?token=CANARY123 and mailto:canary@example.com");
    log::error!(target: "tauri", "it failed\nat /Users/canaryuser/x");
    log::warn!(target: "html5ever", "ignored warning");
    log::info!(target: "tauri", "ignored info");
    log::error!(target: "tauriX", "ignored error");
    let read = entries(scratch.0);
    let heard = of_area(&read, "library");
    assert_eq!(heard.len(), 2, "{heard:?}");
    assert_eq!(heard[0].level, Level::Warn);
    assert!(
        heard[0]
            .text
            .starts_with("a library warned, tauri::manager: window not found")
    );
    assert_eq!(heard[1].level, Level::Error);
    assert!(
        heard[1]
            .text
            .starts_with("a library failed, tauri: it failed")
    );
    assert!(!raw(scratch.0).contains("ignored"));

    for _ in 0..250 {
        log::warn!(target: "tauri::manager", "again");
    }
    let read = entries(scratch.0);
    let heard = of_area(&read, "library");
    assert_eq!(heard.len(), 201);
    assert_eq!(
        heard
            .iter()
            .filter(|one| one.text == LIBRARIES_SAID_TOO_MUCH)
            .count(),
        1
    );
    assert_eq!(heard[200].text, LIBRARIES_SAID_TOO_MUCH);

    slow(
        "starting a browser",
        Duration::from_millis(100),
        Duration::from_millis(500),
    );
    for _ in 0..30 {
        slow(
            "starting a browser",
            Duration::from_millis(812),
            Duration::from_millis(500),
        );
    }
    let read = entries(scratch.0);
    let slow_ones = of_area(&read, "slow");
    assert_eq!(slow_ones.len(), 20);
    assert!(
        slow_ones
            .iter()
            .all(|one| one.text == "starting a browser took 812 ms" && one.level == Level::Warn)
    );

    let text = raw(scratch.0);
    for secret in [
        "secret-path",
        "CANARY123",
        "CanaryUser",
        "canaryuser",
        "canary@example.com",
    ] {
        assert!(!text.contains(secret), "{secret} in the log");
    }
}
