//! The resident, run as the real binary: a link goes in on the command line, a rule decides, and
//! a stand-in for the browser writes down what it was started with.
//!
//! Nothing here depends on the machine. The data folder is a temporary one (`USERPROFILE` on
//! Windows, `HOME` on macOS), the browser is the binary `fake-browser`, and the socket the
//! resident binds has a name of its own, so a resident already running is never reached.
//! Only the paths with nobody to answer are covered: the picker on screen is not.

// Linux has no resident yet (its `host` is the empty one), so there is nothing to run there.
// Taken out rather than deleted: it comes back with the Linux host.
#![cfg(any(windows, target_os = "macos"))]

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use linkunbound_core::{
    Browser, BrowserConfig, Profile, Rule, RuleSet, Scope, Store, Target, split_args,
};

const FAKE: &str = "fake";
const ON_WINDOWS: bool = cfg!(windows);
// Far above what any run needs: under coverage and mutation a start takes many seconds, and
// the wait ends the moment the condition holds, so a generous bound costs nothing.
const GIVE_UP_AFTER: Duration = Duration::from_secs(120);

/// A world of its own: a data folder, a folder for what the browser writes down, and a socket.
struct Sandbox {
    root: PathBuf,
    residents: Vec<Child>,
}

impl Sandbox {
    fn new() -> Self {
        static NTH: AtomicU32 = AtomicU32::new(0);
        let root = std::env::temp_dir().join(format!(
            "lub-e2e-{}-{}",
            std::process::id(),
            NTH.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("seen")).expect("a folder for what the browser sees");
        std::fs::create_dir_all(root.join("home")).expect("a home");
        Self {
            root,
            residents: Vec::new(),
        }
    }

    /// Where the app keeps its files, by the rule each system gives it.
    fn data(&self) -> PathBuf {
        if cfg!(target_os = "macos") {
            self.root
                .join("home/Library/Application Support/LinkUnbound")
        } else {
            self.root.join("home").join(linkunbound_core::home::HOME)
        }
    }

    fn fake_browser() -> String {
        env!("CARGO_BIN_EXE_fake-browser").to_owned()
    }

    /// The browser and the rules on disk, as settings would have left them.
    fn configure(&self, browser: Browser, rules: Vec<Rule>) {
        self.configure_all(vec![browser], rules);
    }

    /// Several browsers, the way settings keeps them: each rule names one by its id.
    fn configure_all(&self, browsers: Vec<Browser>, rules: Vec<Rule>) {
        let store = Store::at(self.data());
        std::fs::create_dir_all(self.data()).expect("a data folder");
        store
            .save_browsers(&BrowserConfig {
                schema_version: linkunbound_core::SCHEMA_VERSION,
                browsers,
                ..BrowserConfig::default()
            })
            .expect("browsers are saved");
        let mut set = RuleSet::default();
        for rule in rules {
            set.upsert(rule);
        }
        store.save_rules(&set).expect("rules are saved");
    }

    fn command(&self) -> Command {
        self.command_of(Path::new(env!("CARGO_BIN_EXE_linkunbound-shell")))
    }

    fn command_of(&self, program: &Path) -> Command {
        let mut command = Command::new(program);
        command
            .env(NAME, self.socket())
            .env("LINKUNBOUND_FAKE_BROWSER_OUT", self.root.join("seen"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if cfg!(target_os = "macos") {
            command.env("HOME", self.root.join("home"));
        } else {
            command
                .env("USERPROFILE", self.root.join("home"))
                .env("LOCALAPPDATA", self.root.join("home"))
                .env("APPDATA", self.root.join("home"));
        }
        command
    }

    /// A pipe name on Windows, a short path elsewhere: `sun_path` holds barely a hundred bytes.
    fn socket(&self) -> String {
        if ON_WINDOWS {
            format!(
                "lub-e2e-{}",
                self.root.file_name().unwrap().to_string_lossy()
            )
        } else {
            self.root.join("s.sock").to_string_lossy().into_owned()
        }
    }

    /// Where the resident listens: a pipe on Windows, a socket file elsewhere.
    fn bound(&self) -> bool {
        if cfg!(windows) {
            std::path::Path::new(&format!(r"\\.\pipe\{}", self.socket())).exists()
        } else {
            std::path::Path::new(&self.socket()).exists()
        }
    }

    /// The first copy with this link: nothing runs, so it stays as the resident. Returns once it
    /// listens, because a second copy started before that would take its place.
    fn start_resident(&mut self, args: &[&str]) {
        self.start_resident_from(Path::new(env!("CARGO_BIN_EXE_linkunbound-shell")), args);
    }

    fn start_resident_from(&mut self, program: &Path, args: &[&str]) {
        let child = self
            .command_of(program)
            .args(args)
            .spawn()
            .expect("the resident starts");
        self.residents.push(child);
        let deadline = Instant::now() + GIVE_UP_AFTER;
        while !self.bound() {
            assert!(
                Instant::now() < deadline,
                "the resident never started listening"
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    /// Whether the first copy is still there to answer: a resident that fell over leaves no one to
    /// take the next link.
    fn resident_is_alive(&mut self) -> bool {
        self.residents
            .first_mut()
            .is_some_and(|resident| resident.try_wait().expect("the process is there").is_none())
    }

    /// A link from a second copy, which hands it to the resident and leaves.
    fn send(&self, link: &str) {
        let mut second = self
            .command()
            .arg(link)
            .spawn()
            .expect("the second copy starts");
        wait_for_exit(&mut second);
    }

    /// Sends the link and waits for the browser to be started once more, so the next one is
    /// sent after this one was dealt with.
    fn send_and_wait(&self, link: &str, seen_so_far: usize) -> Vec<Vec<String>> {
        self.send(link);
        self.launches(seen_so_far + 1)
    }

    /// What the browser has been started with so far, oldest first, once there are `count` of them.
    fn launches(&self, count: usize) -> Vec<Vec<String>> {
        let deadline = Instant::now() + GIVE_UP_AFTER;
        loop {
            let mut files: Vec<_> = std::fs::read_dir(self.root.join("seen"))
                .expect("the folder is there")
                .filter_map(Result::ok)
                .map(|entry| entry.path())
                .filter(|path| path.extension().is_some_and(|ext| ext == "args"))
                .collect();
            files.sort();
            if files.len() >= count {
                return files
                    .iter()
                    .map(|path| {
                        let raw = std::fs::read(path).expect("a record");
                        let text = String::from_utf8(raw).expect("text");
                        text.split_terminator('\0').map(str::to_owned).collect()
                    })
                    .collect();
            }
            assert!(
                Instant::now() < deadline,
                "the browser was started {} time(s), not {count}",
                files.len()
            );
            std::thread::sleep(Duration::from_millis(50));
        }
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        for resident in &mut self.residents {
            let _ = resident.kill();
            let _ = resident.wait();
        }
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn browser(extra_args: Vec<String>, profiles: Vec<Profile>) -> Browser {
    browser_named(FAKE, extra_args, profiles)
}

fn browser_named(id: &str, extra_args: Vec<String>, profiles: Vec<Profile>) -> Browser {
    Browser {
        id: id.to_owned(),
        name: format!("Fake {id}"),
        exe: Sandbox::fake_browser(),
        profiles,
        extra_args,
        private_flag: Some("--incognito".to_owned()),
        custom: true,
        ..Default::default()
    }
}

fn profile(id: &str, args: &str) -> Profile {
    Profile {
        id: id.to_owned(),
        name: id.to_owned(),
        args: split_args(args),
        ..Default::default()
    }
}

fn rule_for(host: &str, profile: Option<&str>, private: bool) -> Rule {
    rule(Scope::Host(host.to_owned()), FAKE, profile, private)
}

fn rule(scope: Scope, browser_id: &str, profile: Option<&str>, private: bool) -> Rule {
    Rule {
        id: String::new(),
        scope,
        source_app: None,
        target: Target {
            browser_id: browser_id.to_owned(),
            profile_id: profile.map(str::to_owned),
        },
        private,
    }
}

/// A browser that tells itself apart in what it records: its id as the first argument.
fn marked(id: &str) -> Browser {
    browser_named(id, vec![format!("--as={id}")], Vec::new())
}

/// Which of the marked browsers a start was for, and the link it carried.
fn who_and_what(start: &[String]) -> (&str, &str) {
    (
        start[0].strip_prefix("--as=").expect("a marked browser"),
        start.last().expect("the link is last"),
    )
}

fn wait_for_exit(child: &mut Child) {
    let deadline = Instant::now() + GIVE_UP_AFTER;
    while child.try_wait().expect("the process is there").is_none() {
        assert!(
            Instant::now() < deadline,
            "the second copy never left: it became a resident instead of handing the link over"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
fn a_rule_takes_the_link_to_the_browser_with_its_profile_and_private() {
    let mut world = Sandbox::new();
    world.configure(
        browser(
            Vec::new(),
            vec![profile("work", "--profile-directory=Work")],
        ),
        vec![rule_for("example.com", Some("work"), true)],
    );

    world.start_resident(&["https://example.com/a?b=1"]);

    assert_eq!(
        world.launches(1),
        vec![vec![
            "--profile-directory=Work".to_owned(),
            "--incognito".to_owned(),
            "https://example.com/a?b=1".to_owned(),
        ]],
        "the profile's arguments, then the private flag, then the link"
    );
}

#[test]
fn a_link_for_no_rule_never_reaches_the_browser() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );

    // The picker would open for this one, and nobody is there to choose.
    world.start_resident(&["https://elsewhere.test/"]);
    // The links are read in the order they arrive, so once the one with a rule has been
    // answered the one before it has been dealt with, and it left nothing behind.
    let mut second = world
        .command()
        .arg("https://example.com/after")
        .spawn()
        .expect("the second copy starts");
    wait_for_exit(&mut second);

    assert_eq!(
        world.launches(1),
        vec![vec!["https://example.com/after".to_owned()]]
    );
}

const NAME: &str = "LINKUNBOUND_E2E_SOCKET";

/// Plays nothing in a plain run: the test below starts it sandboxed, with a name to hold.
#[test]
fn the_part_a_sandboxed_listener_plays() {
    if std::env::var_os(NAME).is_none() {
        return;
    }
    let _server = linkunbound_shell::single::claim(|_| {}).expect("the name is free");
    std::thread::sleep(GIVE_UP_AFTER);
}

/// Somebody sandboxed got the name first: they are not told, and the link reaches its browser.
#[test]
fn a_link_nobody_trusted_takes_is_opened_by_the_copy_that_brought_it() {
    if !ON_WINDOWS {
        return;
    }
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );
    let copy = world.root.join("sandboxed.exe");
    std::fs::copy(std::env::current_exe().expect("this program"), &copy).expect("a copy");
    let labelled = Command::new("icacls")
        .arg(&copy)
        .args(["/setintegritylevel", "low"])
        .stdout(Stdio::null())
        .status()
        .expect("icacls runs");
    assert!(labelled.success());
    world.start_resident_from(&copy, &["--exact", "the_part_a_sandboxed_listener_plays"]);

    world.send("https://example.com/kept");

    assert_eq!(
        world.launches(1),
        vec![vec!["https://example.com/kept".to_owned()]]
    );
    assert!(world.resident_is_alive());
}

#[test]
fn a_second_start_hands_its_link_to_the_open_resident() {
    let mut world = Sandbox::new();
    world.configure(
        browser(vec!["--new-window".to_owned()], Vec::new()),
        vec![
            rule_for("first.test", None, false),
            rule_for("second.test", None, true),
        ],
    );
    world.start_resident(&["https://first.test/"]);
    // Once the first link has been answered the resident is bound: a second start cannot take its place.
    world.launches(1);

    let mut second = world
        .command()
        .arg("https://second.test/x")
        .spawn()
        .expect("the second copy starts");
    wait_for_exit(&mut second);

    assert_eq!(
        world.launches(2),
        vec![
            vec!["--new-window".to_owned(), "https://first.test/".to_owned()],
            vec![
                "--new-window".to_owned(),
                "--incognito".to_owned(),
                "https://second.test/x".to_owned(),
            ],
        ]
    );
}

/// What a person types into the arguments field, split the way settings splits it, and what a
/// link can carry: none of it may change on the way from the file to the browser.
#[test]
fn the_odd_arguments_reach_the_browser_as_they_were_written() {
    let mut world = Sandbox::new();
    let extra = split_args(
        r#"--user-agent="Mozilla ""5.0"" (X11)" --flag="" --path=C:\Users\O'Brien\AppData "trailing space ""#,
    );
    let in_profile = split_args(r#"--profile-directory="Profile 1" -P "Personal ñ 日本語""#);
    assert_eq!(extra.len(), 4, "the field is split into the four it holds");
    world.configure(
        browser(extra.clone(), vec![profile("odd", "")]),
        vec![rule_for("odd.test", Some("odd"), false)],
    );
    // Its arguments come from the field too, so the file carries what settings would write.
    let store = Store::at(world.data());
    let mut config = store.browsers().expect("browsers are readable");
    config.browsers[0].profiles[0].args = in_profile.clone();
    store.save_browsers(&config).expect("browsers are saved");

    let link = "https://odd.test/a%20b/ñ?q=1&r=2|x=\"y\"#frag";
    world.start_resident(&[link]);

    let mut want = extra;
    want.extend(in_profile);
    want.push(link.to_owned());
    assert_eq!(world.launches(1), vec![want]);
}

/// The five ways a rule can name a link, and the exact address, each to a browser of its own:
/// the ones a link does not fit are sent first, and only the ones that fit reach a browser.
#[test]
fn each_way_a_rule_can_match_a_link_takes_it_to_its_own_browser() {
    let mut world = Sandbox::new();
    let ways = [
        ("url", Scope::Url("https://url.test/exact?x=1".to_owned())),
        ("host", Scope::Host("host.test".to_owned())),
        ("site", Scope::Site("site.test".to_owned())),
        (
            "starts",
            Scope::Prefix("https://starts.test/docs".to_owned()),
        ),
        ("ends", Scope::Suffix("/report.pdf".to_owned())),
        ("contains", Scope::Contains("needle".to_owned())),
    ];
    world.configure_all(
        ways.iter().map(|(id, _)| marked(id)).collect(),
        ways.iter()
            .map(|(id, scope)| rule(scope.clone(), id, None, false))
            .collect(),
    );
    // None of these fits a rule: a different query, a subdomain a host rule does not cover, a
    // folder that only begins like the prefix, a type that is not at the end, a word cut short.
    let misses = [
        "https://url.test/exact?x=2",
        "https://www.host.test/",
        "https://starts.test/docsx/page",
        "https://ends.test/report.pdf/more",
        "https://contains.test/a/needl/b",
    ];
    world.start_resident(&[misses[0]]);
    for miss in &misses[1..] {
        world.send(miss);
    }

    let hits = [
        ("url", "https://URL.test:443/exact?x=1"),
        ("host", "https://host.test/a/b?c=d"),
        ("site", "https://deep.sub.site.test/z"),
        ("starts", "https://starts.test/docs/page?x=1#top"),
        ("ends", "https://ends.test/files/Report.PDF?download=1#p2"),
        ("contains", "https://contains.test/a/NEEDLE/b"),
    ];
    for (done, (_, link)) in hits.iter().enumerate() {
        world.send_and_wait(link, done);
    }

    let started = world.launches(hits.len());
    assert_eq!(started.len(), hits.len(), "nothing but the six that fit");
    for (start, (id, link)) in started.iter().zip(hits) {
        assert_eq!(who_and_what(start), (id, link), "{link}");
    }
}

/// A document on this machine has no host, so only a rule for its type reaches it.
#[test]
fn a_rule_for_a_file_type_takes_a_local_web_document_to_its_browser() {
    let mut world = Sandbox::new();
    world.configure_all(
        vec![marked("type"), marked("any")],
        vec![
            rule(Scope::FileType("html".to_owned()), "type", None, false),
            rule(Scope::Host("page.test".to_owned()), "any", None, false),
        ],
    );
    let page = world.root.join("page.html");
    std::fs::write(&page, "<p>hi</p>").expect("a document");
    let path = page.to_string_lossy().replace('\\', "/");
    let link = format!(
        "file://{}{path}",
        if path.starts_with('/') { "" } else { "/" }
    );

    world.start_resident(&[&link]);

    let started = world.launches(1);
    let (who, opened) = who_and_what(&started[0]);
    assert_eq!(who, "type");
    assert!(
        opened.starts_with("file:///") && opened.ends_with("/page.html"),
        "{opened}"
    );
}

/// What decides between two rules that both fit: the longer piece of text, whatever its kind;
/// then the kind, from the address as a whole down to the site; a rule for every link last.
#[test]
fn the_rule_that_names_the_most_of_the_link_wins_whatever_order_they_were_saved_in() {
    let mut world = Sandbox::new();
    let ranked = [
        ("every", Scope::Any),
        ("site", Scope::Site("prio.test".to_owned())),
        ("host", Scope::Host("www.prio.test".to_owned())),
        ("contains", Scope::Contains("secret".to_owned())),
        (
            "starts",
            Scope::Prefix("https://www.prio.test/app".to_owned()),
        ),
        (
            "url",
            Scope::Url("https://www.prio.test/app/page?exact=1".to_owned()),
        ),
    ];
    // Saved from the narrowest to the widest: being first buys nothing.
    world.configure_all(
        ranked.iter().map(|(id, _)| marked(id)).collect(),
        ranked
            .iter()
            .rev()
            .map(|(id, scope)| rule(scope.clone(), id, None, false))
            .collect(),
    );
    let links = [
        ("every", "https://elsewhere.test/"),
        ("site", "https://other.prio.test/"),
        ("host", "https://www.prio.test/"),
        ("contains", "https://www.prio.test/x/secret"),
        ("starts", "https://www.prio.test/app/page"),
        ("starts", "https://www.prio.test/app/secret"),
        ("url", "https://www.prio.test/app/page?exact=1"),
    ];

    world.start_resident(&[links[0].1]);
    world.launches(1);
    for (done, (_, link)) in links.iter().enumerate().skip(1) {
        world.send_and_wait(link, done);
    }

    let started = world.launches(links.len());
    for (start, (id, link)) in started.iter().zip(links) {
        assert_eq!(who_and_what(start), (id, link), "{link}");
    }
}

/// Two rules as long as each other: the one saved first keeps the link, in either order.
#[test]
fn of_two_rules_as_specific_as_each_other_the_one_saved_first_wins() {
    let mut world = Sandbox::new();
    let pieces = ["aaa", "bbb", "yyy", "xxx"];
    world.configure_all(
        pieces.iter().map(|id| marked(id)).collect(),
        pieces
            .iter()
            .map(|id| rule(Scope::Contains((*id).to_owned()), id, None, false))
            .collect(),
    );

    world.start_resident(&["https://tie.test/bbb/aaa"]);
    world.launches(1);
    world.send_and_wait("https://tie.test/xxx/yyy", 1);

    let started = world.launches(2);
    assert_eq!(who_and_what(&started[0]).0, "aaa", "saved before bbb");
    assert_eq!(
        who_and_what(&started[1]).0,
        "yyy",
        "saved before xxx, though later in the alphabet"
    );
}

#[test]
fn several_browsers_are_told_apart_even_when_their_profiles_share_a_name() {
    let mut world = Sandbox::new();
    let mut first = marked("first");
    first.profiles = vec![profile("work", "--profile-directory=FirstWork")];
    let mut second = marked("second");
    second.profiles = vec![
        profile("home", "--profile-directory=SecondHome"),
        profile("work", "--profile-directory=SecondWork"),
    ];
    world.configure_all(
        vec![first, marked("third"), second],
        vec![
            rule(
                Scope::Host("one.test".to_owned()),
                "first",
                Some("work"),
                false,
            ),
            rule(
                Scope::Host("two.test".to_owned()),
                "second",
                Some("work"),
                false,
            ),
            rule(Scope::Host("three.test".to_owned()), "third", None, true),
        ],
    );

    world.start_resident(&["https://two.test/"]);
    world.launches(1);
    world.send_and_wait("https://three.test/", 1);
    world.send_and_wait("https://one.test/", 2);

    assert_eq!(
        world.launches(3),
        vec![
            vec![
                "--as=second".to_owned(),
                "--profile-directory=SecondWork".to_owned(),
                "https://two.test/".to_owned()
            ],
            vec![
                "--as=third".to_owned(),
                "--incognito".to_owned(),
                "https://three.test/".to_owned()
            ],
            vec![
                "--as=first".to_owned(),
                "--profile-directory=FirstWork".to_owned(),
                "https://one.test/".to_owned()
            ],
        ]
    );
}

/// The browser's own arguments come first, then its profile's, then the private switch, then
/// the link; a rule that asks for neither gets the browser's alone.
#[test]
fn the_arguments_of_the_browser_and_of_the_profile_come_together_in_a_fixed_order() {
    let mut world = Sandbox::new();
    world.configure(
        browser(
            split_args("--new-window --lang=es"),
            vec![profile("work", "--profile-directory=Work --disable-sync")],
        ),
        vec![
            rule_for("all.test", Some("work"), true),
            rule_for("profile.test", Some("work"), false),
            rule_for("private.test", None, true),
            rule_for("plain.test", None, false),
        ],
    );
    let own = ["--new-window", "--lang=es"];
    let with = |more: &[&str], link: &str| -> Vec<String> {
        own.iter()
            .chain(more)
            .chain(&[link])
            .map(|arg| (*arg).to_owned())
            .collect()
    };

    world.start_resident(&["https://all.test/"]);
    world.launches(1);
    world.send_and_wait("https://profile.test/", 1);
    world.send_and_wait("https://private.test/", 2);
    world.send_and_wait("https://plain.test/", 3);

    assert_eq!(
        world.launches(4),
        vec![
            with(
                &["--profile-directory=Work", "--disable-sync", "--incognito"],
                "https://all.test/"
            ),
            with(
                &["--profile-directory=Work", "--disable-sync"],
                "https://profile.test/"
            ),
            with(&["--incognito"], "https://private.test/"),
            with(&[], "https://plain.test/"),
        ]
    );
}

/// A promise the browser cannot keep is never kept some other way: the link is not opened in
/// the browser's default, in a normal window, or anywhere else, and the resident stays up.
#[test]
fn a_rule_that_cannot_be_honoured_starts_nothing_and_leaves_the_resident_up() {
    let mut world = Sandbox::new();
    let mut no_private = marked("no-private");
    no_private.private_flag = None;
    let mut with_profile = marked("with-profile");
    with_profile.profiles = vec![profile("kept", "--profile-directory=Kept")];
    world.configure_all(
        vec![no_private, with_profile, marked("fine")],
        vec![
            rule(
                Scope::Host("gone-browser.test".to_owned()),
                "uninstalled",
                None,
                false,
            ),
            rule(
                Scope::Host("gone-profile.test".to_owned()),
                "with-profile",
                Some("deleted"),
                false,
            ),
            rule(
                Scope::Host("no-private.test".to_owned()),
                "no-private",
                None,
                true,
            ),
            rule(Scope::Host("fine.test".to_owned()), "fine", None, false),
        ],
    );

    world.start_resident(&["https://gone-browser.test/"]);
    world.send("https://gone-profile.test/");
    world.send("https://no-private.test/");
    world.send_and_wait("https://fine.test/", 0);

    assert!(world.resident_is_alive(), "the resident is still there");
    assert_eq!(
        world.launches(1),
        vec![vec![
            "--as=fine".to_owned(),
            "https://fine.test/".to_owned()
        ]],
        "only the rule that could be kept started a browser"
    );
}

/// A browser hidden from the picker is still where a rule can send a link.
#[test]
fn a_hidden_browser_still_takes_the_links_its_rule_names() {
    let mut world = Sandbox::new();
    let mut hidden = marked("hidden");
    hidden.hidden = true;
    world.configure_all(
        vec![hidden],
        vec![rule(
            Scope::Host("quiet.test".to_owned()),
            "hidden",
            None,
            false,
        )],
    );

    world.start_resident(&["https://quiet.test/"]);

    assert_eq!(
        world.launches(1),
        vec![vec![
            "--as=hidden".to_owned(),
            "https://quiet.test/".to_owned()
        ]]
    );
}

/// With nothing on disk, or what cannot be read, no rule can speak: the link waits for a person
/// at the picker, nothing is started, and the next link finds the resident still listening.
#[test]
fn without_a_configuration_the_resident_starts_nothing_and_keeps_listening() {
    let mut world = Sandbox::new();

    world.start_resident(&["https://example.com/first"]);
    world.send("https://example.com/second");
    assert!(world.resident_is_alive());

    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("repaired.test", None, false)],
    );
    world.send_and_wait("https://repaired.test/third", 0);

    assert_eq!(
        world.launches(1),
        vec![vec!["https://repaired.test/third".to_owned()]],
        "the two before the configuration started nothing"
    );
}

#[test]
fn rules_that_cannot_be_read_start_nothing_and_leave_the_resident_up() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );
    let rules = world.data().join("rules.json");
    std::fs::write(&rules, "{ this is not json ").expect("a damaged file");

    world.start_resident(&["https://example.com/first"]);
    world.send("https://example.com/second");
    assert!(world.resident_is_alive());

    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("repaired.test", None, false)],
    );
    world.send_and_wait("https://repaired.test/third", 0);

    assert_eq!(
        world.launches(1),
        vec![vec!["https://repaired.test/third".to_owned()]]
    );
}

#[test]
fn browsers_that_cannot_be_read_leave_a_rule_with_nowhere_to_go() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );
    std::fs::write(world.data().join("browsers.json"), "\u{0}\u{0}garbage")
        .expect("a damaged file");

    world.start_resident(&["https://example.com/first"]);
    world.send("https://example.com/second");
    assert!(world.resident_is_alive());

    // The repair names a browser of its own: the resident handles the first link on its own time,
    // and one that reads the repaired browsers beside the old rule must still find nowhere to go.
    world.configure(
        browser_named("repaired", Vec::new(), Vec::new()),
        vec![rule(
            Scope::Host("repaired.test".to_owned()),
            "repaired",
            None,
            false,
        )],
    );
    world.send_and_wait("https://repaired.test/third", 0);

    assert_eq!(
        world.launches(1),
        vec![vec!["https://repaired.test/third".to_owned()]]
    );
}

/// The rules are read again for every link, so what settings saves while the resident runs
/// applies to the next one: a rule retargeted, a rule added, a rule taken away.
#[test]
fn a_rule_edited_while_the_resident_runs_applies_to_the_next_link() {
    let mut world = Sandbox::new();
    let browsers = vec![marked("old"), marked("new")];
    world.configure_all(
        browsers.clone(),
        vec![rule(
            Scope::Host("moving.test".to_owned()),
            "old",
            None,
            false,
        )],
    );
    world.start_resident(&["https://moving.test/1"]);
    world.launches(1);

    world.configure_all(
        browsers.clone(),
        vec![rule(
            Scope::Host("moving.test".to_owned()),
            "new",
            None,
            false,
        )],
    );
    world.send_and_wait("https://moving.test/2", 1);

    world.configure_all(
        browsers.clone(),
        vec![
            rule(Scope::Host("moving.test".to_owned()), "new", None, false),
            rule(Scope::Host("added.test".to_owned()), "old", None, true),
        ],
    );
    world.send_and_wait("https://added.test/3", 2);

    world.configure_all(
        browsers,
        vec![rule(
            Scope::Host("added.test".to_owned()),
            "old",
            None,
            true,
        )],
    );
    world.send("https://moving.test/4");
    world.send_and_wait("https://added.test/5", 3);

    let started = world.launches(4);
    let seen: Vec<(&str, &str)> = started.iter().map(|start| who_and_what(start)).collect();
    assert_eq!(
        seen,
        vec![
            ("old", "https://moving.test/1"),
            ("new", "https://moving.test/2"),
            ("old", "https://added.test/3"),
            ("old", "https://added.test/5"),
        ],
        "the fourth link, after its rule was taken away, started nothing"
    );
}

/// The rule reads the host as the browser will resolve it, and the browser still gets the link
/// as it was written: spaces, accents and capitals are not rewritten on the way.
#[test]
fn a_link_with_spaces_or_unicode_reaches_the_browser_untouched() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![
            rule_for("xn--mnchen-3ya.de", None, false),
            rule_for("spaces.test", None, false),
        ],
    );
    let spaced = "https://spaces.test/a folder/a file.html?q=two words#a b";
    let unicode = "https://MÜNCHEN.de/straße/日本語?名前=値";

    world.start_resident(&[spaced]);
    world.launches(1);
    world.send_and_wait(unicode, 1);

    assert_eq!(
        world.launches(2),
        vec![vec![spaced.to_owned()], vec![unicode.to_owned()]]
    );
}

