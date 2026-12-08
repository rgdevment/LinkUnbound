use std::io::{BufRead, BufReader, Read};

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

/// `line` is what `handed` spells; the resident reads it to the end and `handed` splits it on
/// tabs alone, since `|` is legal inside a URL.
pub fn hand_over(line: &str) -> bool {
    Current.hand_over_at(&address(), line)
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

pub(crate) fn claim_at<S: Channel>(
    system: &S,
    socket: &str,
    arrived: impl Fn(String) + Send + Sync + 'static,
) -> Option<std::thread::JoinHandle<()>> {
    let arrived = std::sync::Arc::new(arrived);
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
                std::thread::sleep(std::time::Duration::from_millis(50));
                continue;
            };
            refused = 0;
            // Read on a thread of its own: any process of this user can connect
            // and never send a line, and reading inline wedged the accept loop
            // for good — one silent peer cost every link that followed.
            let hand = std::sync::Arc::clone(&arrived);
            let _ = std::thread::Builder::new().spawn(move || {
                let mut line = String::new();
                // Capped: a caller sending a gigabyte with no newline would
                // otherwise be read whole into a process that lives all day.
                let mut capped = BufReader::new(stream).take(LONGEST_LINK);
                if capped.read_line(&mut line).is_ok() {
                    let url = line.trim_end().to_owned();
                    if !url.is_empty() {
                        hand(url);
                    }
                }
            });
        }
    }))
}

#[cfg(test)]
mod tests {
    use super::claim_at;
    use crate::platform::{Channel, Current, scratch};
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

    /// The socket takes a line from any process of this user. Without a cap,
    /// one of them could hand a gigabyte to a process that stays in memory all
    /// day, and it would be read whole.
    #[test]
    fn a_caller_sending_far_too_much_does_not_grow_the_resident_without_bound() {
        use interprocess::local_socket::Stream;
        use interprocess::local_socket::traits::Stream as _;
        use std::io::Write as _;

        let socket = scratch("flood");
        let (tx, rx) = channel();
        let _server = claim_at(&Current, &socket, move |url| {
            let _ = tx.send(url);
        })
        .expect("the socket can be claimed");

        let name = Current.named(&socket).expect("should name");
        let mut flood = Stream::connect(name).expect("should connect");
        let chunk = "x".repeat(64 * 1024);
        for _ in 0..16 {
            if flood.write_all(chunk.as_bytes()).is_err() {
                break;
            }
        }
        let _ = flood.write_all(
            b"
",
        );
        drop(flood);

        let got = rx
            .recv_timeout(Duration::from_secs(5))
            .expect("the capped line still arrives");
        assert!(
            got.len() as u64 <= super::LONGEST_LINK,
            "read {} bytes, past the cap",
            got.len()
        );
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
