use super::*;
use std::io::Write;
use std::os::unix::fs::PermissionsExt;
use std::sync::mpsc::{Receiver, channel};
use std::sync::{Arc, Barrier};

const SOON: Duration = Duration::from_secs(5);
const QUIET: Duration = Duration::from_millis(200);

fn socket() -> PathBuf {
    let socket = address();
    assert!(
        socket.starts_with(folders::data_dir()),
        "{}",
        socket.display()
    );
    socket
}

fn words(args: &[&str]) -> Vec<String> {
    args.iter().map(|arg| (*arg).to_owned()).collect()
}

fn first(socket: &Path) -> UnixListener {
    match take_turn(socket, &[]) {
        Turn::First(listener) => listener,
        other => panic!("expected the first turn, got {other:?}"),
    }
}

fn heard(listener: UnixListener) -> Receiver<Vec<String>> {
    let (tx, rx) = channel();
    listen(listener, move |args| {
        let _ = tx.send(args);
    });
    rx
}

fn assert_told(socket: &Path, args: &[String]) {
    let turn = take_turn(socket, args);
    assert!(matches!(turn, Turn::Told), "{turn:?}");
}

fn make_folder() {
    std::fs::create_dir_all(folders::data_dir()).expect("the folder");
}

#[test]
fn the_socket_sits_in_the_data_folder_and_fits() {
    let socket = socket();
    assert_eq!(socket.parent(), Some(folders::data_dir().as_path()));
    assert!(socket.as_os_str().len() <= LONGEST_SOCKET_PATH);
    assert!(NAME.len() <= "shell.sock".len(), "{NAME}");
}

#[test]
fn the_second_copy_hands_its_arguments_to_the_first() {
    let socket = socket();
    let rx = heard(first(&socket));

    let sent = words(&[
        "/Applications/Settings",
        "two words",
        "a\ttab",
        "two\nlines\r\n",
        "\"double\" 'single' \\",
        "año ñ 漢字 🐻",
        "",
        "--last",
    ]);
    assert_told(&socket, &sent);

    assert_eq!(rx.recv_timeout(SOON), Ok(sent));
}

#[test]
fn what_was_said_before_hanging_up_is_still_read() {
    let sent = words(&["said", "then gone"]);
    let (mut sender, receiver) = UnixStream::pair().expect("a pair");
    writeln!(sender, "{}", serde_json::json!(sent)).expect("said");
    drop(sender);

    assert_eq!(said_by(receiver), Some(sent));
}

#[test]
fn a_socket_left_behind_does_not_lock_the_next_copy_out() {
    let socket = socket();
    make_folder();
    drop(UnixListener::bind(&socket).expect("a socket"));
    assert!(socket.exists());

    let rx = heard(first(&socket));
    let sent = words(&["after the orphan"]);
    assert_told(&socket, &sent);

    assert_eq!(rx.recv_timeout(SOON), Ok(sent));
}

#[test]
fn a_plain_file_where_the_socket_goes_does_not_lock_the_next_copy_out() {
    let socket = socket();
    make_folder();
    std::fs::write(&socket, b"").expect("a plain file");

    let rx = heard(first(&socket));
    let sent = words(&["after the file"]);
    assert_told(&socket, &sent);

    assert_eq!(rx.recv_timeout(SOON), Ok(sent));
}

#[test]
fn once_a_copy_lets_go_the_next_one_is_first() {
    let socket = socket();
    let _leaving = heard(first(&socket));

    drop(Held(socket.clone()));
    assert!(!socket.exists());

    let rx = heard(first(&socket));
    let sent = words(&["to the second"]);
    assert_told(&socket, &sent);
    assert_eq!(rx.recv_timeout(SOON), Ok(sent));
}

#[test]
fn a_connection_that_says_nothing_does_not_stop_the_next_one() {
    let socket = socket();
    let rx = heard(first(&socket));

    let mute = UnixStream::connect(&socket).expect("a mute connection");
    drop(UnixStream::connect(&socket).expect("a connection closed at once"));
    let sent = words(&["after the silence"]);
    assert_told(&socket, &sent);

    assert_eq!(rx.recv_timeout(SOON), Ok(sent));
    assert!(rx.recv_timeout(QUIET).is_err());
    drop(mute);
}

#[test]
fn the_socket_is_0600_and_its_folder_0700() {
    let socket = socket();
    let folder = folders::data_dir();
    make_folder();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).expect("mode");

    let _listener = first(&socket);

    let mode = |path: &Path| std::fs::metadata(path).expect("there").permissions().mode() & 0o777;
    assert_eq!(mode(&socket), 0o600, "socket {:o}", mode(&socket));
    assert_eq!(mode(&folder), 0o700, "folder {:o}", mode(&folder));
}

#[test]
fn of_the_copies_that_start_at_once_exactly_one_is_first() {
    const COPIES: usize = 4;
    let socket = socket();
    let together = Arc::new(Barrier::new(COPIES));
    let (tx, rx) = channel();

    let copies: Vec<_> = (0..COPIES)
        .map(|nth| {
            let socket = socket.clone();
            let together = Arc::clone(&together);
            let tx = tx.clone();
            std::thread::spawn(move || {
                together.wait();
                match take_turn(&socket, &[nth.to_string()]) {
                    Turn::First(listener) => {
                        listen(listener, move |args| {
                            let _ = tx.send(args);
                        });
                        Some(nth)
                    }
                    Turn::Told => None,
                    Turn::Alone => panic!("copy {nth} was left alone"),
                }
            })
        })
        .collect();
    let firsts: Vec<usize> = copies
        .into_iter()
        .filter_map(|copy| copy.join().expect("a copy"))
        .collect();

    assert_eq!(firsts.len(), 1, "{firsts:?}");
    let mut told: Vec<Vec<String>> = (1..COPIES)
        .map(|_| rx.recv_timeout(SOON).expect("told"))
        .collect();
    told.sort();
    let expected: Vec<Vec<String>> = (0..COPIES)
        .filter(|nth| *nth != firsts[0])
        .map(|nth| vec![nth.to_string()])
        .collect();
    assert_eq!(told, expected);
    assert!(rx.recv_timeout(QUIET).is_err());
}

#[test]
fn without_a_usable_folder_settings_opens_on_its_own() {
    let folder = folders::data_dir();
    std::fs::create_dir_all(folder.parent().expect("a parent")).expect("the parent");
    std::fs::write(&folder, b"").expect("a file where the folder goes");

    let turn = take_turn(&folder.join(NAME), &[]);

    assert!(matches!(turn, Turn::Alone), "{turn:?}");
}