/// Two arguments after the program are one link split by a separator, and are joined by a space.
#[test]
fn the_pieces_of_a_link_split_across_arguments_are_joined_with_a_space() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("split.test", None, false)],
    );

    world.start_resident(&["https://split.test/a", "b"]);

    assert_eq!(
        world.launches(1),
        vec![vec!["https://split.test/a b".to_owned()]]
    );
}

/// The wrapper is opened and the rule is read against what is inside, so a link a mail scanner
/// rewrote still reaches the browser its real destination is ruled to.
#[test]
fn a_link_wrapped_by_a_mail_scanner_is_opened_for_what_is_inside() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );

    world.start_resident(&[
        "https://eur01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fexample.com%2Fa%3Fb%3D1&data=x&reserved=0",
    ]);

    assert_eq!(
        world.launches(1),
        vec![vec!["https://example.com/a?b=1".to_owned()]]
    );
}

#[test]
fn a_link_handed_over_by_edge_or_by_our_own_scheme_is_opened_as_the_web_address_it_carries() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );

    world.start_resident(&["microsoft-edge:https://example.com/one"]);
    world.launches(1);
    world.send_and_wait("microsoft-edge-https://example.com/two", 1);
    world.send_and_wait("linkunbound://open?url=https://example.com/three", 2);
    let seen = world.send_and_wait("tabear://open?url=https://example.com/four", 3);

    let opened: Vec<&str> = seen
        .iter()
        .map(|start| start.last().unwrap().as_str())
        .collect();
    assert_eq!(
        opened,
        [
            "https://example.com/one",
            "https://example.com/two",
            "https://example.com/three",
            "https://example.com/four"
        ]
    );
}

