//! What settings leaves on disk: the same steps a person takes, ending in the same two files.
//! The files are kept in `tests/config`; a change that moves one is a change of what users have
//! on disk, and shows here. `LINKUNBOUND_BLESS=1` writes them anew.

use std::path::{Path, PathBuf};

use linkunbound_core::{Store, Target};

use crate::editing::{
    Edit, added, edited, hidden_in, profile_hidden_in, profiles_ordered_in, without,
};
use crate::rules::{add_in, edit_in, retarget_in};
use crate::tests::detected;
use crate::{keep_in, ordered};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("lub-snapshot-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("a folder");
    dir
}

/// The file as it was written, with the line ends the repository keeps.
fn matches_snapshot(written: &Path, snapshot: &str, kept: &str) {
    let now = std::fs::read_to_string(written).expect("the file was written");
    if std::env::var_os("LINKUNBOUND_BLESS").is_some() {
        let at = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/config")
            .join(kept);
        std::fs::write(at, &now).expect("a snapshot");
        return;
    }
    // An editor that keeps a final newline (`.editorconfig`) must not move a snapshot.
    let plain = |text: &str| text.replace("\r\n", "\n").trim_end_matches('\n').to_owned();
    assert_eq!(
        plain(&now),
        plain(snapshot),
        "{kept} changed: what settings writes is not what it wrote"
    );
}

fn target(browser: &str, profile: Option<&str>) -> Target {
    Target {
        browser_id: browser.to_owned(),
        profile_id: profile.map(str::to_owned),
    }
}

fn typed(name: &str, exe: &str, args: &str, private: Option<&str>) -> Edit {
    Edit {
        name: name.to_owned(),
        exe: exe.to_owned(),
        args: args.to_owned(),
        private_flag: private.map(str::to_owned),
        icon_path: None,
        keys: Default::default(),
    }
}

#[test]
fn creating_editing_retargeting_and_deleting_rules_leaves_the_same_rules_file() {
    let dir = scratch("rules");
    let store = Store::at(&dir);
    let mut work = detected("chrome");
    work.profiles.push(linkunbound_core::Profile {
        id: "Profile 1".to_owned(),
        name: "Work".to_owned(),
        ..Default::default()
    });
    let mut no_private = detected("plain");
    no_private.private_flag = None;
    let browsers = vec![work, detected("firefox"), no_private];

    for (kind, value, to, profile, private) in [
        (
            "host",
            "https://docs.google.com/x",
            "chrome",
            Some("Profile 1"),
            false,
        ),
        ("site", "example.co.uk", "firefox", None, true),
        (
            "prefix",
            "https://github.com/enterprise1/",
            "chrome",
            Some("Default"),
            false,
        ),
        ("suffix", " /Report.PDF ", "firefox", None, false),
        ("contains", "Needle", "chrome", None, true),
        ("url", "https://a.test/exact?x=1", "firefox", None, false),
        ("app", "Slack.exe", "firefox", None, false),
    ] {
        add_in(&store, &browsers, kind, value, target(to, profile), private)
            .unwrap_or_else(|why| panic!("{kind}: {why}"));
    }
    assert_eq!(
        add_in(
            &store,
            &browsers,
            "host",
            "docs.google.com",
            target("firefox", None),
            false
        ),
        Err("ruleExists".to_owned()),
        "the same cover is never added twice"
    );
    assert_eq!(
        add_in(
            &store,
            &browsers,
            "host",
            "x.test",
            target("plain", None),
            true
        ),
        Err("rulePrivateImpossible".to_owned())
    );

    edit_in(
        &store,
        &browsers,
        "site:example.co.uk",
        "site",
        "example.org",
        target("chrome", None),
        false,
    )
    .expect("edited in place, keeping its place in the order");
    retarget_in(
        &store,
        &browsers,
        "host:docs.google.com",
        target("firefox", None),
    )
    .expect("pointed elsewhere");
    assert_eq!(
        retarget_in(
            &store,
            &browsers,
            "host:docs.google.com",
            target("gone", None)
        ),
        Err("browserGone".to_owned())
    );
    assert!(
        store
            .edit_rules(|rules| rules.remove("contains:needle"))
            .expect("saved")
    );
    assert!(
        !store
            .edit_rules(|rules| rules.remove("contains:needle"))
            .expect("nothing to save")
    );

    matches_snapshot(
        &dir.join("rules.json"),
        include_str!("../../tests/config/rules.json"),
        "rules.json",
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn adding_editing_hiding_ordering_and_removing_browsers_leaves_the_same_browsers_file() {
    let dir = scratch("browsers");
    let store = Store::at(&dir);
    let exists = |_: &str| true;
    let mut chrome = detected("chrome");
    chrome.profiles.push(linkunbound_core::Profile {
        id: "Profile 1".to_owned(),
        name: "Work".to_owned(),
        ..Default::default()
    });
    let mut all = vec![chrome, detected("firefox")];

    all = added(
        all,
        typed(
            "Mine",
            r"C:\Apps\mine.exe",
            r#"--new-window --lang="es ES""#,
            Some("--private"),
        ),
        exists,
    )
    .expect("added");
    all = added(
        all,
        typed("Second", r"C:\Apps\second.exe", "", None),
        exists,
    )
    .expect("added");
    all = edited(
        all,
        "custom-2",
        typed("Second renamed", r"C:\Apps\second2.exe", "-x", None),
        exists,
    )
    .expect("edited");
    all = edited(
        all,
        "firefox",
        typed("Fox", "ignored.exe", "--kiosk", None),
        exists,
    )
    .expect("a detected one is renamed, never moved");
    all = hidden_in(all, "firefox", true).expect("hidden");
    all = profile_hidden_in(all, "chrome", "Default", true).expect("a profile hidden");
    all = profiles_ordered_in(all, "chrome", &["Profile 1".to_owned()]).expect("profiles ordered");
    all = ordered(all, &["custom-2".to_owned(), "custom-1".to_owned()]);
    all = without(all, "custom-1").expect("one of mine is removed");
    assert_eq!(
        without(all.clone(), "chrome"),
        Err("browserNotYours".to_owned())
    );
    keep_in(&store, all).expect("saved");

    matches_snapshot(
        &dir.join("browsers.json"),
        include_str!("../../tests/config/browsers.json"),
        "browsers.json",
    );
    let _ = std::fs::remove_dir_all(&dir);
}
