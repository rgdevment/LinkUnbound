//! What a held shortcut becomes when the portal that held it leaves and comes back.

use std::time::Duration;

use linkunbound_core::Claim;
use tokio::time::timeout;

use super::{BindEnd, settle};

/// A portal that just took its name may not serve its interfaces yet.
pub(super) const REOPENING_WAITS: [Duration; 5] = [
    Duration::ZERO,
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
];

const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(5);
const BACKENDS: &str = "org.freedesktop.impl.portal.desktop.";
const BACKEND_SESSION: &str = "org.freedesktop.impl.portal.Session";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Redo {
    Nothing,
    Forget,
    Again(String),
}

pub(super) fn after_return(holding: Option<&str>, open: bool) -> Redo {
    match holding {
        Some(trigger) => Redo::Again(trigger.to_owned()),
        None if open => Redo::Forget,
        None => Redo::Nothing,
    }
}

pub(super) fn while_gone(holding: Option<&str>, was_held: bool) -> Option<Claim> {
    (holding.is_some() && was_held).then_some(Claim::Lost)
}

/// GNOME's backend outlives the portal and sends every press to the session the portal lost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LeftBehind {
    Closed,
    NotThere,
    StillThere,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum CloseAnswer {
    Closed,
    NoSuchSession,
    Failed,
}

pub(super) fn left_behind(answers: impl IntoIterator<Item = CloseAnswer>) -> LeftBehind {
    let mut failed = false;
    for answer in answers {
        match answer {
            CloseAnswer::Closed => return LeftBehind::Closed,
            CloseAnswer::Failed => failed = true,
            CloseAnswer::NoSuchSession => {}
        }
    }
    if failed {
        LeftBehind::StillThere
    } else {
        LeftBehind::NotThere
    }
}

/// A session opened on the portal that came back and closed through it leaves its backend
/// nothing: what the backend answers about it afterwards is as good as a close of its own.
pub(super) fn closed_through_the_portal(ours: bool, left: LeftBehind) -> LeftBehind {
    match left {
        LeftBehind::NotThere if ours => LeftBehind::Closed,
        left => left,
    }
}

pub(super) fn vouched(claim: Claim, left: LeftBehind) -> Claim {
    match claim {
        Claim::Held(_) if left == LeftBehind::StillThere => Claim::Lost,
        claim => claim,
    }
}

pub(super) type Rebound<'a> = (&'a BindEnd, Option<&'a str>);

/// A key not clearly taken back is lost, never quietly held: the person sees it and reconnects.
/// GNOME ends every bind unclear and lists the key even when presses go elsewhere.
pub(super) fn reconnected(
    opened: bool,
    unbound: Claim,
    rebound: Option<Rebound<'_>>,
    left: LeftBehind,
) -> Claim {
    if !opened {
        return Claim::Lost;
    }
    let claim = match rebound {
        Some((BindEnd::Unclear | BindEnd::DialogStillOpen, _)) if left != LeftBehind::Closed => {
            Claim::Lost
        }
        Some((end, listed_after)) => match settle(end, listed_after, false) {
            Claim::NeedsConfirmation => Claim::Lost,
            claim => claim,
        },
        None => unbound,
    };
    vouched(claim, left)
}

/// The backend serves the session under the same path the portal gave it.
pub(super) async fn close_left_behind(path: Option<&str>) -> LeftBehind {
    let Some(path) = path else {
        return LeftBehind::NotThere;
    };
    match timeout(ASKING_GIVES_UP_AFTER * 2, ask_the_backends_to_close(path)).await {
        Ok(answers) => left_behind(answers),
        Err(_) => LeftBehind::StillThere,
    }
}

async fn ask_the_backends_to_close(path: &str) -> Vec<CloseAnswer> {
    let Ok(Ok(bus)) = timeout(ASKING_GIVES_UP_AFTER, zbus::Connection::session()).await else {
        return vec![CloseAnswer::Failed];
    };
    let Ok(dbus) = zbus::fdo::DBusProxy::new(&bus).await else {
        return vec![CloseAnswer::Failed];
    };
    let Ok(Ok(names)) = timeout(ASKING_GIVES_UP_AFTER, dbus.list_names()).await else {
        return vec![CloseAnswer::Failed];
    };
    let mut answers = Vec::new();
    for name in names.iter().filter(|name| name.starts_with(BACKENDS)) {
        let closing = bus.call_method(
            Some(name.as_str()),
            path,
            Some(BACKEND_SESSION),
            "Close",
            &(),
        );
        answers.push(match timeout(ASKING_GIVES_UP_AFTER, closing).await {
            Ok(Ok(_)) => CloseAnswer::Closed,
            Ok(Err(refused)) => refusal(&refused),
            Err(_) => CloseAnswer::Failed,
        });
    }
    answers
}