#[test]
fn what_is_not_a_web_address_never_reaches_the_browser_and_does_not_stop_the_next_link() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule(Scope::Any, FAKE, None, false)],
    );

    world.start_resident(&["javascript:alert(1)"]);
    for refused in [
        "ftp://example.com/file",
        "--remote-debugging-port=1",
        "linkunbound://open?url=ftp://example.com/",
    ] {
        world.send(refused);
    }
    let seen = world.send_and_wait("https://example.com/after", 0);

    assert_eq!(seen, vec![vec!["https://example.com/after".to_owned()]]);
    assert!(world.resident_is_alive());
}

#[test]
fn the_host_of_a_link_is_matched_whatever_its_case_and_the_link_reaches_the_browser_as_written() {
    let mut world = Sandbox::new();
    world.configure(
        browser(Vec::new(), Vec::new()),
        vec![rule_for("example.com", None, false)],
    );

    world.start_resident(&["https://EXAMPLE.com:8443/Path?Q=1"]);
    let seen = world.launches(1);

    assert_eq!(
        seen,
        vec![vec!["https://EXAMPLE.com:8443/Path?Q=1".to_owned()]]
    );
}

/// Reads the picker as a screen reader does, presses the right arrow once the picker has the front,
/// and says where the focus went. The console the tests run in would dispute the front, so it is
/// minimised meanwhile; every change of the front is said with its time.
const READ_THE_PICKER: &str = r#"
param([int]$Resident)
$ErrorActionPreference = 'Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -IgnoreWarnings -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;

