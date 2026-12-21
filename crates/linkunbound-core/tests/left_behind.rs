//! Everything tabear writes in its folder has to be named by the uninstaller, which deletes file by
//! file, and a reset has to leave no copy of what it says it deletes.

use std::path::Path;

use linkunbound_core::home::{
    CARRIED, LEDGER, MOVED, POINTER, SETTINGS, TUCKED, WITH_THEM, forget_what_was_set_aside,
};
use linkunbound_core::update::{Looked, Progress, Vouched, keep, tell, vouch};
use linkunbound_core::{BrowserConfig, Claim, Origin, RuleSet, Store, note, runs};

fn named_by_the_uninstaller(name: &str) -> bool {
    let hooks = include_str!("../../../app/src-tauri/nsis/hooks.nsh");
    hooks.contains(&format!("Delete \"${{DIR}}\\{name}\""))
        || hooks.contains(&format!("RMDir /r \"${{DIR}}\\{name}\""))
}

fn names_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(dir)
        .expect("the folder")
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

#[test]
fn the_uninstaller_names_every_file_tabear_writes() {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::at(dir.path().to_path_buf());
    store.save_rules(&RuleSet::default()).unwrap();
    store.save_browsers(&BrowserConfig::default()).unwrap();
    store.edit_prefs(|_| true).unwrap();
    store.hold_shortcut(Some("Ctrl+Shift+L"));
    store.note_shortcut(&Claim::Refused);
    store.note_picked();
    let origin = Origin {
        key: "slack".to_owned(),
        label: "Slack".to_owned(),
    };
    store.note_app_seen(&origin, None);
    note(dir.path(), "run", "something went wrong");
    runs::run_started(dir.path(), "2.0.0");
    keep(dir.path(), &Looked::default());
    tell(dir.path(), &Progress::default());
    vouch(dir.path(), &Vouched::default());

    let written = names_in(dir.path());
    assert!(written.len() >= 14, "{written:?}");
    let kept_from_before = SETTINGS
        .iter()
        .chain(&WITH_THEM)
        .chain(&CARRIED)
        .chain(&[
            LEDGER,
            MOVED,
            POINTER,
            TUCKED,
            "shortcut-asked",
            "earlier",
            "icons",
        ])
        .map(|name| (*name).to_owned());
    for name in written.into_iter().chain(kept_from_before) {
        assert!(named_by_the_uninstaller(&name), "hooks.nsh leaves {name}");
    }
}

#[test]
fn a_reset_leaves_no_copy_of_the_rules_nor_a_picture_and_keeps_the_settings() {
    let root = tempfile::tempdir().unwrap();
    let [home, own, store] = ["home", "own", "store"].map(|name| root.path().join(name));
    for dir in [&home, &own, &store] {
        std::fs::create_dir_all(dir).unwrap();
        for name in SETTINGS.iter().chain(&WITH_THEM).chain(&CARRIED) {
            std::fs::write(dir.join(name), "x").unwrap();
        }
        for folder in ["icons/apps", "earlier/2026-12-08-local"] {
            std::fs::create_dir_all(dir.join(folder)).unwrap();
            std::fs::write(dir.join(folder).join("rules.json"), "x").unwrap();
        }
    }

    let former = [own, store];
    forget_what_was_set_aside(&home, &former).unwrap();
    forget_what_was_set_aside(&home, &former).expect("nothing left is no failure");

    let (home, former) = (names_in(&home), former.map(|dir| names_in(&dir)).concat());
    for gone in ["rules.1x.json", "browsers.1x.json", "icons", "earlier"] {
        assert!(
            !home.iter().chain(&former).any(|name| name == gone),
            "{gone}"
        );
    }
    for gone in ["rules.json", "browsers.json", "apps-seen.json"] {
        assert!(!former.iter().any(|name| name == gone), "{gone}");
    }
    for kept in [
        "rules.json",
        "browsers.json",
        "preferences.json",
        "tabear.log",
    ] {
        assert!(home.iter().any(|name| name == kept), "{kept}");
    }
    assert!(former.iter().any(|name| name == "preferences.json"));
}

#[test]
fn a_reset_spares_the_rules_just_written_when_there_is_one_folder() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("rules.json"), "x").unwrap();
    forget_what_was_set_aside(dir.path(), &[dir.path().to_path_buf()]).unwrap();
    assert_eq!(names_in(dir.path()), ["rules.json"]);
}