fn refusal(refused: &zbus::Error) -> CloseAnswer {
    use zbus::fdo::Error::{UnknownInterface, UnknownMethod, UnknownObject};
    match refused {
        zbus::Error::FDO(named)
            if matches!(
                **named,
                UnknownObject(_) | UnknownMethod(_) | UnknownInterface(_)
            ) =>
        {
            CloseAnswer::NoSuchSession
        }
        _ => CloseAnswer::Failed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held() -> Claim {
        Claim::Held("CTRL+l".to_owned())
    }

    const EVERY_LEFT: [LeftBehind; 3] = [
        LeftBehind::Closed,
        LeftBehind::NotThere,
        LeftBehind::StillThere,
    ];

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

    #[test]
    fn the_waits_start_at_once_grow_and_stay_short() {
        assert_eq!(REOPENING_WAITS[0], Duration::ZERO);
        assert!(REOPENING_WAITS.windows(2).all(|pair| pair[0] < pair[1]));
        let total: Duration = REOPENING_WAITS.iter().sum();
        assert!(total <= Duration::from_secs(10), "{total:?}");
    }

    #[test]
    fn a_held_key_is_lost_while_the_portal_is_gone() {
        assert_eq!(while_gone(Some("CTRL+l"), true), Some(Claim::Lost));
    }

    #[test]
    fn a_key_not_held_or_nothing_wanted_says_nothing_while_the_portal_is_gone() {
        assert_eq!(while_gone(Some("CTRL+l"), false), None);
        assert_eq!(while_gone(None, true), None);
        assert_eq!(while_gone(None, false), None);
    }

    #[test]
    fn a_backend_that_does_not_know_the_session_has_nothing_to_close() {
        use zbus::fdo::Error;
        for unknown in [
            Error::UnknownObject("gone".to_owned()),
            Error::UnknownMethod("gone".to_owned()),
            Error::UnknownInterface("gone".to_owned()),
        ] {
            assert_eq!(refusal(&unknown.into()), CloseAnswer::NoSuchSession);
        }
    }

    #[test]
    fn any_other_refusal_leaves_the_session_in_doubt() {
        use zbus::fdo::Error;
        for other in [
            Error::AccessDenied("no".to_owned()),
            Error::NoReply("late".to_owned()),
        ] {
            assert_eq!(refusal(&other.into()), CloseAnswer::Failed);
        }
        assert_eq!(refusal(&zbus::Error::InvalidReply), CloseAnswer::Failed);
    }

    #[test]
    fn one_backend_closing_the_session_is_enough() {
        use CloseAnswer::{Closed, Failed, NoSuchSession};
        assert_eq!(left_behind([Closed]), LeftBehind::Closed);
        assert_eq!(left_behind([Failed, Closed]), LeftBehind::Closed);
        assert_eq!(left_behind([NoSuchSession, Closed]), LeftBehind::Closed);
    }

    #[test]
    fn no_backend_with_the_session_or_none_at_all_leaves_nothing_behind() {
        assert_eq!(left_behind([]), LeftBehind::NotThere);
        assert_eq!(
            left_behind([CloseAnswer::NoSuchSession, CloseAnswer::NoSuchSession]),
            LeftBehind::NotThere
        );
    }

    #[test]
    fn a_backend_that_would_not_close_it_may_still_hold_it() {
        assert_eq!(left_behind([CloseAnswer::Failed]), LeftBehind::StillThere);
        assert_eq!(
            left_behind([CloseAnswer::NoSuchSession, CloseAnswer::Failed]),
            LeftBehind::StillThere
        );
    }

    #[test]
    fn a_held_key_is_lost_while_a_backend_still_holds_the_old_session() {
        assert_eq!(vouched(held(), LeftBehind::StillThere), Claim::Lost);
        assert_eq!(vouched(held(), LeftBehind::Closed), held());
        assert_eq!(vouched(held(), LeftBehind::NotThere), held());
    }

    #[test]
    fn what_is_not_held_is_vouched_as_it_was() {
        for claim in [
            Claim::NeedsConfirmation,
            Claim::Refused,
            Claim::Lost,
            Claim::Unsupported,
        ] {
            for left in EVERY_LEFT {
                assert_eq!(vouched(claim.clone(), left), claim, "{left:?}");
            }
        }
    }

    #[test]
    fn a_portal_that_never_opened_a_session_again_loses_the_key() {
        for left in EVERY_LEFT {
            assert_eq!(reconnected(false, held(), None, left), Claim::Lost);
        }
    }

    #[test]
    fn a_rebind_answered_with_the_key_holds_it_unless_the_old_session_is_still_there() {
        let end = BindEnd::Answered(Some("CTRL+l".to_owned()));
        let waiting = Claim::NeedsConfirmation;
        let rebound = Some((&end, None));
        assert_eq!(
            reconnected(true, waiting.clone(), rebound, LeftBehind::Closed),
            held()
        );
        assert_eq!(
            reconnected(true, waiting.clone(), rebound, LeftBehind::NotThere),
            held()
        );
        assert_eq!(
            reconnected(true, waiting, rebound, LeftBehind::StillThere),
            Claim::Lost
        );
    }

    #[test]
    fn an_unclear_rebind_holds_what_is_listed_after_and_loses_the_key_otherwise() {
        let end = BindEnd::Unclear;
        let waiting = Claim::NeedsConfirmation;
        let listed = Some((&end, Some("CTRL+l")));
        assert_eq!(
            reconnected(true, waiting.clone(), listed, LeftBehind::Closed),
            held()
        );
        assert_eq!(
            reconnected(true, waiting.clone(), listed, LeftBehind::StillThere),
            Claim::Lost
        );
        assert_eq!(
            reconnected(true, waiting, Some((&end, None)), LeftBehind::Closed),
            Claim::Lost
        );
    }

    #[test]
    fn an_unclear_rebind_is_held_only_once_the_old_session_was_closed() {
        let end = BindEnd::Unclear;
        let listed = Some((&end, Some("CTRL+l")));
        assert_eq!(
            reconnected(true, Claim::NeedsConfirmation, listed, LeftBehind::NotThere),
            Claim::Lost
        );
        let open = BindEnd::DialogStillOpen;
        assert_eq!(
            reconnected(
                true,
                Claim::NeedsConfirmation,
                Some((&open, Some("CTRL+l"))),
                LeftBehind::Closed
            ),
            held()
        );
    }

    #[test]
    fn a_rebind_that_wants_a_dialog_or_got_no_key_is_lost_not_waiting() {
        for end in [
            BindEnd::DialogStillOpen,
            BindEnd::Answered(None),
            BindEnd::Answered(Some("  ".to_owned())),
        ] {
            let rebound = Some((&end, None));
            assert_eq!(
                reconnected(
                    true,
                    Claim::NeedsConfirmation,
                    rebound,
                    LeftBehind::NotThere
                ),
                Claim::Lost,
                "{end:?}"
            );
        }
    }

    #[test]
    fn a_rebind_the_person_cancelled_is_refused() {
        let rebound = Some((&BindEnd::Cancelled, Some("CTRL+l")));
        assert_eq!(
            reconnected(true, held(), rebound, LeftBehind::Closed),
            Claim::Refused
        );
    }

    #[test]
    fn a_shortcut_not_bound_again_keeps_its_answer_unless_the_old_session_holds_the_key() {
        assert_eq!(
            reconnected(true, Claim::NeedsConfirmation, None, LeftBehind::NotThere),
            Claim::NeedsConfirmation
        );
        assert_eq!(
            reconnected(true, held(), None, LeftBehind::StillThere),
            Claim::Lost
        );
    }

    #[test]
    fn a_session_closed_through_the_portal_that_the_backend_no_longer_has_counts_as_closed() {
        assert_eq!(
            closed_through_the_portal(true, LeftBehind::NotThere),
            LeftBehind::Closed
        );
        assert_eq!(
            closed_through_the_portal(false, LeftBehind::NotThere),
            LeftBehind::NotThere
        );
    }

    #[test]
    fn closing_through_the_portal_never_changes_a_session_still_there_or_closed() {
        for ours in [true, false] {
            assert_eq!(
                closed_through_the_portal(ours, LeftBehind::StillThere),
                LeftBehind::StillThere
            );
            assert_eq!(
                closed_through_the_portal(ours, LeftBehind::Closed),
                LeftBehind::Closed
            );
        }
    }

    #[test]
    fn a_gnome_rebind_after_a_portal_restart_holds_the_key_only_when_we_closed_the_old_session() {
        let end = BindEnd::Unclear;
        let listed = Some((&end, Some("CTRL+l")));
        let left = closed_through_the_portal(true, LeftBehind::NotThere);
        assert_eq!(reconnected(true, held(), listed, left), held());
        let left = closed_through_the_portal(false, LeftBehind::NotThere);
        assert_eq!(reconnected(true, held(), listed, left), Claim::Lost);
        let left = closed_through_the_portal(true, LeftBehind::StillThere);
        assert_eq!(reconnected(true, held(), listed, left), Claim::Lost);
    }
}
