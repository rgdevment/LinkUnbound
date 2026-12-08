//! The global shortcut on Wayland, through the GlobalShortcuts portal on the portal's thread.

use std::cell::{Cell, RefCell};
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

use crate::{portal, settings_notice};

mod reconnect;
mod trigger;
use reconnect::{
    LeftBehind, Redo, after_return, close_left_behind, closed_through_the_portal, reconnected,
    vouched, while_gone,
};
pub use trigger::{shown_trigger, xdg_trigger};

pub const ID: &str = "open-settings";
const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(5);
const ANSWER_GIVES_UP_AFTER: Duration = Duration::from_secs(120);
const CONFIGURES_FROM_VERSION: u32 = 2;

/// Where newer portals hand the token of the press that activated the shortcut.
const ACTIVATION_TOKEN_KEY: &str = "activation_token";

fn token_in(options: &HashMap<String, OwnedVariant>) -> Option<String> {
    let value = options.get(ACTIVATION_TOKEN_KEY)?.try_clone().ok()?;
    String::try_from(value)
        .ok()
        .filter(|token| !token.trim().is_empty())
}

/// `false` once the resident stopped listening.
async fn pass_on(options: &HashMap<String, OwnedVariant>, press: &Sender<()>) -> bool {
    let token = token_in(options);
    let notice_needed = settings_notice::needed(token.is_some()).await;
    if let Some(token) = token {
        crate::settings_app::keep_for_settings(token);
    }
    let passed = press.send(()).is_ok();
    if passed && notice_needed {
        settings_notice::tell(press.clone());
    }
    passed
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
        Claim::NeedsConfirmation | Claim::Taken | Claim::Unsupported | Claim::Lost => before,
    }
}

fn ours(shortcuts: &[Shortcut]) -> Option<String> {
    shortcuts
        .iter()
        .find(|shortcut| shortcut.id() == ID)
        .map(|shortcut| shown_trigger(shortcut.trigger_description()))
}

enum Order {
    Hold {
        trigger: String,
        description: String,
        asked: bool,
        confirmed: bool,
    },
    Release,
    Gone,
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
            Some(Claim::Lost) if same => Claim::Lost,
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
async fn follow_the_portal(orders: WeakUnboundedSender<Order>) {
    let mut presence = portal::comings_and_goings();
    while presence.changed().await.is_ok() {
        let gone = presence.borrow_and_update().gone;
        let Some(orders) = orders.upgrade() else {
            return;
        };
        if orders
            .send(if gone { Order::Gone } else { Order::Returned })
            .is_err()
        {
            return;
        }
    }
}

/// While the key is lost, a change the portal sends is not taken as held: presses go elsewhere.
struct Teller {
    answer: Sender<AnswerForTrigger>,
    lost: Rc<Cell<bool>>,
    held: Rc<Cell<bool>>,
}

impl Teller {
    fn tell(&self, trigger: String, claim: Claim) {
        self.lost.set(claim == Claim::Lost);
        self.held.set(matches!(claim, Claim::Held(_)));
        let _ = self.answer.send((trigger, claim));
    }
}

/// One order at a time: a dialog the person has open holds the orders behind it.
async fn keep(
    mut orders: UnboundedReceiver<Order>,
    again: WeakUnboundedSender<Order>,
    answer: Sender<AnswerForTrigger>,
    press: Sender<()>,
) {
    tokio::task::spawn_local(follow_the_portal(again));
    let mut keeping = Keeping::new(answer, press);
    while let Some(order) = orders.recv().await {
        match order {
            Order::Release => keeping.release().await,
            Order::Hold {
                trigger,
                description,
                asked,
                confirmed,
            } => keeping.hold(trigger, description, asked, confirmed).await,
            Order::Gone => keeping.gone(),
            Order::Returned => keeping.returned().await,
        }
    }
}

struct Keeping {
    holding: Rc<RefCell<Option<String>>>,
    teller: Teller,
    press: Sender<()>,
    open: Option<Open>,
    left_behind: Option<String>,
    /// Between the portal leaving and its return: a session opened meanwhile (a «Reconnect» that
    /// woke the portal up) lives on the portal that is coming back.
    away: bool,
    described: String,
    confirmed: bool,
}

impl Keeping {
    fn new(answer: Sender<AnswerForTrigger>, press: Sender<()>) -> Self {
        Self {
            holding: Rc::new(RefCell::new(None)),
            teller: Teller {
                answer,
                lost: Rc::new(Cell::new(false)),
                held: Rc::new(Cell::new(false)),
            },
            press,
            open: None,
            left_behind: None,
            away: false,
            described: String::new(),
            confirmed: false,
        }
    }