public static class Screen {
    delegate bool Each(IntPtr window, IntPtr extra);
    [DllImport("user32.dll")] static extern bool EnumWindows(Each each, IntPtr extra);
    [DllImport("user32.dll")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr window, out int process);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr window, StringBuilder name, int most);
    [DllImport("user32.dll")] static extern bool GetWindowRect(IntPtr window, int[] edges);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr window);
    [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr window, int how);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint what, UIntPtr extra);

    static readonly Stopwatch clock = Stopwatch.StartNew();
    static readonly List<string> log = new List<string>();
    static int resident;
    static string last = "";

    public static void Watch(int process) {
        resident = process;
        var thread = new Thread(Look);
        thread.IsBackground = true;
        thread.Start();
    }

    public static void Say(string what) {
        lock (log) {
            if (what != last) log.Add(clock.ElapsedMilliseconds + " ms " + what);
            last = what;
        }
    }

    public static string[] Said() {
        lock (log) { return log.ToArray(); }
    }

    // The bear's own windows are smaller than the sheet, and the rest of the resident's are hidden.
    public static IntPtr Picker() {
        var found = IntPtr.Zero;
        EnumWindows(delegate(IntPtr window, IntPtr extra) {
            int process;
            GetWindowThreadProcessId(window, out process);
            var edges = new int[4];
            if (process != resident || !IsWindowVisible(window) || !GetWindowRect(window, edges)) return true;
            if (edges[3] - edges[1] < 200) return true;
            found = window;
            return false;
        }, IntPtr.Zero);
        return found;
    }

    public static string Front() {
        var front = GetForegroundWindow();
        if (front == IntPtr.Zero) return "nobody";
        int process;
        GetWindowThreadProcessId(front, out process);
        var name = new StringBuilder(128);
        GetClassName(front, name, name.Capacity);
        var of = "gone";
        try { of = Process.GetProcessById(process).ProcessName; } catch (Exception) { }
        return of + " " + process + " " + name;
    }

    static void Look() {
        IntPtr wasFront = new IntPtr(-1), wasPicker = new IntPtr(-1);
        while (true) {
            IntPtr front = GetForegroundWindow(), picker = Picker();
            if (front != wasFront || picker != wasPicker) {
                Say("picker " + (picker == IntPtr.Zero ? "away" : picker == front ? "in front" : "up, not in front") + "; front " + Front());
            }
            wasFront = front;
            wasPicker = picker;
            Thread.Sleep(5);
        }
    }
}
'@

