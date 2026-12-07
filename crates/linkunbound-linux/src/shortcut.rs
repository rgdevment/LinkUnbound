//! The global shortcut on Wayland, through the GlobalShortcuts portal on the portal's thread.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use ashpd::desktop::global_shortcuts::{
    BindShortcutsOptions, ConfigureShortcutsOptions, GlobalShortcuts, ListShortcutsOptions,
    NewShortcut, Shortcut,
};
use ashpd::desktop::{CreateSessionOptions, ResponseError, Session};
use ashpd::zbus::wire::OwnedVariant;
use futures_util::StreamExt;
use linkunbound_core::Claim;
use tokio::sync::mpsc::{
    UnboundedReceiver, UnboundedSender, WeakUnboundedSender, unbounded_channel,
};
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::portal;

pub const ID: &str = "open-settings";
const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(5);
const ANSWER_GIVES_UP_AFTER: Duration = Duration::from_secs(120);
const CONFIGURES_FROM_VERSION: u32 = 2;
/// A portal that just took its name may not serve its interfaces yet.
const REOPENING_WAITS: [Duration; 3] = [
    Duration::ZERO,
    Duration::from_secs(1),
    Duration::from_secs(3),
];

/// Where newer portals hand the token of the press that activated the shortcut.
const ACTIVATION_TOKEN_KEY: &str = "activation_token";

fn token_in(options: &HashMap<String, OwnedVariant>) -> Option<String> {
    let value = options.get(ACTIVATION_TOKEN_KEY)?.try_clone().ok()?;
    String::try_from(value)
        .ok()
        .filter(|token| !token.trim().is_empty())
}

#[must_use]
pub fn xdg_trigger(spelled: &str) -> Option<String> {
    let mut modifiers: Vec<&'static str> = Vec::new();
    let mut key = None;
    for part in spelled.split('+').map(str::trim) {
        match modifier(part) {
            Some(named) if !modifiers.contains(&named) => modifiers.push(named),
            Some(_) => {}
            None if key.is_none() => key = Some(keysym(part)?),
            None => return None,
        }
    }
    let key = key?;
    Some(
        modifiers
            .into_iter()
            .chain([key.as_str()])
            .collect::<Vec<_>>()
            .join("+"),
    )
}

fn modifier(part: &str) -> Option<&'static str> {
    Some(match part.to_ascii_uppercase().as_str() {
        "CTRL" | "CONTROL" => "CTRL",
        "ALT" | "OPTION" => "ALT",
        "SHIFT" => "SHIFT",
        "SUPER" | "META" | "COMMAND" | "CMD" | "WIN" => "LOGO",
        _ => return None,
    })
}

fn keysym(part: &str) -> Option<String> {
    let upper = part.to_ascii_uppercase();
    let bare = upper
        .strip_prefix("KEY")
        .or_else(|| upper.strip_prefix("DIGIT"))
        .filter(|rest| rest.len() == 1)
        .unwrap_or(&upper);
    let mut chars = bare.chars();
    if let (Some(only), None) = (chars.next(), chars.next())
        && only.is_ascii_alphanumeric()
    {
        return Some(only.to_ascii_lowercase().to_string());
    }
    if let Some(number) = bare.strip_prefix('F')
        && !number.starts_with('0')
        && let Ok(n) = number.parse::<u8>()
        && (1..=24).contains(&n)
    {
        return Some(format!("F{n}"));
    }
    let named = match bare {
        "SPACE" => "space",
        "ENTER" | "RETURN" => "Return",
        "ESCAPE" | "ESC" => "Escape",
        "TAB" => "Tab",
        "MINUS" | "-" => "minus",
        "EQUAL" | "=" => "equal",
        "COMMA" | "," => "comma",
        "PERIOD" | "." => "period",
        "SLASH" | "/" => "slash",
        "SEMICOLON" | ";" => "semicolon",
        "QUOTE" | "'" => "apostrophe",
        "BACKQUOTE" | "`" => "grave",
        "BRACKETLEFT" | "[" => "bracketleft",
        "BRACKETRIGHT" | "]" => "bracketright",
        "BACKSLASH" | "\\" => "backslash",
        _ => return None,
    };
    Some(named.to_owned())
}

