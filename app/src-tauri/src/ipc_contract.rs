//! The contract between the settings page and Rust: which commands exist, what each one takes
//! and returns, and what the answers look like as JSON. The page is written against these, so a
//! rename, a removed command, a changed signature or a reshaped answer has to fail here first.
//!
//! The fixtures live in `tests/ipc/`. After a change that is meant, run the tests with
//! `UPDATE_IPC_FIXTURES=1` to rewrite them and review the diff.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde_json::{Value, json};

use crate::about::Build;
use crate::appearance::{Appearance, Desktop};
use crate::apps::KindView;
use crate::editing::{BrowserView, ColorFrom, ProfileView, ProfilesFrom};
use crate::fonts::Fonts;
use crate::removing::Removal;
use crate::rules::{AppChoice, Probe, RuleView, SeenAppView};
use crate::system::{Association, Health, Legacy, Owner, SystemState};
use crate::update::{Coming, Ready, Route};
use crate::{Rescanned, Settings};
use linkunbound_core::Preferences;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture(name: &str) -> PathBuf {
    root().join("tests").join("ipc").join(name)
}

/// Compares `actual` with the fixture, or rewrites it when asked to.
fn pinned(name: &str, actual: &str) {
    let path = fixture(name);
    if std::env::var_os("UPDATE_IPC_FIXTURES").is_some() {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, actual).unwrap();
        return;
    }
    let expected = fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("{}: {e}; run with UPDATE_IPC_FIXTURES=1", path.display()))
        .replace("\r\n", "\n");
    assert_eq!(
        expected, actual,
        "{name} changed: the page would receive something else. If meant, rerun with UPDATE_IPC_FIXTURES=1"
    );
}