$automation = [System.Windows.Automation.AutomationElement]
$selection = [System.Windows.Automation.SelectionItemPattern]::Pattern
$any = [System.Windows.Automation.Condition]::TrueCondition

function Wait-For($seconds, $what) {
    $clock = [System.Diagnostics.Stopwatch]::StartNew()
    do {
        $got = & $what
        if ($got) { return $got }
        Start-Sleep -Milliseconds 20
    } while ($clock.Elapsed.TotalSeconds -lt $seconds)
}

function Read-Picker {
    try {
        foreach ($one in $automation::FromHandle([Screen]::Picker()).FindAll('Descendants', $any)) {
            $pattern = $null
            $selected = $one.TryGetCurrentPattern($selection, [ref]$pattern) -and $pattern.Current.IsSelected
            [pscustomobject]@{
                Element = $one
                Kind = $one.Current.ControlType.ProgrammaticName
                Name = $one.Current.Name
                Selected = $selected
                Focused = $one.Current.HasKeyboardFocus
            }
        }
    } catch {
        # An element that vanished mid-walk: whoever asked reads the tree again.
        [Screen]::Say("read cut short: $_")
    }
}

function Read-Rows { @(Read-Picker | Where-Object Kind -eq 'ControlType.ListItem') }

function Say-Rows($when, $rows) {
    [Screen]::Say("$when, front $([Screen]::Front())")
    foreach ($row in $rows) { [Screen]::Say("  $($row.Name) selected=$($row.Selected) focused=$($row.Focused)") }
}

