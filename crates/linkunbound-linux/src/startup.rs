//! The Background portal once the host registry took tabear, else the XDG autostart file by hand.

use std::ffi::{OsStr, OsString};
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use ashpd::PortalError;
use ashpd::desktop::background::{BackgroundProxy, BackgroundRequestOptions};
use linkunbound_core::{HUSHED, RESIDENT};
use tokio::time::timeout;

use crate::portal::{self, APP_ID};

const ASKING_GIVES_UP_AFTER: Duration = Duration::from_secs(5);
const ANSWER_GIVES_UP_AFTER: Duration = Duration::from_secs(120);
const TURNING_OFF_GIVES_UP_AFTER: Duration = Duration::from_secs(5);

pub fn set(enabled: bool) -> Result<(), String> {
    set_on(&ThisSession, enabled)
}

trait Host {
    fn path(&self) -> Option<OsString>;
    fn autostart_dir(&self) -> Option<PathBuf>;
    fn ask(&self, enabled: bool) -> Answer;
}

struct ThisSession;

impl Host for ThisSession {
    fn path(&self) -> Option<OsString> {
        std::env::var_os("PATH")
    }

    fn autostart_dir(&self) -> Option<PathBuf> {
        autostart_dir()
    }

    fn ask(&self, enabled: bool) -> Answer {
        ask_the_portal(enabled)
    }
}

fn set_on(host: &impl Host, enabled: bool) -> Result<(), String> {
    if enabled && resident_on(host.path().as_deref()).is_none() {
        return Err("noResident".to_owned());
    }
    let dir = host
        .autostart_dir()
        .ok_or_else(|| "internal: no home folder".to_owned())?;
    match next_step(enabled, host.ask(enabled)) {
        Step::Done => Ok(()),
        Step::Refuse(why) => Err(why.to_owned()),
        Step::Write => write_entry(&dir),
        Step::Remove => remove_entry(&dir),
    }
}

