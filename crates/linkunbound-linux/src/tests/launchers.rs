use super::*;
use crate::detect::{Places, scan};
use std::os::unix::fs::{PermissionsExt, symlink};

fn scratch(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "linkunbound-linux-launchers-{name}-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("bin")).expect("a scratch directory");
    dir
}

fn program(root: &Path, name: &str) -> PathBuf {
    let path = root.join("bin").join(name);
    std::fs::write(&path, "").expect("a fake program");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("an executable");
    path
}

fn link(root: &Path, name: &str, to: &Path) -> PathBuf {
    let path = root.join("bin").join(name);
    symlink(to, &path).expect("a link");
    path
}

fn entry(root: &Path, data: &str, file: &str, exec: &str, extra: &str) {
    let dir = root.join(data).join("applications");
    std::fs::create_dir_all(&dir).expect("a directory");
    std::fs::write(
        dir.join(format!("{file}.desktop")),
        format!("[Desktop Entry]\nType=Application\nName={file}\nExec={exec}\n{extra}\n"),
    )
    .expect("an entry");
}

fn browser(root: &Path, file: &str, exec: &str, icon: &str) {
    let extra = format!("Icon={icon}\nMimeType=x-scheme-handler/https;");
    entry(root, "data", file, exec, &extra);
}

fn other(root: &Path, file: &str, exec: &str, icon: &str) {
    entry(root, "data", file, exec, &format!("Icon={icon}"));
}

fn found_in(root: &Path, data: &[&str]) -> Launchers {
    scan(&Places {
        data_dirs_first_wins: data.iter().map(|d| root.join(d)).collect(),
        path: vec![root.join("bin")],
        home: Some(root.join("home")),
        config_home: Some(root.join("home/.config")),
        locales: Vec::new(),
    })
    .1
}

fn found(root: &Path) -> Launchers {
    found_in(root, &["data"])
}

fn said(icon: &str) -> Option<String> {
    Some(icon.to_owned())
}

#[test]
fn a_program_shows_the_icon_of_the_entry_that_runs_it_whatever_its_name() {
    let root = scratch("by-path");
    let chrome = program(&root, "google-chrome-stable");
    for (case, exec) in [
        ("absolute", format!("{} %U", chrome.display())),
        ("named", "google-chrome-stable %U".to_owned()),
    ] {
        browser(&root, "google-chrome", &exec, "google-chrome");
        assert_eq!(
            found(&root).icon_of(&chrome),
            said("google-chrome"),
            "{case}"
        );
    }
}

#[test]
fn a_link_and_its_program_answer_for_each_other() {
    let root = scratch("links");
    let real = program(&root, "real");
    let alias = link(&root, "alias", &real);
    browser(&root, "app", &format!("{} %u", real.display()), "of-real");
    assert_eq!(found(&root).icon_of(&alias), said("of-real"));
    browser(&root, "app", &format!("{} %u", alias.display()), "of-alias");
    assert_eq!(found(&root).icon_of(&real), said("of-alias"));
}

#[test]
fn a_program_run_through_env_is_still_the_program() {
    let root = scratch("env");
    let firefox = program(&root, "firefox");
    let exec = format!("env FOO=1 {} %U", firefox.display());
    browser(&root, "firefox", &exec, "firefox");
    assert_eq!(found(&root).icon_of(&firefox), said("firefox"));
}

#[test]
fn an_entry_that_is_not_a_browser_lends_its_icon_too() {
    let root = scratch("not-a-browser");
    let editor = program(&root, "editor");
    other(&root, "editor", "editor %F", "text-editor");
    assert_eq!(found(&root).icon_of(&editor), said("text-editor"));
}

#[test]
fn a_shortcut_with_arguments_never_beats_the_plain_entry() {
    let root = scratch("web-app");
    let chrome = program(&root, "chrome");
    for web_app in ["a-web-app", "z-web-app"] {
        for is_browser in [false, true] {
            let _ = std::fs::remove_dir_all(root.join("data"));
            browser(&root, "chrome", "chrome %U", "chrome");
            let add = if is_browser { browser } else { other };
            add(&root, web_app, "chrome --app-id=x", "mail");
            assert_eq!(
                found(&root).icon_of(&chrome),
                said("chrome"),
                "{web_app}, browser: {is_browser}"
            );
        }
    }
}