function Test-Front {
    $picker = [Screen]::Picker()
    $picker -ne [IntPtr]::Zero -and $picker -eq [Screen]::GetForegroundWindow()
}

# Past the half second in which the picker takes the front back by itself, twice in a row.
function Test-Holds {
    Wait-For 2 {
        if (Test-Front) { Start-Sleep -Milliseconds 100; Test-Front }
    }
}

$ways = [ordered]@{
    'with nobody else in the way' = { }
    'by the focus of UI Automation' = { $automation::FromHandle([Screen]::Picker()).SetFocus() }
    'by SetForegroundWindow' = { [void][Screen]::SetForegroundWindow([Screen]::Picker()) }
}
function Win-Front($way) {
    try { if (-not (Test-Front)) { & $ways[$way] } } catch { [Screen]::Say("$way refused: $_") }
}

$read = $false
$console = [Screen]::GetForegroundWindow()
[Screen]::Say("in front at first: $([Screen]::Front())")
[void][Screen]::ShowWindow($console, 6)
Start-Sleep -Milliseconds 500
[Screen]::Say("in front once minimised: $([Screen]::Front())")
[Screen]::Watch($Resident)
try {
    foreach ($way in $ways.Keys) {
        [Screen]::Say("--- $way")
        'SEND'
        if (-not (Wait-For 20 { [Screen]::Picker() -ne [IntPtr]::Zero })) { [Screen]::Say('no picker came'); continue }
        Win-Front $way
        if (-not $read) {
            $seen = Wait-For 10 { $all = @(Read-Picker); if (@($all | Where-Object Kind -eq 'ControlType.ListItem').Count) { , $all } }
            foreach ($one in $seen) { "{0}`t{1}`t{2}`t{3}" -f $one.Kind, $one.Name, $one.Selected, $one.Focused }
            $read = @($seen).Count -gt 0
        }
        Start-Sleep -Milliseconds 600
        Win-Front $way
        if (-not (Test-Holds)) { "NEVER`t$way" }
        else {
            $before = Read-Rows
            Say-Rows 'before the arrow' $before
            if (Test-Front) {
                foreach ($what in 1, 3) { [Screen]::keybd_event(0x27, 0x4D, $what, [UIntPtr]::Zero) }
                [Screen]::Say('arrow pressed')
                $began = @($before | Where-Object Focused)
                $moved = Wait-For 5 { $now = Read-Rows; if (@($now | Where-Object { $_.Focused -and $_.Name -ne $before[0].Name }).Count) { , $now } }
                $after = if ($moved) { $moved } else { Read-Rows }
                Say-Rows 'after the arrow' $after
                if (Test-Front) {
                    "HELD`t$way"
                    "BEGAN`t$(@($began | ForEach-Object Name) -join ',')"
                    "SELECTED`t$(@($after | Where-Object Selected | ForEach-Object Name) -join ',')"
                    "FOCUS`t$(@($after | Where-Object Focused | ForEach-Object Name) -join ',')"
                    break
                }
            }
            "LOST`t$way"
        }
        $close = @(Read-Picker | Where-Object Kind -eq 'ControlType.Button')
        if ($close.Count -gt 1) {
            try { $close[1].Element.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke() } catch { }
            [void](Wait-For 3 { [Screen]::Picker() -eq [IntPtr]::Zero })
        }
    }
} finally {
    [void][Screen]::ShowWindow($console, 4)
}
[Screen]::Said()
"#;