pub fn is_on() -> bool {
    autostart_dir().is_some_and(|dir| is_on_in(&dir))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Answer {
    Unregistered,
    Said { autostart: bool },
    Declined,
    Silent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Step {
    Done,
    Write,
    Remove,
    Refuse(&'static str),
}

/// Once the portal was asked its answer stands: a late «no» must not find the file already there.
fn next_step(enabled: bool, answer: Answer) -> Step {
    if !enabled {
        return Step::Remove;
    }
    match answer {
        Answer::Unregistered => Step::Write,
        Answer::Said { autostart: true } => Step::Done,
        Answer::Said { autostart: false } | Answer::Declined => Step::Refuse("startupDeclined"),
        Answer::Silent => Step::Refuse("startupNoAnswer"),
    }
}

fn ask_the_portal(enabled: bool) -> Answer {
    let (answer, answers) = mpsc::channel();
    let started = portal::run(move || async move {
        let _ = answer.send(ask(enabled).await);
    });
    if !started {
        return Answer::Unregistered;
    }
    answers
        .recv_timeout(answer_within(enabled) + 4 * ASKING_GIVES_UP_AFTER)
        .unwrap_or(Answer::Silent)
}

fn answer_within(enabled: bool) -> Duration {
    if enabled {
        ANSWER_GIVES_UP_AFTER
    } else {
        TURNING_OFF_GIVES_UP_AFTER
    }
}

/// A connection of its own: the shared one was registered at start, and that result kept nowhere.
async fn ask(enabled: bool) -> Answer {
    let Ok(Ok(bus)) = timeout(ASKING_GIVES_UP_AFTER, ashpd::zbus::Connection::session()).await
    else {
        return Answer::Unregistered;
    };
    let Ok(id) = ashpd::AppID::try_from(APP_ID) else {
        return Answer::Unregistered;
    };
    let registered = timeout(
        ASKING_GIVES_UP_AFTER,
        ashpd::register_host_app_with_connection(bus.clone(), id),
    )
    .await;
    if !matches!(registered, Ok(Ok(()))) {
        return Answer::Unregistered;
    }
    let Ok(Ok(background)) =
        timeout(ASKING_GIVES_UP_AFTER, BackgroundProxy::with_connection(bus)).await
    else {
        return Answer::Unregistered;
    };
    let options = BackgroundRequestOptions::default()
        .set_auto_start(enabled)
        .set_command([RESIDENT, HUSHED]);
    match timeout(
        answer_within(enabled),
        background.request_background(None, options),
    )
    .await
    {
        Err(_) => Answer::Silent,
        Ok(Err(
            ashpd::Error::Response(_)
            | ashpd::Error::Portal(PortalError::NotAllowed(_) | PortalError::Cancelled(_)),
        )) => Answer::Declined,
        Ok(Err(_)) => Answer::Unregistered,
        Ok(Ok(request)) => match request.response() {
            Ok(granted) => Answer::Said {
                autostart: granted.auto_start(),
            },
            Err(_) => Answer::Declined,
        },
    }
}

fn resident_on(path: Option<&OsStr>) -> Option<PathBuf> {
    std::env::split_paths(path?)
        .filter(|dir| dir.is_absolute())
        .map(|dir| dir.join(RESIDENT))
        .find(|candidate| {
            candidate
                .metadata()
                .is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
        })
}

fn autostart_dir() -> Option<PathBuf> {
    autostart_dir_from(
        std::env::var_os("XDG_CONFIG_HOME").as_deref(),
        std::env::var_os("HOME").as_deref(),
    )
}

fn autostart_dir_from(config_home: Option<&OsStr>, home: Option<&OsStr>) -> Option<PathBuf> {
    let config = config_home
        .map(Path::new)
        .filter(|dir| dir.is_absolute())
        .map(Path::to_path_buf)
        .or_else(|| {
            home.map(Path::new)
                .filter(|dir| dir.is_absolute())
                .map(|home| home.join(".config"))
        })?;
    Some(config.join("autostart"))
}

fn entry_in(dir: &Path) -> PathBuf {
    dir.join(format!("{APP_ID}.desktop"))
}

fn is_on_in(dir: &Path) -> bool {
    std::fs::read_to_string(entry_in(dir)).is_ok_and(|text| starts_the_session(&text))
}

fn starts_the_session(text: &str) -> bool {
    let mut in_entry = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_entry = line == "[Desktop Entry]";
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| in_entry) else {
            continue;
        };
        let off = match key.trim() {
            "Hidden" => value.trim() == "true",
            "X-GNOME-Autostart-enabled" => value.trim() == "false",
            _ => false,
        };
        if off {
            return false;
        }
    }
    true
}

fn entry_text() -> String {
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=tabear\n\
         Exec={RESIDENT} {HUSHED}\n\
         Terminal=false\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

fn write_entry(dir: &Path) -> Result<(), String> {
    let failed = |error: std::io::Error| format!("internal: {error}");
    std::fs::create_dir_all(dir).map_err(failed)?;
    let partial = dir.join(format!(".{APP_ID}.desktop.partial"));
    std::fs::write(&partial, entry_text()).map_err(failed)?;
    std::fs::rename(&partial, entry_in(dir)).map_err(|error| {
        let _ = std::fs::remove_file(&partial);
        failed(error)
    })
}

fn remove_entry(dir: &Path) -> Result<(), String> {
    match std::fs::remove_file(entry_in(dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("internal: {error}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Folder {
        dir: PathBuf,
    }

    impl Folder {
        fn new(tag: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("lub-startup-{}-{tag}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            Self { dir }
        }

        fn made(tag: &str) -> Self {
            let folder = Self::new(tag);
            std::fs::create_dir_all(&folder.dir).expect("a folder");
            folder
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    fn os(text: &str) -> Option<&OsStr> {
        Some(OsStr::new(text))
    }

    fn program_in(dir: &Path, mode: u32) {
        let file = dir.join(RESIDENT);
        std::fs::write(&file, "#!/bin/sh\n").expect("a program");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(mode))
            .expect("permissions");
    }

    const ANSWERS: [Answer; 4] = [
        Answer::Unregistered,
        Answer::Said { autostart: true },
        Answer::Said { autostart: false },
        Answer::Silent,
    ];

    #[test]
    fn turning_it_off_always_removes_the_file_whatever_the_portal_said() {
        for answer in ANSWERS.into_iter().chain([Answer::Declined]) {
            assert_eq!(next_step(false, answer), Step::Remove);
        }
    }

    #[test]
    fn an_unregistered_host_gets_the_file_written() {
        assert_eq!(next_step(true, Answer::Unregistered), Step::Write);
    }

    #[test]
    fn a_portal_that_granted_autostart_leaves_nothing_to_do() {
        assert_eq!(
            next_step(true, Answer::Said { autostart: true }),
            Step::Done
        );
    }

    #[test]
    fn a_portal_that_refused_autostart_or_declined_refuses_the_request() {
        assert_eq!(
            next_step(true, Answer::Said { autostart: false }),
            Step::Refuse("startupDeclined")
        );
        assert_eq!(
            next_step(true, Answer::Declined),
            Step::Refuse("startupDeclined")
        );
    }

    #[test]
    fn a_silent_portal_refuses_with_no_answer() {
        assert_eq!(
            next_step(true, Answer::Silent),
            Step::Refuse("startupNoAnswer")
        );
    }

    #[test]
    fn an_absolute_config_home_wins_over_home() {
        assert_eq!(
            autostart_dir_from(os("/cfg"), os("/home/me")),
            Some(PathBuf::from("/cfg/autostart"))
        );
    }

    #[test]
    fn a_relative_or_empty_config_home_falls_back_to_home() {
        let expected = Some(PathBuf::from("/home/me/.config/autostart"));
        assert_eq!(autostart_dir_from(os("cfg"), os("/home/me")), expected);
        assert_eq!(autostart_dir_from(os(""), os("/home/me")), expected);
        assert_eq!(autostart_dir_from(None, os("/home/me")), expected);
    }

    #[test]
    fn without_an_absolute_home_there_is_no_autostart_folder() {
        assert_eq!(autostart_dir_from(None, os("home/me")), None);
        assert_eq!(autostart_dir_from(os("cfg"), os("home/me")), None);
        assert_eq!(autostart_dir_from(None, None), None);
    }

    #[test]
    fn our_own_entry_starts_the_session() {
        assert!(starts_the_session(&entry_text()));
    }

    #[test]
    fn a_hidden_entry_does_not_start_the_session() {
        assert!(!starts_the_session("[Desktop Entry]\nHidden=true\n"));
    }

    #[test]
    fn a_disabled_gnome_entry_does_not_start_the_session() {
        assert!(!starts_the_session(
            "[Desktop Entry]\nX-GNOME-Autostart-enabled=false\n"
        ));
    }

    #[test]
    fn switches_in_another_group_do_not_count() {
        let text = "[Desktop Entry]\nType=Application\n\n[Desktop Action x]\nHidden=true\nX-GNOME-Autostart-enabled=false\n";
        assert!(starts_the_session(text));
    }

    #[test]
    fn a_portal_style_entry_starts_the_session() {
        let text = "[Desktop Entry]\nType=Application\nExec=linkunbound-shell --hushed\nX-XDP-Autostart=dev.rgdevment.linkunbound\n";
        assert!(starts_the_session(text));
    }

    #[test]
    fn the_entry_text_runs_the_resident_hushed_under_its_own_group() {
        let text = entry_text();
        assert!(text.starts_with("[Desktop Entry]\n"));
        assert!(text.contains("Exec=linkunbound-shell --hushed\n"));
    }

    #[test]
    fn writing_then_removing_the_entry_round_trips_on_a_new_folder() {
        let folder = Folder::new("round-trip");
        let dir = folder.dir.join("autostart");
        assert!(!is_on_in(&dir));
        write_entry(&dir).expect("written");
        assert!(dir.join("dev.rgdevment.linkunbound.desktop").is_file());
        assert!(is_on_in(&dir));
        let leftovers: Vec<_> = std::fs::read_dir(&dir)
            .expect("a folder")
            .flatten()
            .filter(|entry| entry.file_name().to_string_lossy().ends_with(".partial"))
            .collect();
        assert!(leftovers.is_empty());
        remove_entry(&dir).expect("removed");
        assert!(!is_on_in(&dir));
    }

    #[test]
    fn removing_an_entry_that_is_not_there_is_fine() {
        let folder = Folder::made("remove-absent");
        assert_eq!(remove_entry(&folder.dir), Ok(()));
    }

    #[test]
    fn writing_over_a_hidden_entry_turns_it_on() {
        let folder = Folder::made("overwrite-hidden");
        std::fs::write(entry_in(&folder.dir), "[Desktop Entry]\nHidden=true\n").expect("a file");
        assert!(!is_on_in(&folder.dir));
        write_entry(&folder.dir).expect("written");
        assert!(is_on_in(&folder.dir));
    }

    #[test]
    fn no_path_finds_no_resident() {
        assert_eq!(resident_on(None), None);
    }

    #[test]
    fn the_registry_takes_the_reverse_dns_id_and_never_the_product_name() {
        assert!(ashpd::AppID::try_from(APP_ID).is_ok());
        assert!(ashpd::AppID::try_from("tabear").is_err());
    }

    #[test]
    fn an_executable_resident_in_the_path_is_found() {
        let folder = Folder::made("resident-found");
        program_in(&folder.dir, 0o755);
        let path = std::env::join_paths([Path::new("/lub-nowhere"), folder.dir.as_path()])
            .expect("a path");
        assert_eq!(
            resident_on(Some(&path)),
            Some(folder.dir.join("linkunbound-shell"))
        );
    }

    #[test]
    fn a_resident_that_is_not_executable_is_skipped() {
        let folder = Folder::made("resident-plain");
        program_in(&folder.dir, 0o644);
        let path = std::env::join_paths([folder.dir.as_path()]).expect("a path");
        assert_eq!(resident_on(Some(&path)), None);
    }

    #[test]
    fn a_relative_folder_in_the_path_is_skipped() {
        let path = std::env::join_paths(["bin", "."]).expect("a path");
        assert_eq!(resident_on(Some(&path)), None);
    }

    struct Fake {
        path: Option<OsString>,
        dir: Option<PathBuf>,
        answer: Answer,
        asked: std::cell::Cell<Option<bool>>,
    }

    impl Fake {
        fn new(path: Option<OsString>, dir: Option<PathBuf>, answer: Answer) -> Self {
            Self {
                path,
                dir,
                answer,
                asked: std::cell::Cell::new(None),
            }
        }
    }

    impl Host for Fake {
        fn path(&self) -> Option<OsString> {
            self.path.clone()
        }

        fn autostart_dir(&self) -> Option<PathBuf> {
            self.dir.clone()
        }

        fn ask(&self, enabled: bool) -> Answer {
            self.asked.set(Some(enabled));
            self.answer
        }
    }

    fn path_with_resident(folder: &Folder) -> OsString {
        program_in(&folder.dir, 0o755);
        std::env::join_paths([folder.dir.as_path()]).expect("a path")
    }

    fn path_without_resident() -> OsString {
        std::env::join_paths([Path::new("/lub-nowhere")]).expect("a path")
    }

    #[test]
    fn turning_on_without_a_resident_fails_and_never_asks_the_portal() {
        let folder = Folder::new("on-no-resident");
        let fake = Fake::new(
            Some(path_without_resident()),
            Some(folder.dir.clone()),
            Answer::Unregistered,
        );
        assert_eq!(set_on(&fake, true), Err("noResident".to_owned()));
        assert_eq!(fake.asked.get(), None);
        assert!(!folder.dir.exists());
    }

    #[test]
    fn turning_on_with_no_path_at_all_finds_no_resident() {
        let folder = Folder::new("on-no-path");
        let fake = Fake::new(None, Some(folder.dir.clone()), Answer::Unregistered);
        assert_eq!(set_on(&fake, true), Err("noResident".to_owned()));
        assert_eq!(fake.asked.get(), None);
        assert!(!folder.dir.exists());
    }

    #[test]
    fn turning_off_without_a_resident_still_asks_and_removes_the_entry() {
        let folder = Folder::new("off-no-resident");
        write_entry(&folder.dir).expect("written");
        assert!(is_on_in(&folder.dir));
        let fake = Fake::new(
            Some(path_without_resident()),
            Some(folder.dir.clone()),
            Answer::Unregistered,
        );
        assert_eq!(set_on(&fake, false), Ok(()));
        assert_eq!(fake.asked.get(), Some(false));
        assert!(!is_on_in(&folder.dir));
    }

    #[test]
    fn turning_on_without_an_autostart_folder_is_an_internal_error() {
        let folder = Folder::made("on-no-dir");
        let fake = Fake::new(
            Some(path_with_resident(&folder)),
            None,
            Answer::Unregistered,
        );
        let error = set_on(&fake, true).expect_err("no folder");
        assert!(error.starts_with("internal"), "{error}");
        assert_eq!(fake.asked.get(), None);
    }

    #[test]
    fn turning_on_with_an_unregistered_host_writes_the_entry() {
        let folder = Folder::made("on-unregistered");
        let dir = folder.dir.join("autostart");
        let fake = Fake::new(
            Some(path_with_resident(&folder)),
            Some(dir.clone()),
            Answer::Unregistered,
        );
        assert_eq!(set_on(&fake, true), Ok(()));
        assert_eq!(fake.asked.get(), Some(true));
        assert!(is_on_in(&dir));
    }

    #[test]
    fn turning_on_when_the_portal_granted_autostart_writes_nothing_by_hand() {
        let folder = Folder::made("on-granted");
        let dir = folder.dir.join("autostart");
        let fake = Fake::new(
            Some(path_with_resident(&folder)),
            Some(dir.clone()),
            Answer::Said { autostart: true },
        );
        assert_eq!(set_on(&fake, true), Ok(()));
        assert_eq!(fake.asked.get(), Some(true));
        assert!(!is_on_in(&dir));
        assert!(!dir.exists());
    }

    #[test]
    fn turning_on_when_the_portal_declined_or_refused_fails_and_writes_nothing() {
        for answer in [Answer::Declined, Answer::Said { autostart: false }] {
            let folder = Folder::made("on-declined");
            let dir = folder.dir.join("autostart");
            let fake = Fake::new(Some(path_with_resident(&folder)), Some(dir.clone()), answer);
            assert_eq!(set_on(&fake, true), Err("startupDeclined".to_owned()));
            assert_eq!(fake.asked.get(), Some(true));
            assert!(!is_on_in(&dir));
            assert!(!dir.exists());
        }
    }

    #[test]
    fn turning_on_when_the_portal_stays_silent_fails_and_writes_nothing() {
        let folder = Folder::made("on-silent");
        let dir = folder.dir.join("autostart");
        let fake = Fake::new(
            Some(path_with_resident(&folder)),
            Some(dir.clone()),
            Answer::Silent,
        );
        assert_eq!(set_on(&fake, true), Err("startupNoAnswer".to_owned()));
        assert_eq!(fake.asked.get(), Some(true));
        assert!(!is_on_in(&dir));
        assert!(!dir.exists());
    }

    #[test]
    fn turning_off_removes_an_existing_entry_whatever_the_portal_said() {
        for answer in ANSWERS.into_iter().chain([Answer::Declined]) {
            let folder = Folder::made("off-any-answer");
            let dir = folder.dir.join("autostart");
            write_entry(&dir).expect("written");
            assert!(is_on_in(&dir));
            let fake = Fake::new(Some(path_with_resident(&folder)), Some(dir.clone()), answer);
            assert_eq!(set_on(&fake, false), Ok(()));
            assert_eq!(fake.asked.get(), Some(false));
            assert!(!is_on_in(&dir));
            assert!(!entry_in(&dir).exists());
        }
    }
}
