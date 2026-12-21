//! A notification whose click hands over the token the shortcut's `Activated` left out.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::Duration;

use futures_util::{Stream, StreamExt};
use linkunbound_core::{Language, Store, data_dir};
use tokio::task::JoinHandle;
use tokio::time::{Instant, timeout, timeout_at};
use zbus::zvariant::Value;
use zbus::{Connection, Message, Proxy};

use crate::portal::APP_ID;
use crate::session::{self, Backend};
use crate::settings_app;

const NOTIFICATIONS: &str = "org.freedesktop.Notifications";
const NOTIFICATIONS_PATH: &str = "/org/freedesktop/Notifications";
const DEFAULT_ACTION: &str = "default";
const ICON: &str = "linkunbound-settings";
const TOKENS_FROM_SPEC: (u32, u32) = (1, 2);
const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(2);
const PRESS_WAITS_AT_MOST: Duration = Duration::from_millis(400);
const CLICK_WAITED_FOR: Duration = Duration::from_secs(60);
/// The server sends the token, the click and the close in one go: once one of them is heard,
/// the rest is waited for this long, never longer.
const REST_WAITED_FOR: Duration = Duration::from_millis(250);

thread_local! {
    static SHOWN: RefCell<Option<(u32, JoinHandle<()>)>> = const { RefCell::new(None) };
}

#[must_use]
pub fn worth_asking(carried_a_token: bool, backend: Backend) -> bool {
    !carried_a_token && backend == Backend::Wayland
}

pub async fn needed(carried_a_token: bool) -> bool {
    worth_asking(carried_a_token, session::current().backend) && settings_running().await
}

async fn settings_running() -> bool {
    let asking = async {
        let bus = Connection::session().await.ok()?;
        let reply = bus
            .call_method(
                Some("org.freedesktop.DBus"),
                "/org/freedesktop/DBus",
                Some("org.freedesktop.DBus"),
                "NameHasOwner",
                &(settings_app::bus_name(),),
            )
            .await
            .ok()?;
        reply.body().deserialize::<bool>().ok()
    };
    timeout(PRESS_WAITS_AT_MOST, asking)
        .await
        .ok()
        .flatten()
        .unwrap_or(false)
}

pub fn tell(press: Sender<()>) {
    let (replaces, waiting) = SHOWN.take().unzip();
    if let Some(waiting) = waiting {
        waiting.abort();
    }
    let replaces = replaces.unwrap_or(0);
    let waiting = tokio::task::spawn_local(async move {
        let _ = show(replaces, press).await;
        SHOWN.take();
    });
    SHOWN.set(Some((replaces, waiting)));
}

fn hands_tokens(spec_version: &str, capabilities: &[String]) -> bool {
    capabilities.iter().any(|one| one == "actions") && at_least(spec_version, TOKENS_FROM_SPEC)
}