#[test]
fn a_screen_reader_finds_the_browsers_of_the_picker_and_follows_the_arrows() {
    if !ON_WINDOWS {
        return;
    }
    let mut world = Sandbox::new();
    let ids = ["alpha", "beta", "gamma"];
    world.configure_all(ids.iter().map(|id| marked(id)).collect(), Vec::new());
    let script = world.root.join("read-the-picker.ps1");
    std::fs::write(&script, READ_THE_PICKER).expect("the script is written");
    world.start_resident(&[linkunbound_core::HUSHED]);

    let mut reader = Command::new("powershell.exe")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
        ])
        .arg("-File")
        .arg(&script)
        .arg(world.residents[0].id().to_string())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .expect("powershell runs");
    let mut output = String::new();
    for line in BufReader::new(reader.stdout.take().expect("its output")).lines() {
        let line = line.expect("text");
        if line == "SEND" {
            world.send("https://example.com/read");
        }
        output.push_str(&line);
        output.push('\n');
    }
    reader.wait().expect("the script ends");
    let lines: Vec<Vec<&str>> = output
        .lines()
        .map(|line| line.split('\t').collect())
        .collect();
    let of_kind = |kind: &str| -> Vec<&Vec<&str>> {
        lines
            .iter()
            .filter(|line| line.len() == 4 && line[0] == format!("ControlType.{kind}"))
            .collect()
    };

    let items = of_kind("ListItem");
    for id in ids {
        let name = format!("Fake {id}");
        assert!(
            items.iter().any(|item| item[1] == name),
            "no list item for {name}:\n{output}"
        );
    }
    assert_eq!(items[0][2], "True", "the first is selected:\n{output}");
    assert!(
        of_kind("RadioButton").iter().any(|one| one[2] == "True"),
        "a reach is selected:\n{output}"
    );
    assert!(!of_kind("CheckBox").is_empty(), "no switch:\n{output}");
    assert!(of_kind("Button").len() >= 2, "no buttons:\n{output}");
    let some = |what: &str| lines.iter().any(|line| line[0] == what);
    assert!(
        some("HELD") || some("LOST"),
        "the picker never reached the front, which says nothing of the focus:\n{output}"
    );
    assert!(
        some("HELD"),
        "the picker lost the front around the arrow, which says nothing of the focus:\n{output}"
    );
    for (what, name) in [
        ("BEGAN", "Fake alpha"),
        ("SELECTED", "Fake beta"),
        ("FOCUS", "Fake beta"),
    ] {
        assert!(
            lines.contains(&vec![what, name]),
            "the picker held the front and the focus did not follow, {what} is not {name}:\n{output}"
        );
    }
}