fn answer_of(bound: Option<&str>, asked: bool) -> Claim {
    match bound.filter(|trigger| !trigger.trim().is_empty()) {
        Some(trigger) => Claim::Held(trigger.to_owned()),
        None if asked => Claim::Refused,
        None => Claim::NeedsConfirmation,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Step {
    Answer(Claim),
    Bind,
    Configure,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Here<'a> {
    listed: Option<&'a str>,
    held_by_this_session: Option<&'a str>,
    bound_by_this_session: bool,
}

fn filled(trigger: Option<&str>) -> Option<&str> {
    trigger.filter(|trigger| !trigger.trim().is_empty())
}

/// Only a bind in this session brings `Activated`; KDE lists past binds, GNOME lists none.
fn next_step(here: Here<'_>, asked: bool, confirmed: bool, version: u32) -> Step {
    if asked {
        return if filled(here.held_by_this_session).is_some() && version >= CONFIGURES_FROM_VERSION
        {
            Step::Configure
        } else {
            Step::Bind
        };
    }
    if !here.bound_by_this_session && (filled(here.listed).is_some() || confirmed) {
        Step::Bind
    } else {
        Step::Answer(answer_of(here.listed, false))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum BindEnd {
    Answered(Option<String>),
    Cancelled,
    /// GNOME 48 ends a bind it made with code 2.
    Unclear,
    DialogStillOpen,
}

fn settle(end: &BindEnd, listed_after: Option<&str>, asked: bool) -> Claim {
    match end {
        BindEnd::Answered(bound) => answer_of(bound.as_deref(), asked),
        BindEnd::Cancelled => Claim::Refused,
        BindEnd::Unclear => answer_of(listed_after, asked),
        BindEnd::DialogStillOpen => answer_of(listed_after, false),
    }
}

/// KDE keeps a shortcut the person refused with no key, and binds it again at once without a
/// dialog: asked again, only the desktop's shortcut settings can give it a key. A key cleared in
/// the dialog itself answers the same, and the settings are the right place for it too.
fn opens_the_settings(end: &BindEnd, asked: bool, version: u32) -> bool {
    asked
        && version >= CONFIGURES_FROM_VERSION
        && matches!(end, BindEnd::Answered(Some(bound)) if filled(Some(bound)).is_none())
}

/// `None` opens the settings; the key the person gives there comes later as a change.
fn after_bind(
    end: &BindEnd,
    listed_after: Option<&str>,
    asked: bool,
    version: u32,
) -> Option<Claim> {
    (!opens_the_settings(end, asked, version)).then(|| settle(end, listed_after, asked))
}

fn still_confirmed(before: bool, claim: &Claim) -> bool {
    match claim {
        Claim::Held(_) => true,
        Claim::Refused | Claim::Off => false,
        Claim::NeedsConfirmation | Claim::Taken | Claim::Unsupported => before,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Redo {
    Nothing,
    Forget,
    Again(String),
}

/// A portal that restarted lost its sessions: a held trigger is asked for again, unasked, as at
/// start; with nothing held, a dead session is only forgotten.
fn after_return(holding: Option<&str>, open: bool) -> Redo {
    match holding {
        Some(trigger) => Redo::Again(trigger.to_owned()),
        None if open => Redo::Forget,
        None => Redo::Nothing,
    }
}

fn ours(shortcuts: &[Shortcut]) -> Option<&str> {
    shortcuts
        .iter()
        .find(|shortcut| shortcut.id() == ID)
        .map(Shortcut::trigger_description)
}

enum Order {
    Hold {
        trigger: String,
        description: String,
        asked: bool,
        confirmed: bool,
    },
    Release,
    Returned,
}

type AnswerForTrigger = (String, Claim);

pub struct Keeper {
    orders: UnboundedSender<Order>,
    heard: Receiver<AnswerForTrigger>,
    presses: Receiver<()>,
    trigger: Option<String>,
    last: Option<Claim>,
}

impl Keeper {
    #[must_use]
    pub fn start() -> Option<Self> {
        let (orders, inbox) = unbounded_channel();
        let (answer, heard) = channel();
        let (press, presses) = channel();
        let again = orders.downgrade();
        portal::run(move || keep(inbox, again, answer, press))
            .then(|| Self::with(orders, heard, presses))
    }

    fn with(
        orders: UnboundedSender<Order>,
        heard: Receiver<AnswerForTrigger>,
        presses: Receiver<()>,
    ) -> Self {
        Self {
            orders,
            heard,
            presses,
            trigger: None,
            last: None,
        }
    }

    /// `held_before` is what the desktop held last run: it is bound again unasked, without a dialog.
    pub fn claim(
        &mut self,
        trigger: &str,
        asked: bool,
        held_before: Option<&str>,
        description: impl FnOnce() -> String,
    ) -> Claim {
        let same = self.trigger.as_deref() == Some(trigger);
        let unasked_guess = || match held_before {
            Some(held) if !asked => Claim::Held(held.to_owned()),
            _ => Claim::NeedsConfirmation,
        };
        if same && !asked {
            return self.last.clone().unwrap_or_else(unasked_guess);
        }
        let order = Order::Hold {
            trigger: trigger.to_owned(),
            description: description(),
            asked,
            confirmed: held_before.is_some(),
        };
        if self.orders.send(order).is_err() {
            self.trigger = None;
            self.last = None;
            return Claim::Unsupported;
        }
        let meanwhile = match &self.last {
            Some(Claim::Held(held)) if same => Claim::Held(held.clone()),
            _ if same => Claim::NeedsConfirmation,
            _ => unasked_guess(),
        };
        if !same {
            self.trigger = Some(trigger.to_owned());
            self.last = None;
        }
        meanwhile
    }

    pub fn release(&mut self) {
        if self.trigger.take().is_some() {
            let _ = self.orders.send(Order::Release);
        }
        self.last = None;
    }

    pub fn settled(&mut self) -> Option<Claim> {
        while let Ok((trigger, claim)) = self.heard.try_recv() {
            if self.trigger.as_deref() == Some(trigger.as_str()) {
                self.last = Some(claim.clone());
                return Some(claim);
            }
        }
        None
    }

    #[must_use]
    pub fn pressed(&self) -> bool {
        let mut pressed = false;
        while self.presses.try_recv().is_ok() {
            pressed = true;
        }
        pressed && self.trigger.is_some()
    }
}

/// Weak, so the resident letting go of the keeper still ends `keep`.
async fn tell_when_the_portal_returns(orders: WeakUnboundedSender<Order>) {
    let mut returns = portal::returns();
    while returns.changed().await.is_ok() {
        let Some(orders) = orders.upgrade() else {
            return;
        };
        if orders.send(Order::Returned).is_err() {
            return;
        }
    }
}

/// One order at a time: a dialog the person has open holds the orders behind it.
async fn keep(
    mut orders: UnboundedReceiver<Order>,
    again: WeakUnboundedSender<Order>,
    answer: Sender<AnswerForTrigger>,
    press: Sender<()>,
) {
    tokio::task::spawn_local(tell_when_the_portal_returns(again));
    let holding: Rc<RefCell<Option<String>>> = Rc::new(RefCell::new(None));
    let mut open: Option<Open> = None;
    let mut described = String::new();
    let mut confirmed = false;
    while let Some(order) = orders.recv().await {
        match order {
            Order::Release => {
                holding.replace(None);
                confirmed = false;
                if let Some(open) = open.take() {
                    open.close().await;
                }
            }
            Order::Hold {
                trigger,
                description,
                asked,
                confirmed: before,
            } => {
                holding.replace(Some(trigger.clone()));
                described.clone_from(&description);
                confirmed |= before;
                if open.is_none() {
                    open = Open::start(&holding, &answer, &press).await;
                }
                let claim = match open.as_mut() {
                    Some(open) => open.hold(&trigger, &description, asked, confirmed).await,
                    None => Claim::Unsupported,
                };
                confirmed = still_confirmed(confirmed, &claim);
                let _ = answer.send((trigger, claim));
            }
            Order::Returned => {
                let held = holding.borrow().clone();
                match after_return(held.as_deref(), open.is_some()) {
                    Redo::Nothing => {}
                    Redo::Forget => forget(open.take()).await,
                    Redo::Again(trigger) => {
                        forget(open.take()).await;
                        for wait in REOPENING_WAITS {
                            tokio::time::sleep(wait).await;
                            open = Open::start(&holding, &answer, &press).await;
                            if open.is_some() {
                                break;
                            }
                        }
                        let claim = match open.as_mut() {
                            Some(open) => open.hold(&trigger, &described, false, confirmed).await,
                            None => answer_of(None, false),
                        };
                        confirmed = still_confirmed(confirmed, &claim);
                        let _ = answer.send((trigger, claim));
                    }
                }
            }
        }
    }
}

/// A session of the portal that left is closed anyway: one it never lost would stay behind.
async fn forget(open: Option<Open>) {
    if let Some(open) = open {
        open.close().await;
    }
}

struct Open {
    portal: GlobalShortcuts,
    session: Session<GlobalShortcuts>,
    bound_by_this_session: bool,
    held_by_this_session: Option<String>,
    listeners: [JoinHandle<()>; 2],
}

impl Open {
    async fn start(
        holding: &Rc<RefCell<Option<String>>>,
        answer: &Sender<AnswerForTrigger>,
        press: &Sender<()>,
    ) -> Option<Self> {
        let portal = timeout(ASKING_GIVES_UP_AFTER, GlobalShortcuts::new())
            .await
            .ok()?
            .ok()?;
        let session = Self::new_session(&portal).await?;
        let Some((activated, changed)) = Self::subscribe(&portal).await else {
            let _ = timeout(ASKING_GIVES_UP_AFTER, session.close()).await;
            return None;
        };
        let press = press.clone();
        let hearing = tokio::task::spawn_local(async move {
            let mut activated = std::pin::pin!(activated);
            while let Some(activation) = activated.next().await {
                if activation.shortcut_id() != ID {
                    continue;
                }
                if let Some(token) = token_in(activation.options()) {
                    crate::settings_app::keep_for_settings(token);
                }
                if press.send(()).is_err() {
                    return;
                }
            }
        });
        let holding = Rc::clone(holding);
        let answer = answer.clone();
        let following = tokio::task::spawn_local(async move {
            let mut changed = std::pin::pin!(changed);
            while let Some(change) = changed.next().await {
                let Some(bound) = ours(change.shortcuts()) else {
                    continue;
                };
                let Some(trigger) = holding.borrow().clone() else {
                    continue;
                };
                if answer
                    .send((trigger, answer_of(Some(bound), false)))
                    .is_err()
                {
                    return;
                }
            }
        });
        Some(Self {
            portal,
            session,
            bound_by_this_session: false,
            held_by_this_session: None,
            listeners: [hearing, following],
        })
    }

    async fn new_session(portal: &GlobalShortcuts) -> Option<Session<GlobalShortcuts>> {
        timeout(
            ASKING_GIVES_UP_AFTER,
            portal.create_session(CreateSessionOptions::default()),
        )
        .await
        .ok()?
        .ok()
    }

    async fn renew_session(&mut self) -> bool {
        let Some(fresh) = Self::new_session(&self.portal).await else {
            return false;
        };
        let spent = std::mem::replace(&mut self.session, fresh);
        let _ = timeout(ASKING_GIVES_UP_AFTER, spent.close()).await;
        self.bound_by_this_session = false;
        self.held_by_this_session = None;
        true
    }

    async fn subscribe(
        portal: &GlobalShortcuts,
    ) -> Option<(
        impl futures_util::Stream<Item = ashpd::desktop::global_shortcuts::Activated> + use<>,
        impl futures_util::Stream<Item = ashpd::desktop::global_shortcuts::ShortcutsChanged> + use<>,
    )> {
        let activated = timeout(ASKING_GIVES_UP_AFTER, portal.receive_activated())
            .await
            .ok()?
            .ok()?;
        let changed = timeout(ASKING_GIVES_UP_AFTER, portal.receive_shortcuts_changed())
            .await
            .ok()?
            .ok()?;
        Some((activated, changed))
    }

    async fn listed(&self) -> Result<Option<String>, ()> {
        let listed = timeout(
            ASKING_GIVES_UP_AFTER,
            self.portal
                .list_shortcuts(&self.session, ListShortcutsOptions::default()),
        )
        .await;
        match listed {
            Ok(Ok(request)) => request
                .response()
                .map(|list| ours(list.shortcuts()).map(str::to_owned))
                .map_err(|_| ()),
            _ => Err(()),
        }
    }

    async fn bound(&self) -> Option<String> {
        match self.listed().await {
            Ok(bound) => bound,
            Err(()) => self.listed().await.ok().flatten(),
        }
    }

    async fn hold(
        &mut self,
        trigger: &str,
        description: &str,
        asked: bool,
        confirmed: bool,
    ) -> Claim {
        let listed = self.bound().await;
        let here = Here {
            listed: listed.as_deref(),
            held_by_this_session: self.held_by_this_session.as_deref(),
            bound_by_this_session: self.bound_by_this_session,
        };
        match next_step(here, asked, confirmed, self.portal.version()) {
            Step::Answer(claim) => claim,
            Step::Configure => {
                self.configure().await;
                answer_of(
                    listed
                        .or_else(|| self.held_by_this_session.clone())
                        .as_deref(),
                    false,
                )
            }
            Step::Bind if self.bound_by_this_session && !self.renew_session().await => {
                Claim::NeedsConfirmation
            }
            Step::Bind => {
                let claim = self.bind(trigger, description, asked).await;
                self.bound_by_this_session = true;
                self.held_by_this_session = match &claim {
                    Claim::Held(held) => Some(held.clone()),
                    _ => None,
                };
                claim
            }
        }
    }

    async fn bind(&self, trigger: &str, description: &str, asked: bool) -> Claim {
        let wanted = [NewShortcut::new(ID, description).preferred_trigger(trigger)];
        let bound = timeout(
            ANSWER_GIVES_UP_AFTER,
            self.portal.bind_shortcuts(
                &self.session,
                &wanted,
                None,
                BindShortcutsOptions::default(),
            ),
        )
        .await;
        let end = match bound {
            Err(_) => BindEnd::DialogStillOpen,
            Ok(Err(_)) => BindEnd::Unclear,
            Ok(Ok(request)) => match request.response() {
                Ok(bound) => BindEnd::Answered(ours(bound.shortcuts()).map(str::to_owned)),
                Err(ashpd::Error::Response(ResponseError::Cancelled)) => BindEnd::Cancelled,
                Err(_) => BindEnd::Unclear,
            },
        };
        let listed_after = match end {
            BindEnd::Answered(_) | BindEnd::Cancelled => None,
            BindEnd::Unclear | BindEnd::DialogStillOpen => self.bound().await,
        };
        if let Some(claim) = after_bind(&end, listed_after.as_deref(), asked, self.portal.version())
        {
            return claim;
        }
        if self.configure().await {
            Claim::NeedsConfirmation
        } else {
            settle(&end, None, asked)
        }
    }

    /// Whether the desktop took the call: a backend without the settings answers an error.
    async fn configure(&self) -> bool {
        matches!(
            timeout(
                ASKING_GIVES_UP_AFTER,
                self.portal.configure_shortcuts(
                    &self.session,
                    None,
                    ConfigureShortcutsOptions::default(),
                ),
            )
            .await,
            Ok(Ok(_))
        )
    }

    async fn close(self) {
        let _ = timeout(ASKING_GIVES_UP_AFTER, self.session.close()).await;
    }
}

/// A dropped handle leaves its task running, and a dead session's listeners must not.
impl Drop for Open {
    fn drop(&mut self) {
        for listener in &self.listeners {
            listener.abort();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(pairs: &[(&str, ashpd::zbus::Variant<'static>)]) -> HashMap<String, OwnedVariant> {
        pairs
            .iter()
            .map(|(key, value)| {
                let owned = OwnedVariant::try_from(value.try_clone().unwrap()).unwrap();
                ((*key).to_owned(), owned)
            })
            .collect()
    }

    #[test]
    fn the_press_brings_its_token_when_the_portal_has_one() {
        use ashpd::zbus::Variant;
        let given = options(&[(ACTIVATION_TOKEN_KEY, Variant::from("kwin-7"))]);
        assert_eq!(token_in(&given).as_deref(), Some("kwin-7"));
        assert_eq!(token_in(&HashMap::new()), None);
        let blank = options(&[(ACTIVATION_TOKEN_KEY, Variant::from("  "))]);
        assert_eq!(token_in(&blank), None);
        let not_text = options(&[(ACTIVATION_TOKEN_KEY, Variant::from(7_u32))]);
        assert_eq!(token_in(&not_text), None);
        let elsewhere = options(&[("activation-token", Variant::from("kwin-7"))]);
        assert_eq!(token_in(&elsewhere), None);
    }

    fn keeper() -> (
        Keeper,
        UnboundedReceiver<Order>,
        Sender<AnswerForTrigger>,
        Sender<()>,
    ) {
        let (orders, inbox) = unbounded_channel();
        let (answer, heard) = channel();
        let (press, presses) = channel();
        (Keeper::with(orders, heard, presses), inbox, answer, press)
    }

    fn held_order(order: Order) -> (String, String, bool, bool) {
        match order {
            Order::Hold {
                trigger,
                description,
                asked,
                confirmed,
            } => (trigger, description, asked, confirmed),
            Order::Release | Order::Returned => panic!("expected a hold order"),
        }
    }

    #[test]
    fn every_letter_becomes_its_lowercase_keysym() {
        for letter in 'A'..='Z' {
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{letter}")),
                Some(format!("CTRL+{}", letter.to_ascii_lowercase()))
            );
        }
    }

    #[test]
    fn every_key_spelling_of_a_letter_becomes_its_lowercase_keysym() {
        assert_eq!(xdg_trigger("KeyL"), Some("l".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+KeyL"), Some("CTRL+l".to_owned()));
    }

    #[test]
    fn every_digit_becomes_itself_bare_or_spelled_as_a_digit_key() {
        for digit in 0..=9 {
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{digit}")),
                Some(format!("CTRL+{digit}"))
            );
            assert_eq!(
                xdg_trigger(&format!("Ctrl+Digit{digit}")),
                Some(format!("CTRL+{digit}"))
            );
        }
    }

    #[test]
    fn every_function_key_up_to_f24_keeps_its_name() {
        for n in 1..=24 {
            assert_eq!(xdg_trigger(&format!("Alt+F{n}")), Some(format!("ALT+F{n}")));
        }
    }

    #[test]
    fn a_lone_function_key_has_no_modifiers() {
        assert_eq!(xdg_trigger("F9"), Some("F9".to_owned()));
    }

    #[test]
    fn named_keys_use_their_xkb_names() {
        assert_eq!(xdg_trigger("Ctrl+Space"), Some("CTRL+space".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+Escape"), Some("CTRL+Escape".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+Enter"), Some("CTRL+Return".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+Tab"), Some("CTRL+Tab".to_owned()));
    }

    #[test]
    fn punctuation_keys_use_their_xkb_names() {
        let cases = [
            ("Minus", "minus"),
            ("Equal", "equal"),
            ("Comma", "comma"),
            ("Period", "period"),
            ("Slash", "slash"),
            ("Semicolon", "semicolon"),
            ("Quote", "apostrophe"),
            ("Backquote", "grave"),
            ("BracketLeft", "bracketleft"),
            ("BracketRight", "bracketright"),
            ("Backslash", "backslash"),
        ];
        for (spelled, keysym) in cases {
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{spelled}")),
                Some(format!("CTRL+{keysym}"))
            );
        }
    }

    #[test]
    fn modifiers_use_the_names_of_the_xdg_spec() {
        assert_eq!(xdg_trigger("Ctrl+A"), Some("CTRL+a".to_owned()));
        assert_eq!(xdg_trigger("Control+A"), Some("CTRL+a".to_owned()));
        assert_eq!(xdg_trigger("Alt+A"), Some("ALT+a".to_owned()));
        assert_eq!(xdg_trigger("Shift+A"), Some("SHIFT+a".to_owned()));
        assert_eq!(xdg_trigger("Super+A"), Some("LOGO+a".to_owned()));
        assert_eq!(xdg_trigger("Meta+A"), Some("LOGO+a".to_owned()));
    }

    #[test]
    fn modifiers_keep_the_order_they_were_spelled_in() {
        assert_eq!(xdg_trigger("Ctrl+Shift+L"), Some("CTRL+SHIFT+l".to_owned()));
        assert_eq!(xdg_trigger("Alt+Shift+L"), Some("ALT+SHIFT+l".to_owned()));
        assert_eq!(
            xdg_trigger("Control+Alt+Digit1"),
            Some("CTRL+ALT+1".to_owned())
        );
    }

    #[test]
    fn a_trigger_is_read_regardless_of_case() {
        assert_eq!(xdg_trigger("ctrl+shift+l"), Some("CTRL+SHIFT+l".to_owned()));
    }

    #[test]
    fn a_repeated_modifier_is_named_once() {
        assert_eq!(xdg_trigger("Ctrl+Control+L"), Some("CTRL+l".to_owned()));
    }

    #[test]
    fn a_trigger_without_a_key_is_refused() {
        assert_eq!(xdg_trigger(""), None);
        assert_eq!(xdg_trigger("Shift"), None);
        assert_eq!(xdg_trigger("Ctrl+Shift"), None);
    }

    #[test]
    fn a_trigger_with_two_keys_is_refused() {
        assert_eq!(xdg_trigger("Ctrl+A+B"), None);
    }

    #[test]
    fn an_unknown_key_is_refused() {
        assert_eq!(xdg_trigger("Ctrl+Banana"), None);
    }

    #[test]
    fn function_keys_out_of_range_or_padded_are_refused() {
        assert_eq!(xdg_trigger("F0"), None);
        assert_eq!(xdg_trigger("F25"), None);
        assert_eq!(xdg_trigger("F01"), None);
    }

    #[test]
    fn a_bound_trigger_is_held_whether_asked_or_not() {
        let held = Claim::Held("CTRL+l".to_owned());
        assert_eq!(answer_of(Some("CTRL+l"), false), held);
        assert_eq!(answer_of(Some("CTRL+l"), true), held);
    }

    #[test]
    fn an_empty_or_blank_trigger_is_not_held() {
        assert_eq!(answer_of(Some(""), false), Claim::NeedsConfirmation);
        assert_eq!(answer_of(Some("   "), false), Claim::NeedsConfirmation);
        assert_eq!(answer_of(Some(" \t"), true), Claim::Refused);
    }

    #[test]
    fn an_unbound_shortcut_needs_confirmation_until_asked_and_is_refused_after() {
        assert_eq!(answer_of(None, false), Claim::NeedsConfirmation);
        assert_eq!(answer_of(None, true), Claim::Refused);
    }

    fn here<'a>(listed: Option<&'a str>, held: Option<&'a str>, bound: bool) -> Here<'a> {
        Here {
            listed,
            held_by_this_session: held,
            bound_by_this_session: bound,
        }
    }

    #[test]
    fn filled_keeps_a_trigger_with_text_and_drops_a_blank_or_missing_one() {
        assert_eq!(filled(Some("CTRL+l")), Some("CTRL+l"));
        assert_eq!(filled(Some("")), None);
        assert_eq!(filled(Some(" \t ")), None);
        assert_eq!(filled(None), None);
    }

    #[test]
    fn asked_with_a_trigger_held_by_this_session_opens_the_settings_from_version_two() {
        for version in 2..=3 {
            assert_eq!(
                next_step(here(None, Some("CTRL+l"), true), true, false, version),
                Step::Configure
            );
            assert_eq!(
                next_step(
                    here(Some("CTRL+l"), Some("CTRL+l"), true),
                    true,
                    true,
                    version
                ),
                Step::Configure
            );
        }
    }

    #[test]
    fn asked_with_a_trigger_held_by_this_session_binds_on_version_one() {
        assert_eq!(
            next_step(here(Some("CTRL+l"), Some("CTRL+l"), true), true, false, 1),
            Step::Bind
        );
    }

    #[test]
    fn asked_without_a_trigger_held_by_this_session_binds_even_if_the_desktop_lists_one() {
        for version in 1..=3 {
            for confirmed in [false, true] {
                assert_eq!(
                    next_step(here(Some("CTRL+l"), None, false), true, confirmed, version),
                    Step::Bind
                );
                assert_eq!(
                    next_step(here(None, None, true), true, confirmed, version),
                    Step::Bind
                );
            }
        }
    }

    #[test]
    fn asked_with_a_blank_trigger_held_by_this_session_binds() {
        for version in 1..=3 {
            assert_eq!(
                next_step(here(Some("CTRL+l"), Some("  "), true), true, true, version),
                Step::Bind
            );
            assert_eq!(
                next_step(here(None, Some(""), true), true, true, version),
                Step::Bind
            );
        }
    }

    #[test]
    fn unasked_binds_a_listed_trigger_this_session_has_not_bound() {
        for version in 1..=3 {
            for confirmed in [false, true] {
                assert_eq!(
                    next_step(here(Some("CTRL+l"), None, false), false, confirmed, version),
                    Step::Bind
                );
            }
        }
    }

    #[test]
    fn unasked_binds_a_confirmed_shortcut_this_session_has_not_bound() {
        for version in 1..=3 {
            assert_eq!(
                next_step(here(None, None, false), false, true, version),
                Step::Bind
            );
            assert_eq!(
                next_step(here(Some("  "), None, false), false, true, version),
                Step::Bind
            );
        }
    }

    #[test]
    fn unasked_with_nothing_listed_and_nothing_confirmed_waits_for_confirmation() {
        for version in 1..=3 {
            assert_eq!(
                next_step(here(None, None, false), false, false, version),
                Step::Answer(Claim::NeedsConfirmation)
            );
            assert_eq!(
                next_step(here(Some(" "), None, false), false, false, version),
                Step::Answer(Claim::NeedsConfirmation)
            );
        }
    }

    #[test]
    fn unasked_after_this_session_bound_answers_with_what_is_listed() {
        for version in 1..=3 {
            for confirmed in [false, true] {
                assert_eq!(
                    next_step(here(Some("CTRL+l"), None, true), false, confirmed, version),
                    Step::Answer(Claim::Held("CTRL+l".to_owned()))
                );
                assert_eq!(
                    next_step(here(None, None, true), false, confirmed, version),
                    Step::Answer(Claim::NeedsConfirmation)
                );
                assert_eq!(
                    next_step(
                        here(Some(""), Some("CTRL+l"), true),
                        false,
                        confirmed,
                        version
                    ),
                    Step::Answer(Claim::NeedsConfirmation)
                );
            }
        }
    }

    #[test]
    fn a_bind_that_was_answered_is_settled_by_the_answer_and_whether_it_was_asked() {
        let end = BindEnd::Answered(Some("CTRL+l".to_owned()));
        for asked in [false, true] {
            assert_eq!(
                settle(&end, Some("ALT+x"), asked),
                Claim::Held("CTRL+l".to_owned())
            );
        }
        let nothing = BindEnd::Answered(None);
        assert_eq!(
            settle(&nothing, Some("ALT+x"), false),
            Claim::NeedsConfirmation
        );
        assert_eq!(settle(&nothing, Some("ALT+x"), true), Claim::Refused);
        let blank = BindEnd::Answered(Some(" ".to_owned()));
        assert_eq!(settle(&blank, None, true), Claim::Refused);
    }

    #[test]
    fn a_cancelled_bind_is_refused_whatever_is_listed_after() {
        for asked in [false, true] {
            assert_eq!(
                settle(&BindEnd::Cancelled, Some("CTRL+l"), asked),
                Claim::Refused
            );
            assert_eq!(settle(&BindEnd::Cancelled, None, asked), Claim::Refused);
        }
    }

    #[test]
    fn an_unclear_bind_is_settled_by_what_is_listed_after_and_whether_it_was_asked() {
        for asked in [false, true] {
            assert_eq!(
                settle(&BindEnd::Unclear, Some("CTRL+l"), asked),
                Claim::Held("CTRL+l".to_owned())
            );
        }
        assert_eq!(
            settle(&BindEnd::Unclear, None, false),
            Claim::NeedsConfirmation
        );
        assert_eq!(settle(&BindEnd::Unclear, None, true), Claim::Refused);
        assert_eq!(settle(&BindEnd::Unclear, Some(" "), true), Claim::Refused);
    }

    #[test]
    fn a_bind_whose_dialog_is_still_open_never_refuses() {
        for asked in [false, true] {
            assert_eq!(
                settle(&BindEnd::DialogStillOpen, Some("CTRL+l"), asked),
                Claim::Held("CTRL+l".to_owned())
            );
            assert_eq!(
                settle(&BindEnd::DialogStillOpen, None, asked),
                Claim::NeedsConfirmation
            );
        }
    }

    #[test]
    fn a_held_claim_confirms_whatever_was_confirmed_before() {
        let held = Claim::Held("CTRL+l".to_owned());
        assert!(still_confirmed(false, &held));
        assert!(still_confirmed(true, &held));
    }

    #[test]
    fn a_refused_or_off_claim_withdraws_the_confirmation() {
        for claim in [Claim::Refused, Claim::Off] {
            assert!(!still_confirmed(true, &claim));
            assert!(!still_confirmed(false, &claim));
        }
    }

    #[test]
    fn a_portal_not_up_yet_or_an_unsettled_claim_keeps_the_confirmation_as_it_was() {
        for claim in [Claim::NeedsConfirmation, Claim::Taken, Claim::Unsupported] {
            assert!(still_confirmed(true, &claim));
            assert!(!still_confirmed(false, &claim));
        }
    }

    #[test]
    fn the_first_claim_sends_a_hold_order_and_waits_for_confirmation() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        let claim = keeper.claim("CTRL+l", false, None, || "Open settings".to_owned());
        assert_eq!(claim, Claim::NeedsConfirmation);
        let order = inbox.try_recv().expect("a hold order");
        assert_eq!(
            held_order(order),
            (
                "CTRL+l".to_owned(),
                "Open settings".to_owned(),
                false,
                false
            )
        );
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn the_same_trigger_unasked_sends_nothing_and_returns_the_settled_answer() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        assert_eq!(keeper.settled(), Some(Claim::Held("CTRL+l".to_owned())));
        let mut called = false;
        let claim = keeper.claim("CTRL+l", false, None, || {
            called = true;
            String::new()
        });
        assert_eq!(claim, Claim::Held("CTRL+l".to_owned()));
        assert!(!called);
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn the_same_trigger_unasked_before_any_answer_still_needs_confirmation() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        assert_eq!(
            keeper.claim("CTRL+l", false, None, String::new),
            Claim::NeedsConfirmation
        );
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn asking_with_the_same_trigger_sends_an_asked_hold_and_keeps_the_previous_held() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        keeper.settled();
        let claim = keeper.claim("CTRL+l", true, None, || "Open settings".to_owned());
        assert_eq!(claim, Claim::Held("CTRL+l".to_owned()));
        let (trigger, _, asked, _) = held_order(inbox.try_recv().expect("an asked order"));
        assert_eq!(trigger, "CTRL+l");
        assert!(asked);
    }

    #[test]
    fn a_different_trigger_sends_a_hold_and_forgets_the_last_answer() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        keeper.settled();
        let claim = keeper.claim("ALT+l", false, None, String::new);
        assert_eq!(claim, Claim::NeedsConfirmation);
        let (trigger, _, asked, _) = held_order(inbox.try_recv().expect("a new order"));
        assert_eq!(trigger, "ALT+l");
        assert!(!asked);
        assert_eq!(
            keeper.claim("ALT+l", false, None, String::new),
            Claim::NeedsConfirmation
        );
    }

    #[test]
    fn an_answer_for_a_stale_trigger_is_dropped() {
        let (mut keeper, _inbox, answer, _press) = keeper();
        keeper.claim("ALT+l", false, None, String::new);
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        assert_eq!(keeper.settled(), None);
        assert_eq!(
            keeper.claim("ALT+l", false, None, String::new),
            Claim::NeedsConfirmation
        );
    }

    #[test]
    fn settled_skips_stale_answers_and_returns_the_current_one() {
        let (mut keeper, _inbox, answer, _press) = keeper();
        keeper.claim("ALT+l", false, None, String::new);
        answer.send(("CTRL+l".to_owned(), Claim::Refused)).unwrap();
        answer.send(("ALT+l".to_owned(), Claim::Taken)).unwrap();
        assert_eq!(keeper.settled(), Some(Claim::Taken));
    }

    #[test]
    fn settled_has_nothing_when_nothing_was_heard() {
        let (mut keeper, _inbox, _answer, _press) = keeper();
        keeper.claim("ALT+l", false, None, String::new);
        assert_eq!(keeper.settled(), None);
    }

    #[test]
    fn releasing_sends_one_release_order_and_a_second_sends_nothing() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the hold order");
        keeper.release();
        assert!(matches!(inbox.try_recv(), Ok(Order::Release)));
        keeper.release();
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn releasing_without_a_claim_sends_nothing() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        keeper.release();
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn after_releasing_presses_are_not_reported_and_answers_are_dropped() {
        let (mut keeper, _inbox, answer, press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        keeper.release();
        press.send(()).unwrap();
        assert!(!keeper.pressed());
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        assert_eq!(keeper.settled(), None);
    }

    #[test]
    fn several_presses_are_reported_once() {
        let (mut keeper, _inbox, _answer, press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        press.send(()).unwrap();
        press.send(()).unwrap();
        press.send(()).unwrap();
        assert!(keeper.pressed());
        assert!(!keeper.pressed());
    }

    #[test]
    fn presses_before_any_claim_are_not_reported() {
        let (keeper, _inbox, _answer, press) = keeper();
        press.send(()).unwrap();
        assert!(!keeper.pressed());
    }

    #[test]
    fn a_closed_order_channel_makes_the_claim_unsupported() {
        let (mut keeper, inbox, _answer, _press) = keeper();
        drop(inbox);
        assert_eq!(
            keeper.claim("CTRL+l", false, None, String::new),
            Claim::Unsupported
        );
        assert_eq!(
            keeper.claim("CTRL+l", false, None, String::new),
            Claim::Unsupported
        );
    }

    #[test]
    fn a_held_trigger_is_asked_for_again_whether_or_not_a_session_is_open() {
        let again = Redo::Again("CTRL+l".to_owned());
        assert_eq!(after_return(Some("CTRL+l"), true), again);
        assert_eq!(after_return(Some("CTRL+l"), false), again);
    }

    #[test]
    fn nothing_held_with_a_session_open_only_forgets_the_dead_session() {
        assert_eq!(after_return(None, true), Redo::Forget);
    }

    #[test]
    fn nothing_held_and_no_session_does_nothing_after_a_return() {
        assert_eq!(after_return(None, false), Redo::Nothing);
    }

    fn settled_held(
        keeper: &mut Keeper,
        inbox: &mut UnboundedReceiver<Order>,
        answer: &Sender<AnswerForTrigger>,
    ) {
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        assert_eq!(keeper.settled(), Some(Claim::Held("CTRL+l".to_owned())));
    }

    #[test]
    fn a_needs_confirmation_after_a_held_for_the_same_trigger_replaces_it() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_held(&mut keeper, &mut inbox, &answer);
        answer
            .send(("CTRL+l".to_owned(), Claim::NeedsConfirmation))
            .unwrap();
        assert_eq!(keeper.settled(), Some(Claim::NeedsConfirmation));
        assert_eq!(
            keeper.claim("CTRL+l", false, None, String::new),
            Claim::NeedsConfirmation
        );
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn asking_after_a_return_lost_the_binding_sends_an_asked_hold_and_needs_confirmation() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_held(&mut keeper, &mut inbox, &answer);
        answer
            .send(("CTRL+l".to_owned(), Claim::NeedsConfirmation))
            .unwrap();
        keeper.settled();
        let claim = keeper.claim("CTRL+l", true, None, || "Open settings".to_owned());
        assert_eq!(claim, Claim::NeedsConfirmation);
        let (trigger, _, asked, _) = held_order(inbox.try_recv().expect("an asked order"));
        assert_eq!(trigger, "CTRL+l");
        assert!(asked);
    }

    #[test]
    fn a_held_after_a_needs_confirmation_makes_the_unasked_claim_held_again() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_held(&mut keeper, &mut inbox, &answer);
        answer
            .send(("CTRL+l".to_owned(), Claim::NeedsConfirmation))
            .unwrap();
        keeper.settled();
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        assert_eq!(keeper.settled(), Some(Claim::Held("CTRL+l".to_owned())));
        assert_eq!(
            keeper.claim("CTRL+l", false, None, String::new),
            Claim::Held("CTRL+l".to_owned())
        );
        assert!(inbox.try_recv().is_err());
    }

    fn confirmed_of(order: Order) -> bool {
        held_order(order).3
    }

    #[test]
    fn a_hold_order_is_confirmed_only_when_the_desktop_held_something_before() {
        for asked in [false, true] {
            for (before, expected) in [(Some("CTRL+l"), true), (None, false)] {
                let (mut keeper, mut inbox, _answer, _press) = keeper();
                keeper.claim("CTRL+l", asked, before, String::new);
                assert_eq!(confirmed_of(inbox.try_recv().expect("an order")), expected);
            }
        }
    }

    #[test]
    fn a_new_trigger_unasked_with_a_held_before_is_held_meanwhile() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        let claim = keeper.claim("CTRL+l", false, Some("CTRL+k"), String::new);
        assert_eq!(claim, Claim::Held("CTRL+k".to_owned()));
        assert!(inbox.try_recv().is_ok());
    }

    #[test]
    fn a_new_trigger_unasked_without_a_held_before_needs_confirmation_meanwhile() {
        let (mut keeper, _inbox, _answer, _press) = keeper();
        assert_eq!(
            keeper.claim("CTRL+l", false, None, String::new),
            Claim::NeedsConfirmation
        );
    }

    #[test]
    fn a_new_trigger_asked_never_uses_the_held_before_meanwhile() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        let claim = keeper.claim("CTRL+l", true, Some("CTRL+k"), String::new);
        assert_eq!(claim, Claim::NeedsConfirmation);
        let (_, _, asked, confirmed) = held_order(inbox.try_recv().expect("an order"));
        assert!(asked);
        assert!(confirmed);
    }

    #[test]
    fn the_same_trigger_unasked_before_any_answer_is_held_before_when_given() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        assert_eq!(
            keeper.claim("CTRL+l", false, Some("CTRL+k"), String::new),
            Claim::Held("CTRL+k".to_owned())
        );
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn the_same_trigger_asked_before_any_answer_ignores_the_held_before() {
        let (mut keeper, mut inbox, _answer, _press) = keeper();
        keeper.claim("CTRL+l", false, None, String::new);
        inbox.try_recv().expect("the first order");
        assert_eq!(
            keeper.claim("CTRL+l", true, Some("CTRL+k"), String::new),
            Claim::NeedsConfirmation
        );
        assert!(confirmed_of(inbox.try_recv().expect("an asked order")));
    }

    #[test]
    fn the_same_trigger_asked_after_a_needs_confirmation_does_not_use_the_held_before() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_held(&mut keeper, &mut inbox, &answer);
        answer
            .send(("CTRL+l".to_owned(), Claim::NeedsConfirmation))
            .unwrap();
        keeper.settled();
        assert_eq!(
            keeper.claim("CTRL+l", true, Some("CTRL+k"), String::new),
            Claim::NeedsConfirmation
        );
    }

    #[test]
    fn a_different_trigger_unasked_with_a_held_before_forgets_the_last_answer_and_guesses_it() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_held(&mut keeper, &mut inbox, &answer);
        assert_eq!(
            keeper.claim("ALT+l", false, Some("ALT+l"), String::new),
            Claim::Held("ALT+l".to_owned())
        );
        assert_eq!(
            keeper.claim("ALT+l", false, None, String::new),
            Claim::NeedsConfirmation
        );
    }

    fn every_end() -> Vec<BindEnd> {
        vec![
            BindEnd::Answered(Some(String::new())),
            BindEnd::Answered(Some("  ".to_owned())),
            BindEnd::Answered(Some("CTRL+l".to_owned())),
            BindEnd::Answered(None),
            BindEnd::Cancelled,
            BindEnd::Unclear,
            BindEnd::DialogStillOpen,
        ]
    }

    #[test]
    fn asked_again_and_bound_with_no_key_opens_the_settings_from_version_two() {
        for version in [2, 3] {
            for bound in [String::new(), "  ".to_owned()] {
                assert!(
                    opens_the_settings(&BindEnd::Answered(Some(bound.clone())), true, version),
                    "{bound:?} v{version}"
                );
            }
        }
    }

    #[test]
    fn the_settings_do_not_open_on_version_one_nor_when_not_asked() {
        for bound in [String::new(), "  ".to_owned()] {
            let end = BindEnd::Answered(Some(bound));
            assert!(!opens_the_settings(&end, true, 1));
            assert!(!opens_the_settings(&end, false, 1));
            assert!(!opens_the_settings(&end, false, 2));
            assert!(!opens_the_settings(&end, false, 3));
        }
    }

    #[test]
    fn the_settings_never_open_for_an_end_other_than_a_blank_answer() {
        let others = [
            BindEnd::Answered(Some("CTRL+l".to_owned())),
            BindEnd::Answered(None),
            BindEnd::Cancelled,
            BindEnd::Unclear,
            BindEnd::DialogStillOpen,
        ];
        for end in others {
            for asked in [false, true] {
                for version in [1, 2, 3] {
                    assert!(
                        !opens_the_settings(&end, asked, version),
                        "{end:?} asked={asked} v{version}"
                    );
                }
            }
        }
    }

    #[test]
    fn after_bind_is_none_only_when_the_settings_open() {
        for end in every_end() {
            for asked in [false, true] {
                for version in [1, 2, 3] {
                    let after = after_bind(&end, Some("ALT+x"), asked, version);
                    if opens_the_settings(&end, asked, version) {
                        assert_eq!(after, None, "{end:?} asked={asked} v{version}");
                    } else {
                        assert_eq!(
                            after,
                            Some(settle(&end, Some("ALT+x"), asked)),
                            "{end:?} asked={asked} v{version}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn after_bind_settles_a_blank_answer_as_refused_when_the_settings_cannot_open() {
        let end = BindEnd::Answered(Some(String::new()));
        assert_eq!(after_bind(&end, None, true, 1), Some(Claim::Refused));
        assert_eq!(
            after_bind(&end, None, false, 2),
            Some(Claim::NeedsConfirmation)
        );
        assert_eq!(after_bind(&end, None, true, 2), None);
    }
}
