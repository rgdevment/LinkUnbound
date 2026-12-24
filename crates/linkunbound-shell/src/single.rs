use std::io;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

use interprocess::local_socket::ListenerOptions;
use interprocess::local_socket::traits::Listener;

use crate::platform::{Channel, Current};

/// Only a build for the end-to-end tests reads this: they run a resident of their own beside
/// whatever the machine already has, and the pipe a Windows resident binds is machine-wide, so
/// without a name of their own they would hand their links to the real one.
#[cfg(feature = "e2e-seam")]
fn address() -> String {
    std::env::var("LINKUNBOUND_E2E_SOCKET").unwrap_or_else(|_| Current.address())
}

#[cfg(not(feature = "e2e-seam"))]
fn address() -> String {
    Current.address()
}

/// Chrome stops at about 32 KB and the 1.x pipe broke at 4 KB with a real
/// Teams link, so this sits far above anything a browser would follow.
pub(crate) const LONGEST_LINK: u64 = 256 * 1024;

/// A copy that hands a line over writes it at once, so one still missing its end by now is not
/// coming.
const WHOLE_WITHIN: Duration = Duration::from_secs(5);

const READ_AT_ONCE: usize = 16;

fn fits(line: &str) -> bool {
    (line.len() as u64) < LONGEST_LINK
}

/// `line` is what `handed` spells; the resident reads it to the end and `handed` splits it on
/// tabs alone, since `|` is legal inside a URL. One the resident would not take whole is not
/// told to it, and whoever holds it opens it.
pub fn hand_over(line: &str) -> bool {
    fits(line) && Current.hand_over_at(&address(), line)
}

/// The line up to its end, or nothing: cut short, a link would open another address.
fn whole_line(mut read: impl FnMut(&mut [u8]) -> io::Result<usize>) -> Option<String> {
    let mut held = Vec::new();
    let mut piece = [0u8; 4096];
    loop {
        let got = match read(&mut piece) {
            Ok(0) => return None,
            Ok(got) => &piece[..got],
            Err(why) if why.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return None,
        };
        let end = got.iter().position(|&byte| byte == b'\n');
        held.extend_from_slice(&got[..end.unwrap_or(got.len())]);
        if held.len() as u64 >= LONGEST_LINK {
            return None;
        }
        if end.is_some() {
            return String::from_utf8(held).ok();
        }
    }
}

/// How many callers are read at once. The next one waits for its turn, and none is turned away.
#[derive(Clone)]
struct Turns(Arc<(Mutex<usize>, Condvar)>);

struct Turn(Turns);

impl Turns {
    fn of(many: usize) -> Self {
        Self(Arc::new((Mutex::new(many), Condvar::new())))
    }

    fn take(&self) -> Turn {
        let (left, freed) = &*self.0;
        let left = left.lock().unwrap_or_else(PoisonError::into_inner);
        let mut left = freed
            .wait_while(left, |left| *left == 0)
            .unwrap_or_else(PoisonError::into_inner);
        *left -= 1;
        Turn(self.clone())
    }
}

impl Drop for Turn {
    fn drop(&mut self) {
        let (left, freed) = &*self.0.0;
        *left.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        freed.notify_one();
    }
}

/// Hands each link to `arrived` on the listener thread. A callback rather than a
/// channel so the caller can wake its event loop the moment one lands, instead
/// of finding it on the next poll.
#[must_use]
pub fn claim(
    arrived: impl Fn(String) + Send + Sync + 'static,
) -> Option<std::thread::JoinHandle<()>> {
    claim_at(&Current, &address(), arrived)
}

/// A listener failing for good would otherwise spin a core for the lifetime of
/// a process meant to sit in memory for days.
fn gave_up(refused: u32) -> bool {
    refused > 100
}

/// A resident nobody can reach is worse than none: it keeps the tray icon and answers nothing,
/// while the next click, finding the name free, starts a second one beside it. This one leaves,
/// and the next click starts the one that works.
fn leave_deaf() {
    if let Some(dir) = linkunbound_core::journal::kept_dir() {
        linkunbound_core::note(&dir, "run", linkunbound_core::runs::DEAF);
        linkunbound_core::runs::run_ended(&dir);
    }
    std::process::exit(0);
}

