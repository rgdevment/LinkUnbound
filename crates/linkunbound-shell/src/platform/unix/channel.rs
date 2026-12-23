use crate::platform::{Channel, Current};
use interprocess::local_socket::traits::Stream as _;
use interprocess::local_socket::{GenericFilePath, ListenerOptions, Name, Stream, ToFsName};
use std::fs::{File, TryLockError};
use std::io::{Read, Write};
use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// `sun_path` holds this many bytes: past it the resident fails to bind with nothing on screen.
pub const LONGEST_SOCKET_PATH: usize = 103;

pub fn fits(path: &Path) -> bool {
    path.as_os_str().as_encoded_bytes().len() <= LONGEST_SOCKET_PATH
}

/// A `0700` folder of our own in `$TMPDIR`: in a shared `/tmp` another user could bind first.
pub fn private_fallback() -> Option<PathBuf> {
    let dir = std::env::temp_dir().join("linkunbound-shell");
    if std::fs::symlink_metadata(&dir).is_ok_and(|m| m.file_type().is_symlink()) {
        return None;
    }
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).ok()?;
    let made = std::fs::metadata(&dir).ok()?;
    (made.is_dir() && made.permissions().mode() & 0o777 == 0o700).then(|| dir.join("shell.sock"))
}

pub fn address() -> String {
    let kept = linkunbound_core::data_dir().join("shell.sock");
    let chosen = if fits(&kept) {
        kept
    } else {
        private_fallback().unwrap_or(kept)
    };
    chosen.to_string_lossy().into_owned()
}

pub fn named(socket: &str) -> Option<Name<'_>> {
    socket.to_fs_name::<GenericFilePath>().ok()
}

/// The system's own lock on the file, let go when this is dropped or its process ends.
pub type Holding = File;

pub const WAITED_FOR_THE_ROOM: Duration = Duration::from_secs(1);

pub fn hold(socket: &str) -> Option<Holding> {
    let lock = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .open(Path::new(socket).with_extension("lock"))
        .ok()?;
    let deadline = Instant::now() + WAITED_FOR_THE_ROOM;
    loop {
        match lock.try_lock() {
            Ok(()) => return Some(lock),
            Err(TryLockError::WouldBlock) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(5));
            }
            // A folder on a share that knows no locks: refusing would leave an orphan in place.
            Err(TryLockError::Error(why)) if why.kind() == std::io::ErrorKind::Unsupported => {
                return Some(lock);
            }
            Err(_) => return None,
        }
    }
}

fn owner_only(mode: u32) -> std::fs::Permissions {
    std::fs::Permissions::from_mode(mode)
}

fn clear(socket: &str) {
    let path = Path::new(socket);
    if !path.exists() {
        return;
    }
    if named(socket).is_some_and(|name| Stream::connect(name).is_ok()) {
        return;
    }
    let _ = std::fs::remove_file(path);
}

pub fn closed_to_others(dir: &Path) -> bool {
    let _ = std::fs::create_dir_all(dir);
    static PROBES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    let nth = PROBES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let probe = dir.join(format!(".owner-{}-{nth}", std::process::id()));
    let Ok(made) = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&probe)
        .and_then(|f| f.metadata())
    else {
        return false;
    };
    let _ = std::fs::remove_file(&probe);
    let ours = std::fs::metadata(dir).is_ok_and(|m| m.is_dir() && m.uid() == made.uid());
    if ours {
        let _ = std::fs::set_permissions(dir, owner_only(0o700));
    }
    ours
}

pub fn make_room(socket: &str) -> Option<Holding> {
    let held = hold(socket)?;
    clear(socket);
    Some(held)
}

/// A lock not won in time leaves nothing cleared, and binding over what is there is still safe.
pub fn room(socket: &str) -> Option<Option<Holding>> {
    let parent = Path::new(socket).parent()?;
    if !closed_to_others(parent) {
        return None;
    }
    Some(make_room(socket))
}

pub fn opened(socket: &str) {
    let _ = std::fs::set_permissions(socket, owner_only(0o600));
}

pub fn hand_over_at(socket: &str, url: &str) -> bool {
    let Some(name) = named(socket) else {
        return false;
    };
    let Ok(mut stream) = Stream::connect(name) else {
        return false;
    };
    writeln!(stream, "{}", url.replace('\n', "")).is_ok()
}