    async fn release(&mut self) {
        self.holding.replace(None);
        self.confirmed = false;
        if let Some(open) = self.open.take() {
            open.close().await;
        }
    }

    async fn hold(&mut self, trigger: String, description: String, asked: bool, before: bool) {
        self.holding.replace(Some(trigger.clone()));
        self.confirmed |= before;
        let left = self.close_left_behind().await;
        if asked
            && self.teller.lost.get()
            && let Some(spent) = self.open.take()
        {
            spent.close().await;
        }
        if self.open.is_none() {
            self.open = Open::start(&self.holding, &self.teller, &self.press).await;
        }
        let claim = match self.open.as_mut() {
            Some(open) => {
                open.hold(&trigger, &description, asked, self.confirmed)
                    .await
            }
            None => Claim::Unsupported,
        };
        self.described = description;
        self.settle(trigger, vouched(claim, left));
    }

    fn gone(&mut self) {
        self.away = true;
        self.forget_the_session();
        let held = self.holding.borrow().clone();
        if let Some(claim) = while_gone(held.as_deref(), self.teller.held.get()) {
            self.teller.tell(held.unwrap_or_default(), claim);
        }
    }

    async fn returned(&mut self) {
        let held = self.holding.borrow().clone();
        let redo = after_return(held.as_deref(), self.open.is_some());
        let opened_while_away = std::mem::take(&mut self.away) && self.open.is_some();
        let mut closed = false;
        if let Some(gone) = self.forget_the_session() {
            // A name handed straight to a new owner may not have dropped the session.
            closed = gone.close().await;
        }
        if let Redo::Again(trigger) = redo {
            let left = closed_through_the_portal(
                opened_while_away && closed,
                self.close_left_behind().await,
            );
            self.reopen().await;
            let claim = self.bind_again(&trigger, left).await;
            self.settle(trigger, claim);
        }
    }

    fn forget_the_session(&mut self) -> Option<Open> {
        let gone = self.open.take()?;
        self.left_behind = self.left_behind.take().or_else(|| gone.path.clone());
        Some(gone)
    }

    async fn close_left_behind(&mut self) -> LeftBehind {
        let left = close_left_behind(self.left_behind.as_deref()).await;
        if left != LeftBehind::StillThere {
            self.left_behind = None;
        }
        left
    }

    async fn reopen(&mut self) {
        for wait in reconnect::REOPENING_WAITS {
            tokio::time::sleep(wait).await;
            self.open = Open::start(&self.holding, &self.teller, &self.press).await;
            if self.open.is_some() {
                return;
            }
        }
    }

    async fn bind_again(&mut self, trigger: &str, left: LeftBehind) -> Claim {
        let Some(open) = self.open.as_mut() else {
            return reconnected(false, Claim::Lost, None, left);
        };
        let unbound = open
            .hold(trigger, &self.described, false, self.confirmed)
            .await;
        let rebound = open
            .last_bind
            .as_ref()
            .map(|(end, listed)| (end, listed.as_deref()));
        reconnected(true, unbound, rebound, left)
    }

