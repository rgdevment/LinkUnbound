//! The resident, run as the real binary: a link goes in on the command line, a rule decides, and
//! a stand-in for the browser writes down what it was started with.
//!
//! Nothing here depends on the machine. The data folder is a temporary one (`LOCALAPPDATA` on
//! Windows, `HOME` on macOS), the browser is the binary `fake-browser`, and the socket the
//! resident binds has a name of its own, so a resident already running is never reached.
//! Only the paths with nobody to answer are covered: the picker on screen is not.

// Linux has no resident yet (its `host` is the empty one), so there is nothing to run there.
// Taken out rather than deleted: it comes back with the Linux host.
#![cfg(any(windows, target_os = "macos"))]

use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{Duration, Instant};

use linkunbound_core::{
    Browser, BrowserConfig, Profile, Rule, RuleSet, Scope, Store, Target, split_args,
};

const FAKE: &str = "fake";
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
        let base = if cfg!(target_os = "macos") {
            self.root.join("home/Library/Application Support")
        } else {
            self.root.join("home")
        };
        base.join("LinkUnbound")
    }

    fn fake_browser() -> String {
        env!("CARGO_BIN_EXE_fake-browser").to_owned()
    }

    /// The browser and the rules on disk, as settings would have left them.
    fn configure(&self, browser: Browser, rules: Vec<Rule>) {
        let store = Store::at(self.data());
        std::fs::create_dir_all(self.data()).expect("a data folder");
        store
            .save_browsers(&BrowserConfig {
                schema_version: linkunbound_core::SCHEMA_VERSION,
                browsers: vec![browser],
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
        let mut command = Command::new(env!("CARGO_BIN_EXE_linkunbound-shell"));
        command
            .env("LINKUNBOUND_E2E_SOCKET", self.socket())
            .env("LINKUNBOUND_FAKE_BROWSER_OUT", self.root.join("seen"))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if cfg!(target_os = "macos") {
            command.env("HOME", self.root.join("home"));
        } else {
            command
                .env("LOCALAPPDATA", self.root.join("home"))
                .env("APPDATA", self.root.join("home"));
        }
        command
    }

    /// A pipe name on Windows, a short path elsewhere: `sun_path` holds barely a hundred bytes.
    fn socket(&self) -> String {
        if cfg!(windows) {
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
        let child = self
            .command()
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
    Browser {
        id: FAKE.to_owned(),
        name: "Fake".to_owned(),
        exe: Sandbox::fake_browser(),
        profiles,
        extra_args,
        private_flag: Some("--incognito".to_owned()),
        icon_path: None,
        custom: true,
        hidden: false,
        keys: Default::default(),
        hidden_profiles: Default::default(),
        profile_order: Default::default(),
    }
}

fn profile(id: &str, args: &str) -> Profile {
    Profile {
        id: id.to_owned(),
        name: id.to_owned(),
        args: split_args(args),
    }
}

fn rule_for(host: &str, profile: Option<&str>, private: bool) -> Rule {
    Rule {
        id: format!("rule-{host}"),
        scope: Scope::Host(host.to_owned()),
        source_app: None,
        target: Target {
            browser_id: FAKE.to_owned(),
            profile_id: profile.map(str::to_owned),
        },
        private,
    }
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