pub fn read_by(mut stream: &Stream, into: &mut [u8], until: Instant) -> std::io::Result<usize> {
    let left = until.saturating_duration_since(Instant::now());
    if left.is_zero() {
        return Err(std::io::ErrorKind::TimedOut.into());
    }
    // Refused on macOS once the other end has closed; what it wrote is still there, and a read
    // no longer waits.
    let _ = stream.set_recv_timeout(Some(left));
    stream.read(into)
}

pub fn only_this_user(options: ListenerOptions<'_>) -> Option<ListenerOptions<'_>> {
    Some(options)
}

impl Channel for Current {
    type Room = Option<Holding>;

    fn address(&self) -> String {
        address()
    }

    fn named<'a>(&self, socket: &'a str) -> Option<Name<'a>> {
        named(socket)
    }

    fn room(&self, socket: &str) -> Option<Self::Room> {
        room(socket)
    }

    fn only_this_user<'a>(&self, options: ListenerOptions<'a>) -> Option<ListenerOptions<'a>> {
        only_this_user(options)
    }

    fn opened(&self, socket: &str) {
        opened(socket);
    }

    fn read_by(stream: &Stream, into: &mut [u8], until: Instant) -> std::io::Result<usize> {
        read_by(stream, into, until)
    }

    fn hand_over_at(&self, socket: &str, url: &str) -> bool {
        hand_over_at(socket, url)
    }
}

