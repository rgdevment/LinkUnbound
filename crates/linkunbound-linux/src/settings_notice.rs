//! A notification whose click hands over the token the shortcut's `Activated` left out.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::time::Duration;

use futures_util::StreamExt;
use futures_util::stream::select;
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
    // Listening before `Notify`, so a quick click is never missed.
    let tokens = asked(server.receive_signal("ActivationToken")).await?;
    let clicks = asked(server.receive_signal("ActionInvoked")).await?;
    let closes = asked(server.receive_signal("NotificationClosed")).await?;
    let (summary, body) = words();
    let hints = HashMap::from([
        ("desktop-entry", Value::from(APP_ID)),
        ("transient", Value::from(true)),
    ]);
    let actions = [DEFAULT_ACTION, summary.as_str()];
    let id: u32 = asked(server.call(
        "Notify",
        &(
            "tabear",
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
    let mut signals = select(select(tokens, clicks), closes);
    let deadline = Instant::now() + CLICK_WAITED_FOR;
    while let Ok(Some(message)) = timeout_at(deadline, signals.next()).await {
        match read(&message, id) {
            Heard::Token(token) => settings_app::keep_for_settings(token),
            Heard::Clicked => {
                let _ = press.send(());
                return Some(());
            }
            Heard::Closed => return Some(()),
            Heard::Elsewhere => {}
        }
    }
    asked(server.call::<_, _, ()>("CloseNotification", &(id,))).await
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

    #[test]
    fn the_words_are_there_in_every_language() {
        for language in Language::all() {
            let words = language.strings();
            assert!(!words.notice_settings_open.trim().is_empty());
            assert!(!words.notice_settings_bring.trim().is_empty());
        }
    }
}
