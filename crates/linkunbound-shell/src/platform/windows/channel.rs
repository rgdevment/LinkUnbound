use crate::platform::{Channel, Current};
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, Name, ToNsName};

/// Pipe names are machine-wide: the SID and the session keep two accounts and two sign-ins apart.
fn pipe_name(sid: Option<&str>, session: Option<u32>) -> String {
    let user = sid.map_or_else(
        || std::env::var("USERNAME").unwrap_or_else(|_| "default".to_owned()),
        str::to_owned,
    );
    match session {
        Some(session) => format!("linkunbound-{user}-{session}.sock"),
        None => format!("linkunbound-{user}.sock"),
    }
}

fn guarded<'a>(options: ListenerOptions<'a>, sid: Option<String>) -> Option<ListenerOptions<'a>> {
    use interprocess::os::windows::local_socket::ListenerOptionsExt;
    use interprocess::os::windows::security_descriptor::SecurityDescriptor;
    let sid = sid?;
    let sddl = format!("O:{sid}D:(A;;GA;;;SY)(A;;GA;;;{sid})S:(ML;;NW;;;LW)");
    let wide = widestring::U16CString::from_str(&sddl).ok()?;
    let descriptor = SecurityDescriptor::deserialize(&wide).ok()?;
    Some(options.security_descriptor(descriptor))
}

impl Channel for Current {
    type Room = ();

    fn address(&self) -> String {
        pipe_name(
            linkunbound_win::current_user_sid().as_deref(),
            linkunbound_win::current_session(),
        )
    }

    fn named<'a>(&self, socket: &'a str) -> Option<Name<'a>> {
        socket.to_ns_name::<GenericNamespaced>().ok()
    }

    fn room(&self, _socket: &str) -> Option<()> {
        Some(())
    }

    fn only_this_user<'a>(&self, options: ListenerOptions<'a>) -> Option<ListenerOptions<'a>> {
        guarded(options, linkunbound_win::current_user_sid())
    }

    fn opened(&self, _socket: &str) {}

    /// Written by hand: it opens for identification only, and asks who listens before it tells.
    fn hand_over_at(&self, socket: &str, url: &str) -> bool {
        linkunbound_win::write_line_to_pipe(&format!(r"\\.\pipe\{socket}"), &url.replace('\n', ""))
    }
}

#[cfg(test)]
pub fn scratch(name: &str) -> String {
    format!("linkunbound-test-{name}-{}.sock", std::process::id())
}

#[cfg(test)]
mod tests {
    use super::scratch;
    use crate::platform::{Channel, Current};

    #[test]
    fn the_pipe_is_named_after_the_account_and_the_session_not_the_user_name() {
        assert_eq!(
            super::pipe_name(Some("S-1-5-21-1-2-3-1001"), Some(2)),
            "linkunbound-S-1-5-21-1-2-3-1001-2.sock"
        );
        assert_ne!(
            super::pipe_name(Some("S-1-5-21-1-2-3-1001"), Some(1)),
            super::pipe_name(Some("S-1-5-21-1-2-3-1001"), Some(2)),
            "one account signed in twice keeps two residents apart"
        );
        assert!(Current.address().starts_with("linkunbound-S-1-"));
    }

    #[test]
    fn a_pipe_this_user_does_not_own_is_not_handed_the_link() {
        use interprocess::local_socket::{GenericNamespaced, ListenerOptions, ToNsName};
        use interprocess::os::windows::local_socket::ListenerOptionsExt;
        use interprocess::os::windows::security_descriptor::SecurityDescriptor;

        let name = scratch("squatted");
        let wide = widestring::U16CString::from_str("O:BAD:(A;;GA;;;WD)").expect("sddl");
        let descriptor = SecurityDescriptor::deserialize(&wide).expect("descriptor");
        let Ok(_squatter) = ListenerOptions::new()
            .name(
                name.as_str()
                    .to_ns_name::<GenericNamespaced>()
                    .expect("a name"),
            )
            .security_descriptor(descriptor)
            .create_sync()
        else {
            assert!(
                std::env::var_os("GITHUB_ACTIONS").is_none(),
                "CI runs elevated, so the squatter must be created there"
            );
            eprintln!("skipped: not elevated, no pipe owned by another account");
            return;
        };
        assert!(!Current.hand_over_at(&name, "https://example.test/"));
    }