#[test]
fn arguments_speak_for_a_program_only_in_a_browser_entry() {
    let root = scratch("lone-arguments");
    let chrome = program(&root, "chrome");
    let qutebrowser = program(&root, "qutebrowser");
    other(&root, "web-app", "chrome --app-id=x", "mail");
    browser(&root, "qute", "qutebrowser --untrusted-args %u", "qute");
    let launchers = found(&root);
    assert_eq!(launchers.icon_of(&chrome), None);
    assert_eq!(launchers.icon_of(&qutebrowser), said("qute"));
}

#[test]
fn two_entries_that_rank_the_same_must_agree_on_the_icon() {
    let root = scratch("disagree");
    let app = program(&root, "app");
    browser(&root, "one", "app %u", "first");
    browser(&root, "two", "app %u", "second");
    assert_eq!(found(&root).icon_of(&app), None);
    browser(&root, "two", "app %u", "first");
    assert_eq!(found(&root).icon_of(&app), said("first"));
}

#[test]
fn flatpak_lends_no_icon_to_itself() {
    let root = scratch("flatpak");
    let flatpak = program(&root, "flatpak");
    let exec = format!("{} run org.a", flatpak.display());
    browser(&root, "org.a", &exec, "org.a");
    assert_eq!(found(&root).icon_of(&flatpak), None);
}

#[test]
fn each_link_to_snap_answers_only_for_itself() {
    let root = scratch("snap");
    let snap = program(&root, "snap");
    let firefox = link(&root, "firefox", &snap);
    let chromium = link(&root, "chromium", &snap);
    let unlisted = link(&root, "unlisted", &snap);
    browser(&root, "firefox", &format!("{} %u", firefox.display()), "ff");
    browser(
        &root,
        "chromium",
        &format!("{} %U", chromium.display()),
        "cr",
    );
    let launchers = found(&root);
    assert_eq!(launchers.icon_of(&firefox), said("ff"));
    assert_eq!(launchers.icon_of(&chromium), said("cr"));
    assert_eq!(launchers.icon_of(&unlisted), None);
    assert_eq!(launchers.icon_of(&snap), None);
}

#[test]
fn a_hidden_entry_lends_nothing_and_masks_the_system_one() {
    let root = scratch("hidden");
    let app = program(&root, "app");
    entry(&root, "system", "app", "app %u", "Icon=system");
    assert_eq!(found_in(&root, &["system"]).icon_of(&app), said("system"));
    entry(&root, "home", "app", "app %u", "Icon=mine\nHidden=true");
    assert_eq!(found_in(&root, &["home"]).icon_of(&app), None);
    assert_eq!(found_in(&root, &["home", "system"]).icon_of(&app), None);
}

#[test]
fn an_entry_without_an_icon_lends_nothing() {
    let root = scratch("no-icon");
    let app = program(&root, "app");
    entry(&root, "data", "app", "app %u", "");
    assert_eq!(found(&root).icon_of(&app), None);
}

#[test]
fn an_answer_is_kept_until_the_entries_change() {
    let root = scratch("known");
    let app = program(&root, "app");
    browser(&root, "app", "app %u", "before");
    let before = found(&root);
    let mut known = Known::default();
    known.learn(before.clone());
    assert_eq!(known.icon_of(&app), said("before"));

    std::fs::remove_file(&app).expect("the program gone");
    known.learn(before);
    assert_eq!(known.icon_of(&app), said("before"));

    program(&root, "app");
    browser(&root, "app", "app %u", "after");
    known.learn(found(&root));
    assert_eq!(known.icon_of(&app), said("after"));
}

#[test]
fn nothing_is_kept_about_a_program_that_is_not_there_yet() {
    let root = scratch("late");
    let late = root.join("bin/late");
    browser(&root, "late", &format!("{} %u", late.display()), "late");
    let mut known = Known::default();
    known.learn(found(&root));
    assert_eq!(known.icon_of(&late), None);
    program(&root, "late");
    assert_eq!(known.icon_of(&late), said("late"));
}