    fn settle(&mut self, trigger: String, claim: Claim) {
        self.confirmed = still_confirmed(self.confirmed, &claim);
        self.teller.tell(trigger, claim);
    }
}

struct Open {
    portal: GlobalShortcuts,
    session: Session<GlobalShortcuts>,
    bound_by_this_session: bool,
    held_by_this_session: Option<String>,
    path: Option<String>,
    last_bind: Option<(BindEnd, Option<String>)>,
    listeners: [JoinHandle<()>; 2],
}

fn path_of(session: &Session<GlobalShortcuts>) -> Option<String> {
    use ashpd::zbus::OwnedObjectPath;
    use ashpd::zbus::wire::{LE, serialized::Context, to_bytes};
    let bytes = to_bytes(Context::new(LE, 0), session).ok()?;
    let (path, _) = bytes.deserialize::<OwnedObjectPath>().ok()?;
    Some(path.as_str().to_owned())
}

impl Open {
    async fn start(
        holding: &Rc<RefCell<Option<String>>>,
        teller: &Teller,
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
                if activation.shortcut_id() == ID && !pass_on(activation.options(), &press).await {
                    return;
                }
            }
        });
        let holding = Rc::clone(holding);
        let answer = teller.answer.clone();
        let lost = Rc::clone(&teller.lost);
        let held = Rc::clone(&teller.held);
        let following = tokio::task::spawn_local(async move {
            let mut changed = std::pin::pin!(changed);
            while let Some(change) = changed.next().await {
                let Some(bound) = ours(change.shortcuts()) else {
                    continue;
                };
                if lost.get() {
                    continue;
                }
                let Some(trigger) = holding.borrow().clone() else {
                    continue;
                };
                let claim = answer_of(Some(&bound), false);
                held.set(matches!(claim, Claim::Held(_)));
                if answer.send((trigger, claim)).is_err() {
                    return;
                }
            }
        });
        Some(Self {
            path: path_of(&session),
            portal,
            session,
            bound_by_this_session: false,
            held_by_this_session: None,
            last_bind: None,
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
        self.path = path_of(&fresh);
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
                .map(|list| ours(list.shortcuts()))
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

    async fn bind(&mut self, trigger: &str, description: &str, asked: bool) -> Claim {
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
                Ok(bound) => BindEnd::Answered(ours(bound.shortcuts())),
                Err(ashpd::Error::Response(ResponseError::Cancelled)) => BindEnd::Cancelled,
                Err(_) => BindEnd::Unclear,
            },
        };
        let listed_after = match end {
            BindEnd::Answered(_) | BindEnd::Cancelled => None,
            BindEnd::Unclear | BindEnd::DialogStillOpen => self.bound().await,
        };
        self.last_bind = Some((end.clone(), listed_after.clone()));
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

    /// Whether the portal took the close, and with it its backend's copy of the session.
    async fn close(self) -> bool {
        matches!(
            timeout(ASKING_GIVES_UP_AFTER, self.session.close()).await,
            Ok(Ok(()))
        )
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
            Order::Release | Order::Gone | Order::Returned => panic!("expected a hold order"),
        }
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

    fn settled_lost(
        keeper: &mut Keeper,
        inbox: &mut UnboundedReceiver<Order>,
        answer: &Sender<AnswerForTrigger>,
    ) {
        settled_held(keeper, inbox, answer);
        answer.send(("CTRL+l".to_owned(), Claim::Lost)).unwrap();
        assert_eq!(keeper.settled(), Some(Claim::Lost));
    }

    #[test]
    fn a_lost_key_stays_lost_unasked_and_sends_nothing() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_lost(&mut keeper, &mut inbox, &answer);
        assert_eq!(
            keeper.claim("CTRL+l", false, Some("CTRL+l"), String::new),
            Claim::Lost
        );
        assert!(inbox.try_recv().is_err());
    }

    #[test]
    fn reconnecting_a_lost_key_sends_an_asked_hold_and_stays_lost_meanwhile() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_lost(&mut keeper, &mut inbox, &answer);
        assert_eq!(
            keeper.claim("CTRL+l", true, Some("CTRL+l"), String::new),
            Claim::Lost
        );
        let (trigger, _, asked, confirmed) = held_order(inbox.try_recv().expect("an asked order"));
        assert_eq!(trigger, "CTRL+l");
        assert!(asked);
        assert!(confirmed);
    }

    #[test]
    fn a_lost_key_taken_back_is_held_again() {
        let (mut keeper, mut inbox, answer, _press) = keeper();
        settled_lost(&mut keeper, &mut inbox, &answer);
        answer
            .send(("CTRL+l".to_owned(), Claim::Held("CTRL+l".to_owned())))
            .unwrap();
        assert_eq!(keeper.settled(), Some(Claim::Held("CTRL+l".to_owned())));
    }

    #[test]
    fn a_lost_or_held_claim_keeps_the_confirmation_as_it_was_or_confirms() {
        assert!(still_confirmed(true, &Claim::Lost));
        assert!(!still_confirmed(false, &Claim::Lost));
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