/// `name(args) -> return` for every `#[tauri::command]`, found in the sources.
fn declared() -> BTreeMap<String, String> {
    let mut found = BTreeMap::new();
    let mut files: Vec<_> = fs::read_dir(root().join("src"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        // This file names the attribute in its own text.
        .filter(|p| p.file_name().is_some_and(|n| n != "ipc_contract.rs"))
        .collect();
    files.sort();
    for file in files {
        let text = fs::read_to_string(&file).unwrap().replace("\r\n", "\n");
        let mut rest = text.as_str();
        while let Some(at) = rest.find("#[tauri::command") {
            rest = &rest[at..];
            let after = rest.find("\n").unwrap();
            let body = &rest[after..];
            let fn_at = body.find("fn ").expect("a command is followed by its fn");
            let head = &body[fn_at + 3..];
            let end = head.find('{').expect("a command has a body");
            let signature = head[..end].split_whitespace().collect::<Vec<_>>().join(" ");
            let signature = signature
                .replace("( ", "(")
                .replace(", )", ")")
                .replace(",)", ")");
            let name = signature.split('(').next().unwrap().to_owned();
            assert!(
                found.insert(name.clone(), signature).is_none(),
                "{name} declared twice"
            );
            rest = &body[fn_at..];
        }
    }
    found
}

/// The names `generate_handler!` registers, in the order it lists them.
fn registered() -> Vec<String> {
    let text = fs::read_to_string(root().join("src").join("lib.rs"))
        .unwrap()
        .replace("\r\n", "\n");
    let at = text
        .find("generate_handler![")
        .expect("the handler is registered");
    let list = &text[at + "generate_handler![".len()..];
    let list = &list[..list.find(']').unwrap()];
    list.split(',')
        .map(|n| n.trim().rsplit("::").next().unwrap().to_owned())
        .filter(|n| !n.is_empty())
        .collect()
}

#[test]
fn every_command_is_registered_and_every_registered_name_is_a_command() {
    let registered = registered();
    let unique: BTreeSet<_> = registered.iter().cloned().collect();
    assert_eq!(
        unique.len(),
        registered.len(),
        "a command is registered twice"
    );
    let declared: BTreeSet<_> = declared().into_keys().collect();
    assert_eq!(unique, declared);
}

#[test]
fn the_registered_names_are_pinned() {
    let mut names = registered();
    names.sort();
    pinned("handlers.txt", &(names.join("\n") + "\n"));
}

#[test]
fn what_each_command_takes_and_returns_is_pinned() {
    let all: Vec<String> = declared().into_values().collect();
    pinned("signatures.txt", &(all.join("\n") + "\n"));
}

fn browser() -> BrowserView {
    BrowserView {
        id: "browser-1".to_owned(),
        name: "Browser".to_owned(),
        short: "Browser".to_owned(),
        exe: "browser.exe".to_owned(),
        profiles: vec![
            ProfileView {
                id: "Default".to_owned(),
                name: "Personal".to_owned(),
                color: "#3b74f2".to_owned(),
                color_from: ColorFrom::Person,
                initial: "P".to_owned(),
                picture: Some("data:image/png;base64,AAAA".to_owned()),
                is_default: true,
                hidden: false,
                key: Some('P'),
            },
            ProfileView {
                id: "Other".to_owned(),
                name: "Other".to_owned(),
                color: "#1c9366".to_owned(),
                color_from: ColorFrom::Tabear,
                initial: "O".to_owned(),
                picture: None,
                is_default: false,
                hidden: true,
                key: None,
            },
        ],
        profiles_from: ProfilesFrom::Detection,
        profiles_file: None,
        profile_names: vec![
            ("Default".to_owned(), "Personal".to_owned()),
            ("Other".to_owned(), "Other".to_owned()),
        ],
        private: true,
        custom: false,
        hidden: false,
        icon: Some("data:image/png;base64,AAAA".to_owned()),
        args: "--flag".to_owned(),
        private_flag: Some("--private".to_owned()),
        icon_path: Some("icon.png".to_owned()),
        keys: BTreeMap::from([("Default".to_owned(), 'p')]),
        shown_keys: BTreeMap::from([("Default".to_owned(), 'p')]),
        hidden_profiles: vec!["Other".to_owned()],
        profiles_guarded: Some(linkunbound_core::Guarded::Refused),
    }
}

fn state(health: Health) -> SystemState {
    SystemState {
        registered: true,
        is_default: false,
        associations: vec![
            Association::new("https".to_owned(), true),
            Association {
                owner: Some(Owner {
                    name: "Reader".to_owned(),
                    icon: Some("data:image/png;base64,AA==".to_owned()),
                }),
                ..Association::new(".pdf".to_owned(), false)
            },
        ],
        starts_with_system: true,
        startup_is_ours: true,
        health,
        registered_path: Some("C:/app/app.exe".to_owned()),
        edge_installed: true,
    }
}

fn settings() -> Settings {
    Settings {
        prefs: Preferences::default(),
        shortcut_held: Some("Ctrl+Alt+B".to_owned()),
        shortcut_waits: Some(linkunbound_core::ShortcutWaits::NeedsConfirmation),
        language: "en",
        installs_here: true,
    }
}

fn to<T: serde::Serialize>(v: T) -> Value {
    serde_json::to_value(v).unwrap()
}

/// What each command answers with when it works, by command name.
fn answers() -> BTreeMap<&'static str, Value> {
    let rules = || to(vec![RuleView::sample()]);
    let browsers = || to(vec![browser()]);
    let kinds = || to(vec![KindView::sample()]);
    let state = || to(state(Health::Fine));
    let look = || to(Appearance::of(&Preferences::default()));
    let ready = Ready {
        version: "9.9.9".to_owned(),
        route: Route::Download,
        package: Some("pkg"),
        installs: true,
        coming: Some(Coming::Queued),
    };
    let nothing = Value::Null;
    BTreeMap::from([
        ("rules_list", rules()),
        ("rules_add", rules()),
        ("rules_edit", rules()),
        ("rules_remove", to(Removal::sample())),
        ("rules_restore", rules()),
        ("rules_retarget", rules()),
        ("rules_apps", to(vec![AppChoice::sample()])),
        ("rules_probe", to(Probe::sample())),
        ("apps_seen", to(vec![SeenAppView::sample()])),
        ("browsers_list", browsers()),
        ("browsers_set_hidden", browsers()),
        ("browsers_set_profile_hidden", browsers()),
        ("browsers_reorder_profiles", browsers()),
        ("browsers_set_profile_color", browsers()),
        ("browsers_make_profile_default", browsers()),
        ("browsers_show_all", browsers()),
        ("browsers_open_profile_manager", json!(false)),
        ("browsers_read_profiles", browsers()),
        ("browsers_set_grouped", to(settings())),
        ("browsers_remove", browsers()),
        ("browsers_add", browsers()),
        ("browsers_update", browsers()),
        ("browsers_duplicate", browsers()),
        ("browsers_reorder", browsers()),
        ("apps_list", kinds()),
        ("apps_set_chosen", kinds()),
        (
            "maintenance_rescan",
            to(Rescanned {
                browsers: vec![browser()],
                added: 1,
                removed: 2,
            }),
        ),
        ("maintenance_reset", nothing.clone()),
        ("report_text", json!("TaBear report, format 1")),
        ("report_copy", nothing.clone()),
        (
            "report_save",
            json!("C:/Users/x/Desktop/tabear-report-2026-12-08.txt"),
        ),
        ("prefs_get", to(settings())),
        ("prefs_set", to(settings())),
        ("prefs_shortcut_confirm", to(settings())),
        ("updates_automatically_set", to(settings())),
        ("update_source_set", to(settings())),
        ("fonts_list", to(Fonts::sample())),
        ("appearance_get", look()),
        ("appearance_desktop", to(Desktop::Kde)),
        ("appearance_picker_placed", json!(true)),
        ("appearance_set", look()),
        ("appearance_reset", look()),
        ("picker_preview", nothing.clone()),
        ("system_state", state()),
        ("system_is_default", json!(true)),
        (
            "system_legacy",
            to(Legacy {
                path: "C:/old/app.exe".to_owned(),
                version: Some("1.0.0".to_owned()),
            }),
        ),
        ("system_retire_legacy", nothing.clone()),
        ("system_reveal_legacy", nothing.clone()),
        ("system_set_registered", state()),
        ("system_set_startup", state()),
        ("system_open_default_apps", nothing.clone()),
        ("system_open_files_and_folders", nothing.clone()),
        ("system_repair", state()),
        ("system_register_anyway", state()),
        ("system_open_elsewhere", nothing.clone()),
        ("bundle_reinstall", json!("reinstalled")),
        ("about", to(Build::sample())),
        ("notices", json!("notices text")),
        ("news", json!(["2.16.0"])),
        ("news_seen", nothing.clone()),
        ("settings_painted", nothing.clone()),
        ("update_ready", to(ready)),
        ("update_install", nothing.clone()),
        ("update_candidates", nothing.clone()),
        ("star_due", json!(true)),
        ("star_done", nothing.clone()),
        ("welcome_show", nothing.clone()),
        ("welcome_close", nothing.clone()),
        ("welcome_try", nothing.clone()),
        ("welcome_tried", json!(true)),
    ])
}

#[test]
fn every_command_has_a_sample_answer_and_no_sample_is_left_over() {
    let have: BTreeSet<_> = answers().into_keys().map(str::to_owned).collect();
    let declared: BTreeSet<_> = declared().into_keys().collect();
    assert_eq!(have, declared);
}

#[test]
fn the_json_each_command_answers_with_is_pinned() {
    let text = serde_json::to_string_pretty(&answers()).unwrap() + "\n";
    pinned("answers.json", &text);
}

/// What only some systems answer is kept apart, so the shared fixture holds for both.
#[test]
fn the_health_names_the_page_may_receive_are_pinned() {
    let all = [
        Health::Fine,
        Health::Stale,
        Health::BuildTree,
        Health::WrongBinary,
        Health::NoResident,
        Health::Mounted,
        Health::NotRegistered,
    ];
    let names: Vec<_> = all.iter().map(to).collect();
    assert_eq!(
        names,
        [
            "fine",
            "stale",
            "build_tree",
            "wrong_binary",
            "no_resident",
            "mounted",
            "not_registered"
        ]
        .map(Value::from)
    );
}