pub(crate) fn claim_at<S: Channel + 'static>(
    system: &S,
    socket: &str,
    arrived: impl Fn(String) + Send + Sync + 'static,
) -> Option<std::thread::JoinHandle<()>> {
    let arrived = Arc::new(arrived);
    let turns = Turns::of(READ_AT_ONCE);
    // Kept until the listener is bound: let go sooner, it reopens the race it closes.
    let _room = system.room(socket)?;
    let name = system.named(socket)?;
    let listener = system
        .only_this_user(ListenerOptions::new().name(name))?
        .create_sync()
        .ok()?;
    system.opened(socket);

    Some(std::thread::spawn(move || {
        let mut refused = 0u32;
        loop {
            let Ok(stream) = listener.accept() else {
                refused += 1;
                if gave_up(refused) {
                    leave_deaf();
                }
                std::thread::sleep(Duration::from_millis(50));
                continue;
            };
            refused = 0;
            // Read on a thread of its own: any process of this user can connect
            // and never send a line, and reading inline wedged the accept loop
            // for good — one silent peer cost every link that followed.
            let hand = Arc::clone(&arrived);
            let turn = turns.take();
            let _ = std::thread::Builder::new().spawn(move || {
                let until = Instant::now() + WHOLE_WITHIN;
                let line = whole_line(|into| S::read_by(&stream, into, until));
                drop((stream, turn));
                if let Some(url) = line.as_deref().map(str::trim_end)
                    && !url.is_empty()
                {
                    hand(url.to_owned());
                }
            });
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::{Turns, claim_at, whole_line};
    use crate::platform::{Channel, Current, scratch};
    use std::collections::VecDeque;
    use std::io;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    fn hand_over_at(socket: &str, url: &str) -> bool {
        Current.hand_over_at(socket, url)
    }

    #[test]
    fn a_line_with_the_token_and_the_app_arrives_whole_for_the_receiver_to_split() {
        use crate::handed::Handed;
        use linkunbound_core::Origin;

        let socket = scratch("fields");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");
        let sent = Handed {
            url: "https://a.test/x?y=1|2".to_owned(),
            token: Some("gnome-shell/Files/1-2-host_TIME3".to_owned()),
            origin: Some(Origin {
                key: "org.gnome.Terminal".to_owned(),
                label: "Terminal".to_owned(),
            }),
        };
        assert!(hand_over_at(&socket, &sent.line()));
        let got = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("nothing arrived");
        assert_eq!(got, sent.line());
        assert_eq!(Handed::read(&got), sent);
    }

    #[test]
    fn a_plain_link_arrives_byte_for_byte_as_before() {
        use crate::handed::Handed;

        let socket = scratch("plain");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");
        let sent = "https://a.test/x?y=1|2";
        assert!(hand_over_at(&socket, &Handed::link(sent).line()));
        assert_eq!(rx.recv_timeout(Duration::from_secs(3)).as_deref(), Ok(sent));
    }

    #[test]
    fn a_link_with_a_pipe_in_it_arrives_whole() {
        let socket = scratch("pipe");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");
        let sent = "https://intranet.corp/informes?filtro=activo|urgente&b=1|2";
        assert!(hand_over_at(&socket, sent));
        let got = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("nothing arrived");
        assert_eq!(got, sent);
    }

    #[test]
    fn a_socket_of_this_user_can_be_named() {
        assert!(Current.named(&scratch("named")).is_some());
    }

    #[test]
    fn the_second_process_cannot_claim_what_the_first_holds() {
        let socket = scratch("twice");
        let _server = claim_at(&Current, &socket, |_| {}).expect("the socket can be claimed");
        assert!(claim_at(&Current, &socket, |_| {}).is_none());
    }

    /// Any process of this user can open the socket. One that connects and
    /// never writes used to wedge the accept loop, and from that moment no link
    /// reached the picker at all.
    #[test]
    fn a_caller_that_connects_and_says_nothing_does_not_block_the_next_link() {
        use interprocess::local_socket::Stream;
        use interprocess::local_socket::traits::Stream as _;

        let socket = scratch("mute");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        let name = Current.named(&socket).expect("should name");
        let _mute = Stream::connect(name).expect("should connect");

        let sent = "https://example.test/after-the-mute-one";
        assert!(hand_over_at(&socket, sent));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(3)).as_deref(),
            Ok(sent),
            "a silent caller must not cost every link that follows"
        );
    }

    #[test]
    fn a_line_past_the_limit_never_arrives_and_the_next_link_is_the_first_to_do_so() {
        use interprocess::local_socket::Stream;
        use interprocess::local_socket::traits::Stream as _;
        use std::io::Write as _;

        let socket = scratch("over");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        let name = Current.named(&socket).expect("should name");
        let mut over = Stream::connect(name).expect("should connect");
        let chunk = "x".repeat(64 * 1024);
        for _ in 0..16 {
            if over.write_all(chunk.as_bytes()).is_err() {
                break;
            }
        }
        let _ = over.write_all(b"\n");
        drop(over);

        let sent = "https://example.test/after-the-long-one";
        assert!(hand_over_at(&socket, sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).as_deref(), Ok(sent));
        assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
    }

    #[test]
    fn half_a_link_from_a_caller_that_closes_is_not_handed_on_and_the_next_link_arrives() {
        use interprocess::local_socket::Stream;
        use interprocess::local_socket::traits::Stream as _;
        use std::io::Write as _;

        let socket = scratch("half");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        let name = Current.named(&socket).expect("should name");
        let mut half = Stream::connect(name).expect("should connect");
        half.write_all(b"https://example.test/hal")
            .expect("should write");
        drop(half);

        let sent = "https://example.test/after-the-half-one";
        assert!(hand_over_at(&socket, sent));
        assert_eq!(rx.recv_timeout(Duration::from_secs(5)).as_deref(), Ok(sent));
        assert!(rx.recv_timeout(Duration::from_millis(500)).is_err());
    }

    #[test]
    fn a_link_arrives_even_with_more_silent_callers_than_are_read_at_once() {
        use interprocess::local_socket::Stream;
        use interprocess::local_socket::traits::Stream as _;

        let socket = scratch("many");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        let _silent: Vec<Stream> = (0..super::READ_AT_ONCE + 4)
            .map(|_| {
                let name = Current.named(&socket).expect("should name");
                Stream::connect(name).expect("should connect")
            })
            .collect();

        let sent = "https://example.test/after-the-silent-ones";
        assert!(hand_over_at(&socket, sent));
        assert_eq!(
            rx.recv_timeout(super::WHOLE_WITHIN + Duration::from_secs(15))
                .as_deref(),
            Ok(sent)
        );
    }

    #[test]
    fn a_link_from_a_caller_that_closes_at_once_arrives_every_time() {
        let socket = scratch("brief");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        for nth in 0..200 {
            let sent = format!("https://example.test/{nth}");
            assert!(hand_over_at(&socket, &sent));
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(3)).as_deref(),
                Ok(sent.as_str())
            );
        }
    }

    fn reading(pieces: Vec<io::Result<Vec<u8>>>) -> impl FnMut(&mut [u8]) -> io::Result<usize> {
        let mut pieces = VecDeque::from(pieces);
        move |into| {
            let Some(piece) = pieces.pop_front() else {
                return Ok(0);
            };
            let mut piece = piece?;
            let taken = piece.len().min(into.len());
            into[..taken].copy_from_slice(&piece[..taken]);
            if taken < piece.len() {
                pieces.push_front(Ok(piece.split_off(taken)));
            }
            Ok(taken)
        }
    }

    fn bytes(text: &str) -> io::Result<Vec<u8>> {
        Ok(text.as_bytes().to_vec())
    }

    #[test]
    fn a_line_in_one_piece_is_read_without_its_newline() {
        let read = reading(vec![bytes("https://a.test/\n")]);
        assert_eq!(whole_line(read).as_deref(), Some("https://a.test/"));
    }

    #[test]
    fn a_line_split_over_many_small_pieces_is_put_back_together() {
        let sent = "https://a.test/piece/by/piece";
        let pieces = format!("{sent}\n")
            .bytes()
            .map(|byte| Ok(vec![byte]))
            .collect();
        assert_eq!(whole_line(reading(pieces)).as_deref(), Some(sent));
    }

    #[test]
    fn what_follows_the_newline_is_left_out() {
        let read = reading(vec![bytes("https://a.test/\nhttps://b.test/\n")]);
        assert_eq!(whole_line(read).as_deref(), Some("https://a.test/"));
    }

    #[test]
    fn a_stream_that_ends_before_the_newline_gives_nothing() {
        let read = reading(vec![bytes("https://a.test/hal")]);
        assert_eq!(whole_line(read), None);
    }

    #[test]
    fn a_line_as_long_as_the_limit_gives_nothing_even_with_its_newline() {
        let line = format!("{}\n", "x".repeat(super::LONGEST_LINK as usize));
        assert_eq!(whole_line(reading(vec![bytes(&line)])), None);
        let shifted = vec![bytes(&line[..1]), bytes(&line[1..])];
        assert_eq!(whole_line(reading(shifted)), None);
    }

    #[test]
    fn a_line_one_byte_under_the_limit_is_given_whole() {
        let sent = "x".repeat(super::LONGEST_LINK as usize - 1);
        let read = reading(vec![bytes(&format!("{sent}\n"))]);
        assert_eq!(whole_line(read), Some(sent));
    }

    #[test]
    fn an_interrupted_read_is_tried_again() {
        let read = reading(vec![
            bytes("https://a."),
            Err(io::ErrorKind::Interrupted.into()),
            bytes("test/\n"),
        ]);
        assert_eq!(whole_line(read).as_deref(), Some("https://a.test/"));
    }

    #[test]
    fn a_read_that_times_out_gives_nothing() {
        let read = reading(vec![
            bytes("https://a."),
            Err(io::ErrorKind::TimedOut.into()),
            bytes("test/\n"),
        ]);
        assert_eq!(whole_line(read), None);
    }

    #[test]
    fn a_line_that_is_not_utf_8_gives_nothing() {
        let read = reading(vec![Ok(vec![0xff, 0xfe, b'\n'])]);
        assert_eq!(whole_line(read), None);
    }

    #[test]
    fn only_a_line_under_the_limit_fits() {
        let longest = super::LONGEST_LINK as usize;
        assert!(super::fits(&"x".repeat(longest - 1)));
        assert!(!super::fits(&"x".repeat(longest)));
        assert!(!super::fits(&"x".repeat(longest + 1)));
    }

    #[test]
    fn with_one_turn_the_next_caller_waits_until_the_first_is_let_go() {
        let turns = Turns::of(1);
        let first = turns.take();
        let (tx, rx) = channel();
        let other = turns.clone();
        std::thread::spawn(move || {
            let _turn = other.take();
            let _ = tx.send(());
        });
        assert!(rx.recv_timeout(Duration::from_millis(200)).is_err());
        drop(first);
        rx.recv_timeout(Duration::from_secs(3))
            .expect("the turn that was let go is taken");
    }

    /// Chrome follows links of about 32 KB, and the 1.x pipe broke at 4 KB with a real Teams
    /// link: the cap has to sit far above both, and one of that size has to arrive whole.
    #[test]
    fn a_link_as_long_as_a_browser_follows_arrives_whole() {
        let socket = scratch("long");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");
        let sent = format!("https://teams.test/l/?p={}", "x".repeat(32 * 1024));
        assert!(hand_over_at(&socket, &sent));
        assert_eq!(
            rx.recv_timeout(Duration::from_secs(5)).as_deref(),
            Ok(sent.as_str())
        );
        assert!(super::LONGEST_LINK >= 4 * (sent.len() as u64));
    }

    #[test]
    fn a_listener_that_keeps_failing_is_given_up_on_only_after_a_while() {
        assert!(!super::gave_up(0));
        assert!(!super::gave_up(100));
        assert!(super::gave_up(101));
    }

    #[test]
    fn handing_over_with_nobody_listening_says_so_instead_of_hanging() {
        assert!(!hand_over_at(&scratch("nobody"), "https://example.test/"));
    }
}
