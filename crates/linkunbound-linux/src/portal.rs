//! The portal's own thread: a tokio runtime of one thread that the resident's Slint loop never
//! waits on. A job sends its answer down a channel of its own, which the resident's pump drains.

use std::future::Future;
use std::pin::Pin;
use std::sync::OnceLock;
use std::time::Duration;

use futures_util::StreamExt;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::sync::watch;

/// The id the portal knows tabear by: the `identifier` of the settings app.
pub const APP_ID: &str = "dev.rgdevment.linkunbound";
const PORTAL: &str = "org.freedesktop.portal.Desktop";
/// A bus that never answers must not hold the jobs behind it.
const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(5);

type Job = Box<dyn FnOnce() -> Pin<Box<dyn Future<Output = ()>>> + Send>;

/// Runs the job on the portal's thread, started on the first call; `false` if it could not start.
///
/// The thread lives as long as the process: the D-Bus connection ashpd keeps is bound to its
/// runtime. Jobs run side by side, so one that keeps listening never holds the next.
pub fn run<F, Fut>(job: F) -> bool
where
    F: FnOnce() -> Fut + Send + 'static,
    Fut: Future<Output = ()> + 'static,
{
    static JOBS: OnceLock<Option<UnboundedSender<Job>>> = OnceLock::new();
    JOBS.get_or_init(start).as_ref().is_some_and(|jobs| {
        jobs.send(Box::new(move || {
            Box::pin(job()) as Pin<Box<dyn Future<Output = ()>>>
        }))
        .is_ok()
    })
}

/// Whether the portal holds its name, and how many times it took it back.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Presence {
    pub gone: bool,
    pub returns: u64,
}

fn presence() -> &'static watch::Sender<Presence> {
    static PRESENCE: OnceLock<watch::Sender<Presence>> = OnceLock::new();
    PRESENCE.get_or_init(|| watch::channel(Presence::default()).0)
}

/// Changes when the portal lets go of its name, and again once it is back and has been told who
/// tabear is: a session asked for before that would be filed under an id the portal guessed.
#[must_use]
pub fn comings_and_goings() -> watch::Receiver<Presence> {
    presence().subscribe()
}

fn start() -> Option<UnboundedSender<Job>> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .ok()?;
    let (jobs, inbox) = unbounded_channel();
    std::thread::Builder::new()
        .name("portal".to_owned())
        .spawn(move || serve(&runtime, inbox))
        .ok()?;
    Some(jobs)
}

fn serve(runtime: &tokio::runtime::Runtime, mut inbox: UnboundedReceiver<Job>) {
    let local = tokio::task::LocalSet::new();
    local.block_on(runtime, async move {
        let mut registered = false;
        while let Some(job) = inbox.recv().await {
            if !registered {
                registered = true;
                register().await;
                tokio::task::spawn_local(register_again_when_the_portal_returns());
            }
            tokio::task::spawn_local(job());
        }
    });
}

/// Tells the portal who we are before the first call. Where the registry is missing (before
/// 1.18) the portal guesses the id from the systemd scope, so a refusal is not an error.
async fn register() {
    if let Ok(id) = ashpd::AppID::try_from(APP_ID) {
        let _ = tokio::time::timeout(ASKING_GIVES_UP_AFTER, ashpd::register_host_app(id)).await;
    }
}

/// A portal that restarts forgets every registration, so each new owner of its name hears it again.
async fn register_again_when_the_portal_returns() {
    let Ok(Ok(bus)) =
        tokio::time::timeout(ASKING_GIVES_UP_AFTER, zbus::Connection::session()).await
    else {
        return;
    };
    let Ok(dbus) = zbus::fdo::DBusProxy::new(&bus).await else {
        return;
    };
    let Ok(mut owners) = dbus
        .receive_name_owner_changed_with_args(&[(0, PORTAL)])
        .await
    else {
        return;
    };
    while let Some(change) = owners.next().await {
        let Ok(args) = change.args() else {
            continue;
        };
        if args.new_owner().is_none() {
            presence().send_modify(|now| now.gone = true);
            continue;
        }
        register().await;
        presence().send_modify(|now| {
            now.gone = false;
            now.returns = now.returns.wrapping_add(1);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc::channel;

    const WAIT: Duration = Duration::from_secs(30);

    #[test]
    fn a_job_answers_through_its_own_channel_whether_or_not_a_portal_is_there() {
        let (answer, answers) = channel();
        assert!(run(move || async move {
            let _ = answer.send(std::thread::current().name().map(str::to_owned));
        }));
        assert_eq!(answers.recv_timeout(WAIT), Ok(Some("portal".to_owned())));
    }

    #[test]
    fn a_job_that_keeps_waiting_does_not_hold_the_next() {
        assert!(run(std::future::pending::<()>));
        let (answer, answers) = channel();
        assert!(run(move || async move {
            let _ = answer.send(7);
        }));
        assert_eq!(answers.recv_timeout(WAIT), Ok(7));
    }

    #[test]
    fn the_id_is_one_the_portal_accepts() {
        assert!(ashpd::AppID::try_from(APP_ID).is_ok());
    }

    #[test]
    fn a_fresh_receiver_has_no_pending_change_and_sees_the_portal_there() {
        let presence = comings_and_goings();
        assert!(matches!(presence.has_changed(), Ok(false)));
        assert!(!presence.borrow().gone);
    }
}