    const PART: &str = "LINKUNBOUND_TEST_PART";
    const SENT: &str = "https://example.test/from-below";

    /// This same test program, sandboxed: Windows starts a program labelled low at that level.
    fn sandboxed(name: &str, part: &str) -> (tempfile::TempDir, std::process::Child) {
        let dir = tempfile::tempdir().expect("a folder");
        let copy = dir.path().join("sandboxed.exe");
        std::fs::copy(std::env::current_exe().expect("this program"), &copy).expect("a copy");
        let labelled = std::process::Command::new("icacls")
            .arg(&copy)
            .args(["/setintegritylevel", "low"])
            .stdout(std::process::Stdio::null())
            .status()
            .expect("icacls runs");
        assert!(labelled.success());
        let child = std::process::Command::new(&copy)
            .args(["--exact", "--nocapture"])
            .arg("platform::windows::channel::tests::the_part_a_sandboxed_copy_plays")
            .env(PART, format!("{part}:{name}"))
            .stdout(std::process::Stdio::piped())
            .spawn()
            .expect("the sandboxed copy starts");
        (dir, child)
    }

    fn says(child: &mut std::process::Child, wanted: &str) -> bool {
        use std::io::BufRead as _;
        let out = child.stdout.as_mut().expect("piped");
        std::io::BufReader::new(out)
            .lines()
            .map_while(Result::ok)
            .any(|line| line.contains(wanted))
    }

    /// Plays nothing in a plain run: only the two tests below start it with a part.
    #[test]
    fn the_part_a_sandboxed_copy_plays() {
        let Ok(part) = std::env::var(PART) else {
            return;
        };
        match part.split_once(':').expect("a part and a name") {
            ("listens", name) => {
                let _server = crate::single::claim_at(&Current, name, |_| println!("told"))
                    .expect("the name is free");
                println!("listening");
                std::thread::sleep(std::time::Duration::from_secs(60));
            }
            (_, name) => println!("handed over: {}", Current.hand_over_at(name, SENT)),
        }
    }

    #[test]
    fn a_link_is_not_handed_down_to_a_sandboxed_listener() {
        let name = scratch("below");
        let (_dir, mut child) = sandboxed(&name, "listens");
        assert!(says(&mut child, "listening"));
        let handed = Current.hand_over_at(&name, "https://example.test/");
        let _ = child.kill();
        let _ = child.wait();
        assert!(!handed);
    }

    #[test]
    fn a_sandboxed_copy_still_hands_its_link_up_to_the_resident() {
        let name = scratch("above");
        let (tx, rx) = std::sync::mpsc::channel();
        let _server = crate::single::claim_at(&Current, &name, move |url| {
            let _ = tx.send(url);
        })
        .expect("the name is free");
        let (_dir, mut child) = sandboxed(&name, "hands");
        assert!(says(&mut child, "handed over: true"));
        let _ = child.wait();
        assert_eq!(
            rx.recv_timeout(std::time::Duration::from_secs(5))
                .as_deref(),
            Ok(SENT)
        );
    }

    #[test]
    fn a_channel_that_cannot_be_guarded_is_not_opened() {
        use interprocess::local_socket::{GenericNamespaced, ListenerOptions, ToNsName};

        let name = scratch("guard");
        let named = name.to_ns_name::<GenericNamespaced>().expect("a name");
        assert!(
            super::guarded(ListenerOptions::new().name(named.clone()), None).is_none(),
            "no account to name means no channel"
        );
        assert!(
            super::guarded(
                ListenerOptions::new().name(named.clone()),
                Some("not-a-sid".to_owned())
            )
            .is_none(),
            "a descriptor the system refuses means no channel"
        );
        assert!(
            super::guarded(
                ListenerOptions::new().name(named),
                linkunbound_win::current_user_sid()
            )
            .is_some(),
            "this account's own sid builds one"
        );
    }
}