fn at_least(spelled: &str, wanted: (u32, u32)) -> bool {
    let mut parts = spelled.trim().split('.');
    let major = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minor = parts
        .next()
        .map_or(Some(0), |part| part.parse::<u32>().ok());
    matches!((major, minor), (Some(major), Some(minor)) if (major, minor) >= wanted)
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Heard {
    Token(String),
    Clicked,
    Closed,
    Elsewhere,
}

fn heard(member: &str, id: u32, ours: u32, text: Option<&str>) -> Heard {
    if id != ours {
        return Heard::Elsewhere;
    }
    match (member, text) {
        ("ActivationToken", Some(token)) if !token.trim().is_empty() => {
            Heard::Token(token.to_owned())
        }
        ("ActionInvoked", Some(DEFAULT_ACTION)) => Heard::Clicked,
        ("NotificationClosed", _) => Heard::Closed,
        _ => Heard::Elsewhere,
    }
}

fn read(message: &Message, ours: u32) -> Heard {
    let header = message.header();
    let Some(member) = header.member() else {
        return Heard::Elsewhere;
    };
    let body = message.body();
    let (id, text) = match body.deserialize::<(u32, String)>() {
        Ok((id, text)) => (id, Some(text)),
        Err(_) => match body.deserialize::<(u32, u32)>() {
            Ok((id, _)) => (id, None),
            Err(_) => return Heard::Elsewhere,
        },
    };
    heard(member.as_str(), id, ours, text.as_deref())
}

/// What one notification heard so far. The token stays here until the click goes out, so a
/// notification closed without a click leaves no token behind for a later press.
#[derive(Debug, Default)]
struct Hearing {
    token: Option<String>,
    clicked: bool,
    closed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Outcome {
    Pressed(Option<String>),
    Closed,
    Unanswered,
}

impl Hearing {
    fn hear(&mut self, heard: Heard) {
        match heard {
            Heard::Token(token) => self.token = Some(token),
            Heard::Clicked => self.clicked = true,
            Heard::Closed => self.closed = true,
            Heard::Elsewhere => {}
        }
    }

    fn settled(&self) -> Option<Outcome> {
        (self.clicked && self.token.is_some()).then(|| Outcome::Pressed(self.token.clone()))
    }

    /// A close can be read before the click it came with, and a click before its token.
    fn waits_on_the_rest(&self) -> bool {
        self.clicked || self.closed
    }

    fn after_waiting(self) -> Outcome {
        if self.clicked {
            Outcome::Pressed(self.token)
        } else if self.closed {
            Outcome::Closed
        } else {
            Outcome::Unanswered
        }
    }
}

async fn awaited(heard: impl Stream<Item = Heard>, click: Duration, rest: Duration) -> Outcome {
    let mut heard = std::pin::pin!(heard);
    let mut hearing = Hearing::default();
    let mut deadline = Instant::now() + click;
    let mut resting = false;
    while let Ok(Some(one)) = timeout_at(deadline, heard.next()).await {
        hearing.hear(one);
        if let Some(outcome) = hearing.settled() {
            return outcome;
        }
        if !resting && hearing.waits_on_the_rest() {
            resting = true;
            deadline = deadline.min(Instant::now() + rest);
        }
    }
    hearing.after_waiting()
}

fn words() -> (String, String) {
    let words = Language::chosen(&Store::at(data_dir()).prefs().locale).strings();
    (
        words.notice_settings_open.to_owned(),
        words.notice_settings_bring.to_owned(),
    )
}

async fn show(replaces: u32, press: Sender<()>) -> Option<()> {
    let bus = asked(Connection::session()).await?;
    let server = asked(Proxy::new(
        &bus,
        NOTIFICATIONS,
        NOTIFICATIONS_PATH,
        NOTIFICATIONS,
    ))
    .await?;
    let (capabilities,): (Vec<String>,) = asked(server.call("GetCapabilities", &())).await?;
    let (_, _, _, version): (String, String, String, String) =
        asked(server.call("GetServerInformation", &())).await?;
    if !hands_tokens(&version, &capabilities) {
        return None;
    }
    // One stream keeps the server's order, and it listens before `Notify`, so a quick click is
    // never missed.
    let signals = asked(server.receive_all_signals()).await?;
    let (summary, body) = words();
    let hints = HashMap::from([
        ("desktop-entry", Value::from(APP_ID)),
        ("transient", Value::from(true)),
    ]);
    let actions = [DEFAULT_ACTION, summary.as_str()];
    let id: u32 = asked(server.call(
        "Notify",
        &(
            linkunbound_core::APP_NAME,
            replaces,
            ICON,
            &summary,
            &body,
            &actions[..],
            hints,
            -1_i32,
        ),
    ))
    .await?;
    SHOWN.with_borrow_mut(|shown| {
        if let Some((shown, _)) = shown.as_mut() {
            *shown = id;
        }
    });
    let heard = signals.map(move |message| read(&message, id));
    match awaited(heard, CLICK_WAITED_FOR, REST_WAITED_FOR).await {
        Outcome::Pressed(token) => {
            if let Some(token) = token {
                settings_app::keep_for_settings(token);
            }
            let _ = press.send(());
            Some(())
        }
        Outcome::Closed => Some(()),
        Outcome::Unanswered => asked(server.call::<_, _, ()>("CloseNotification", &(id,))).await,
    }
}

async fn asked<T>(call: impl Future<Output = zbus::Result<T>>) -> Option<T> {
    timeout(ASKING_GIVES_UP_AFTER, call).await.ok()?.ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_press_without_a_token_on_wayland_is_worth_asking_about() {
        assert!(worth_asking(false, Backend::Wayland));
        assert!(!worth_asking(true, Backend::Wayland));
        assert!(!worth_asking(false, Backend::X11), "X11 raises it already");
        assert!(!worth_asking(true, Backend::X11));
        assert!(!worth_asking(false, Backend::None));
    }

    fn said(capabilities: &[&str]) -> Vec<String> {
        capabilities.iter().map(|&one| one.to_owned()).collect()
    }

    #[test]
    fn a_server_of_spec_1_2_with_actions_hands_tokens() {
        assert!(hands_tokens("1.2", &said(&["body", "actions"])));
        assert!(hands_tokens(" 1.3 ", &said(&["actions"])));
        assert!(hands_tokens("2", &said(&["actions"])));
        assert!(hands_tokens("1.2.1", &said(&["actions"])));
    }

    #[test]
    fn an_older_server_or_one_without_actions_hands_none() {
        assert!(!hands_tokens("1.1", &said(&["actions"])));
        assert!(!hands_tokens("1", &said(&["actions"])));
        assert!(!hands_tokens("1.2", &said(&["body", "persistence"])));
        assert!(!hands_tokens("", &said(&["actions"])));
        assert!(!hands_tokens("one.two", &said(&["actions"])));
        assert!(!hands_tokens("1.x", &said(&["actions"])));
    }

    #[test]
    fn the_token_the_click_and_the_close_of_ours_are_heard() {
        assert_eq!(
            heard("ActivationToken", 7, 7, Some("kwin-9")),
            Heard::Token("kwin-9".to_owned())
        );
        assert_eq!(
            heard("ActionInvoked", 7, 7, Some(DEFAULT_ACTION)),
            Heard::Clicked
        );
        assert_eq!(heard("NotificationClosed", 7, 7, None), Heard::Closed);
    }

    #[test]
    fn signals_about_another_notification_or_another_action_are_not_ours() {
        assert_eq!(
            heard("ActionInvoked", 8, 7, Some(DEFAULT_ACTION)),
            Heard::Elsewhere
        );
        assert_eq!(heard("NotificationClosed", 8, 7, None), Heard::Elsewhere);
        assert_eq!(heard("ActionInvoked", 7, 7, Some("undo")), Heard::Elsewhere);
        assert_eq!(heard("ActivationToken", 7, 7, Some("  ")), Heard::Elsewhere);
        assert_eq!(heard("ActivationToken", 7, 7, None), Heard::Elsewhere);
        assert_eq!(heard("Something", 7, 7, Some("x")), Heard::Elsewhere);
    }

    const CLICK: Duration = Duration::from_secs(5);
    const REST: Duration = Duration::from_millis(20);

    fn token() -> Heard {
        Heard::Token("kwin-9".to_owned())
    }

    fn pressed() -> Outcome {
        Outcome::Pressed(Some("kwin-9".to_owned()))
    }

    fn outcome_of(heard: Vec<Heard>, stays_quiet: bool, click: Duration) -> Outcome {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap();
        let heard = futures_util::stream::iter(heard);
        runtime.block_on(async {
            if stays_quiet {
                awaited(heard.chain(futures_util::stream::pending()), click, REST).await
            } else {
                awaited(heard, click, REST).await
            }
        })
    }

    #[test]
    fn a_token_then_a_click_presses_with_the_token_at_once() {
        let started = std::time::Instant::now();
        let outcome = outcome_of(vec![token(), Heard::Clicked, Heard::Closed], true, CLICK);
        assert_eq!(outcome, pressed());
        assert!(started.elapsed() < Duration::from_secs(2));
    }

    #[test]
    fn a_close_read_before_the_click_of_the_same_batch_still_presses() {
        let outcome = outcome_of(vec![token(), Heard::Closed, Heard::Clicked], true, CLICK);
        assert_eq!(outcome, pressed());
    }

    #[test]
    fn a_click_read_before_its_token_still_presses_with_it() {
        let outcome = outcome_of(vec![Heard::Clicked, token(), Heard::Closed], true, CLICK);
        assert_eq!(outcome, pressed());
    }

    #[test]
    fn a_close_without_a_click_is_closed_and_hands_out_no_token() {
        let outcome = outcome_of(vec![token(), Heard::Closed], true, CLICK);
        assert_eq!(outcome, Outcome::Closed);
    }

    #[test]
    fn a_click_with_no_token_ever_presses_without_one_after_the_rest_wait() {
        let outcome = outcome_of(vec![Heard::Clicked], true, CLICK);
        assert_eq!(outcome, Outcome::Pressed(None));
    }

    #[test]
    fn a_click_and_a_close_with_no_token_press_without_one() {
        let outcome = outcome_of(vec![Heard::Closed, Heard::Clicked], true, CLICK);
        assert_eq!(outcome, Outcome::Pressed(None));
    }

    #[test]
    fn a_quiet_server_leaves_the_notice_unanswered_at_the_click_deadline() {
        let outcome = outcome_of(vec![], true, Duration::from_millis(30));
        assert_eq!(outcome, Outcome::Unanswered);
    }

    #[test]
    fn a_token_alone_leaves_the_notice_unanswered_at_the_click_deadline() {
        let outcome = outcome_of(vec![token()], true, Duration::from_millis(30));
        assert_eq!(outcome, Outcome::Unanswered);
    }

    #[test]
    fn a_stream_that_ends_with_nothing_is_unanswered() {
        assert_eq!(outcome_of(vec![], false, CLICK), Outcome::Unanswered);
        assert_eq!(
            outcome_of(vec![Heard::Elsewhere], false, CLICK),
            Outcome::Unanswered
        );
    }

    #[test]
    fn a_stream_that_ends_after_a_close_or_a_click_answers_at_once() {
        assert_eq!(
            outcome_of(vec![token(), Heard::Closed], false, CLICK),
            Outcome::Closed
        );
        assert_eq!(
            outcome_of(vec![Heard::Clicked, token()], false, CLICK),
            pressed()
        );
    }

    #[test]
    fn signals_about_something_else_in_between_change_nothing() {
        let outcome = outcome_of(
            vec![
                Heard::Elsewhere,
                token(),
                Heard::Elsewhere,
                Heard::Clicked,
                Heard::Elsewhere,
            ],
            true,
            CLICK,
        );
        assert_eq!(outcome, pressed());
        let outcome = outcome_of(
            vec![Heard::Elsewhere, token(), Heard::Elsewhere, Heard::Closed],
            true,
            CLICK,
        );
        assert_eq!(outcome, Outcome::Closed);
    }

    #[test]
    fn a_hearing_settles_only_with_a_click_and_a_token() {
        let mut hearing = Hearing::default();
        assert_eq!(hearing.settled(), None);
        hearing.hear(token());
        assert_eq!(hearing.settled(), None);
        hearing.hear(Heard::Closed);
        assert_eq!(hearing.settled(), None);
        hearing.hear(Heard::Clicked);
        assert_eq!(hearing.settled(), Some(pressed()));
    }

    #[test]
    fn a_hearing_waits_on_the_rest_once_a_click_or_a_close_is_heard() {
        let mut hearing = Hearing::default();
        assert!(!hearing.waits_on_the_rest());
        hearing.hear(token());
        hearing.hear(Heard::Elsewhere);
        assert!(!hearing.waits_on_the_rest());
        hearing.hear(Heard::Closed);
        assert!(hearing.waits_on_the_rest());
        let mut clicked = Hearing::default();
        clicked.hear(Heard::Clicked);
        assert!(clicked.waits_on_the_rest());
    }

    #[test]
    fn after_waiting_a_click_beats_a_close_and_a_close_beats_nothing() {
        let mut hearing = Hearing::default();
        hearing.hear(token());
        hearing.hear(Heard::Closed);
        hearing.hear(Heard::Clicked);
        assert_eq!(hearing.after_waiting(), pressed());
        let mut closed = Hearing::default();
        closed.hear(token());
        closed.hear(Heard::Closed);
        assert_eq!(closed.after_waiting(), Outcome::Closed);
        assert_eq!(Hearing::default().after_waiting(), Outcome::Unanswered);
    }

    #[test]
    fn the_words_are_there_in_every_language() {
        for language in Language::all() {
            let words = language.strings();
            assert!(!words.notice_settings_open.trim().is_empty());
            assert!(!words.notice_settings_bring.trim().is_empty());
        }
    }
}