#[cfg(test)]
pub fn scratch(name: &str) -> String {
    let dir = std::env::temp_dir().join(format!("linkunbound-test-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&dir);
    dir.join(format!("{name}.sock"))
        .to_string_lossy()
        .into_owned()
}

#[cfg(test)]
mod tests {
    use super::{hand_over_at, scratch};
    use crate::platform::Current;
    use crate::single::claim_at;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    #[test]
    fn the_fallback_socket_lives_in_a_directory_nobody_else_can_open() {
        use std::os::unix::fs::PermissionsExt;
        let fallback = super::private_fallback().expect("a private place");
        let dir = fallback.parent().expect("a directory");
        let mode = std::fs::metadata(dir).expect("made").permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "{mode:o}");
        assert!(fallback.ends_with("shell.sock"));
        assert!(super::fits(&fallback));
    }

    #[test]
    fn the_socket_and_its_directory_are_closed_to_other_accounts() {
        use std::os::unix::fs::PermissionsExt;
        let dir =
            std::env::temp_dir().join(format!("linkunbound-test-mode-{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o755)).expect("open dir");
        let socket = dir.join("shell.sock").to_string_lossy().into_owned();

        let _server = claim_at(&Current, &socket, |_| {}).expect("the socket can be claimed");

        let mode = |p: &str| std::fs::metadata(p).expect("there").permissions().mode() & 0o777;
        assert_eq!(mode(&socket), 0o600, "socket {:o}", mode(&socket));
        assert_eq!(mode(&dir.to_string_lossy()), 0o700);
        let _ = std::fs::remove_file(&socket);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_socket_directory_linked_to_a_folder_of_this_user_is_used() {
        let base = std::path::PathBuf::from(scratch("elsewhere")).with_extension("");
        let real = base.with_extension("real");
        let link = base.with_extension("link");
        let _ = std::fs::create_dir_all(&real);
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&real, &link).expect("a link");
        let socket = link.join("shell.sock").to_string_lossy().into_owned();

        let server = claim_at(&Current, &socket, |_| {});
        assert!(server.is_some());
        drop(server);
        let _ = std::fs::remove_file(&socket);
        let _ = std::fs::remove_file(&link);
        let _ = std::fs::remove_dir_all(&real);
    }

    #[test]
    fn a_socket_directory_this_user_cannot_own_is_not_used() {
        assert!(!super::closed_to_others(std::path::Path::new("/")));
    }

    #[test]
    fn a_socket_left_behind_by_a_resident_that_died_does_not_lock_the_next_one_out() {
        let socket = scratch("orphan");
        let path = std::path::Path::new(&socket);
        let _ = std::fs::remove_file(path);
        std::fs::write(path, b"").expect("something where the socket was");

        let (tx, rx) = channel();
        let server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        });
        assert!(
            server.is_some(),
            "what nobody answers on is nobody's to keep"
        );

        let sent = "https://example.test/after-the-orphan";
        assert!(hand_over_at(&socket, sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).as_deref(), Ok(sent));

        drop(server);
        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn a_path_too_long_for_the_system_is_not_the_one_asked_for() {
        use std::path::Path;

        let durable =
            |who: &str| format!("/Users/{who}/Library/Application Support/LinkUnbound/shell.sock");

        assert!(super::fits(Path::new(&durable("ana"))));
        assert!(
            super::fits(Path::new(&durable(&"u".repeat(45)))),
            "forty-five still fits, which is where the room runs out"
        );
        assert!(
            !super::fits(Path::new(&durable(&"u".repeat(46)))),
            "and one more does not"
        );

        let exactly = "x".repeat(super::LONGEST_SOCKET_PATH);
        assert!(
            super::fits(Path::new(&exactly)),
            "on the mark it still fits"
        );
        assert!(!super::fits(Path::new(&format!("{exactly}x"))));
    }

    #[test]
    fn whatever_address_is_chosen_is_one_that_fits() {
        use crate::platform::Channel;
        let chosen = Current.address();
        assert!(super::fits(std::path::Path::new(&chosen)));
        assert!(chosen.ends_with(".sock"), "{chosen}");
        assert!(std::path::Path::new(&chosen).is_absolute(), "{chosen}");
    }

    #[test]
    fn only_one_copy_at_a_time_may_take_the_socket_away() {
        let socket = scratch("room");
        let path = std::path::Path::new(&socket);
        let _ = std::fs::remove_file(path);
        std::fs::write(path, b"").expect("an orphan to clear");

        let held = super::make_room(&socket).expect("the first one takes the room");
        assert!(
            super::make_room(&socket).is_none(),
            "the second must wait rather than clear underneath the first"
        );
        drop(held);
        assert!(
            super::make_room(&socket).is_some(),
            "and the room is free again once it is let go"
        );
        let _ = std::fs::remove_file(path);
        let _ = std::fs::remove_file(path.with_extension("lock"));
    }

    fn left_an_hour_ago(lock: &std::path::Path) {
        let long_ago = std::time::SystemTime::now() - Duration::from_secs(3600);
        std::fs::File::options()
            .create(true)
            .truncate(false)
            .write(true)
            .open(lock)
            .and_then(|f| f.set_modified(long_ago))
            .expect("an old lock");
    }

    #[test]
    fn a_lock_file_left_behind_that_nobody_holds_is_taken_at_once() {
        let socket = scratch("leftover");
        let lock = std::path::Path::new(&socket).with_extension("lock");
        std::fs::write(&lock, b"").expect("a lock left behind");

        let asked = std::time::Instant::now();
        let taken = super::hold(&socket);
        assert!(taken.is_some(), "a lock nobody holds is free");
        assert!(asked.elapsed() < super::WAITED_FOR_THE_ROOM / 2);
    }

    #[test]
    fn a_lock_that_is_held_is_not_taken_over_however_old_its_file_is() {
        let socket = scratch("kept");
        let lock = std::path::Path::new(&socket).with_extension("lock");

        let held = super::hold(&socket).expect("the first one takes it");
        left_an_hour_ago(&lock);
        assert!(super::hold(&socket).is_none());
        drop(held);
        assert!(super::hold(&socket).is_some(), "free again once let go");
    }

    #[test]
    fn many_threads_asking_at_once_never_hold_the_lock_two_at_a_time() {
        use std::sync::atomic::{AtomicU32, Ordering};

        const ASKING: u32 = 8;
        let socket = scratch("crowd");
        left_an_hour_ago(&std::path::Path::new(&socket).with_extension("lock"));

        let start = std::sync::Barrier::new(ASKING as usize);
        let (holding, most, took) = (AtomicU32::new(0), AtomicU32::new(0), AtomicU32::new(0));
        std::thread::scope(|scope| {
            for _ in 0..ASKING {
                scope.spawn(|| {
                    start.wait();
                    let Some(held) = super::hold(&socket) else {
                        return;
                    };
                    took.fetch_add(1, Ordering::SeqCst);
                    most.fetch_max(holding.fetch_add(1, Ordering::SeqCst) + 1, Ordering::SeqCst);
                    std::thread::sleep(Duration::from_millis(20));
                    holding.fetch_sub(1, Ordering::SeqCst);
                    drop(held);
                });
            }
        });
        assert_eq!(most.load(Ordering::SeqCst), 1);
        assert_eq!(took.load(Ordering::SeqCst), ASKING);
    }

    #[test]
    fn a_socket_a_living_resident_still_answers_on_is_left_alone() {
        let socket = scratch("held");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        assert!(
            claim_at(&Current, &socket, |_| {}).is_none(),
            "the second copy must not take a socket the first is answering on"
        );

        let sent = "https://example.test/still-listening";
        assert!(hand_over_at(&socket, sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).as_deref(), Ok(sent));
    }
}
