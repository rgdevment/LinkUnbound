use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::channel;
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use crate::activation;
use crate::portal::{self, APP_ID};

const INTERFACE: &str = "org.SingleInstance.DBus";
const METHOD: &str = "ExecuteCallback";
const ANSWER_WAIT: Duration = Duration::from_secs(2);

static FOR_SETTINGS: Mutex<Option<String>> = Mutex::new(None);

static CAME_WITH_SPENT: AtomicBool = AtomicBool::new(false);

/// The token the tray or the shortcut event carried, for the settings that event opens. A newer
/// one replaces it: only the latest input can still bring a window up.
pub fn keep_for_settings(token: String) {
    if token.trim().is_empty() {
        return;
    }
    *FOR_SETTINGS.lock().unwrap_or_else(PoisonError::into_inner) = Some(token);
}

/// What settings is handed to come to the front: the token an event left, else, once per
/// process, the one this process was started with. The second copy a launcher starts hands on
/// its own that way; a token is good once, so the resident's never goes out twice.
pub fn token_for_settings() -> Option<String> {
    let kept = FOR_SETTINGS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    chosen(kept, || {
        (!CAME_WITH_SPENT.swap(true, Ordering::Relaxed))
            .then(activation::came_with)
            .flatten()
    })
}

fn chosen(kept: Option<String>, came_with: impl FnOnce() -> Option<String>) -> Option<String> {
    kept.or_else(came_with)
}

/// Only a running settings owns its single-instance name, so this never starts one.
#[must_use]
pub fn close_settings() -> bool {
    let (answer, answered) = channel();
    let asked = portal::run(move || async move {
        let _ = answer.send(tell(&[linkunbound_core::SETTINGS, linkunbound_core::QUIT]).await);
    });
    asked && answered.recv_timeout(ANSWER_WAIT).unwrap_or(false)
}

async fn tell(args: &[&str]) -> bool {
    let calling = async {
        let bus = zbus::Connection::session().await.ok()?;
        let argv: Vec<String> = args.iter().map(|&one| one.to_owned()).collect();
        bus.call_method(
            Some(bus_name().as_str()),
            object_path().as_str(),
            Some(INTERFACE),
            METHOD,
            &(argv, ""),
        )
        .await
        .ok()
    };
    tokio::time::timeout(ANSWER_WAIT, calling)
        .await
        .ok()
        .flatten()
        .is_some()
}

pub(crate) fn bus_name() -> String {
    format!("{APP_ID}.SingleInstance")
}

fn object_path() -> String {
    format!("/{}", bus_name().replace('.', "/").replace('-', "_"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_and_path_are_the_ones_the_single_instance_serves() {
        assert_eq!(bus_name(), "dev.rgdevment.linkunbound.SingleInstance");
        assert_eq!(object_path(), "/dev/rgdevment/linkunbound/SingleInstance");
    }

    #[test]
    fn a_token_an_event_left_goes_before_the_one_the_process_came_with() {
        assert_eq!(
            chosen(Some("kwin-4".to_owned()), || Some("launcher".to_owned())).as_deref(),
            Some("kwin-4")
        );
        assert_eq!(
            chosen(None, || Some("launcher".to_owned())).as_deref(),
            Some("launcher")
        );
        assert_eq!(chosen(None, || None), None);
    }

    #[test]
    fn the_kept_token_goes_once_and_a_blank_one_is_not_kept() {
        keep_for_settings("   ".to_owned());
        keep_for_settings("kwin-4".to_owned());
        keep_for_settings("kwin-5".to_owned());
        keep_for_settings(String::new());
        assert_eq!(token_for_settings().as_deref(), Some("kwin-5"));
        let _ = token_for_settings();
        assert_eq!(token_for_settings(), None, "the launch token goes out once");
    }

    #[test]
    fn with_no_settings_running_nobody_hears_and_nothing_hangs() {
        let started = std::time::Instant::now();
        assert!(!close_settings());
        assert!(started.elapsed() < ANSWER_WAIT * 2);
    }
}
