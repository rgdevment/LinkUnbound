use std::path::Path;

use rusqlite::Connection;

use super::tests::{FIREFOX_FAMILY, FIREFOX_FULL, Machine};
use linkunbound_core::Browser;

const HASH_A: &str = "308046B0AF4A39CB";
const HASH_B: &str = "E7CF176E110C211B";

fn write(path: &Path, text: &str) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, text).unwrap();
}

fn a_photo(path: &Path) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut encoder = png::Encoder::new(std::fs::File::create(path).unwrap(), 1, 1);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    writer.write_image_data(&[255, 0, 0, 255]).unwrap();
}

fn folders(root: &Path, names: &[&str]) {
    for name in names {
        std::fs::create_dir_all(root.join(name)).unwrap();
    }
}

fn mozilla(machine: &Machine) -> std::path::PathBuf {
    machine.roaming.join(r"Mozilla\Firefox")
}

/// A desktop Firefox listed under `key`, its program in a folder of its own with the channel it updates on.
fn firefox(machine: &Machine, key: &str, display: &str, channel: Option<&str>) {
    let dir = machine.store.dir.join("apps").join(key);
    write(&dir.join("firefox.exe"), "");
    if let Some(channel) = channel {
        let prefs = dir.join(r"defaults\pref\channel-prefs.js");
        write(
            &prefs,
            &format!("pref(\"app.update.channel\", \"{channel}\");\n"),
        );
    }
    let exe = dir.join("firefox.exe");
    machine.list("user", key, display, &format!("\"{}\"", exe.display()));
}

fn two_profiles(machine: &Machine, ini_tail: &str) {
    let root = mozilla(machine);
    folders(&root, &["Profiles/a.home", "Profiles/b.work"]);
    let ini = format!(
        "[Profile0]\nName=home\nIsRelative=1\nPath=Profiles/a.home\n\n\
         [Profile1]\nName=work\nIsRelative=1\nPath=Profiles/b.work\n\n{ini_tail}"
    );
    write(&root.join("profiles.ini"), &ini);
}

fn by_key<'a>(found: &'a [Browser], id: &str) -> &'a Browser {
    found.iter().find(|b| b.id == id).unwrap_or_else(|| {
        panic!(
            "no {id} in {:?}",
            found.iter().map(|b| &b.id).collect::<Vec<_>>()
        )
    })
}

fn ids(browser: &Browser) -> Vec<&str> {
    browser.profiles.iter().map(|p| p.id.as_str()).collect()
}

#[test]
fn a_desktop_firefox_gets_its_profiles_with_its_installs_default_first() {
    let machine = Machine::new("prof-firefox");
    firefox(
        &machine,
        &format!("Firefox-{HASH_A}"),
        "Mozilla Firefox",
        None,
    );
    two_profiles(
        &machine,
        &format!("[Install{HASH_A}]\nDefault=Profiles/b.work\n"),
    );

    let found = machine.detected_with_roaming(None);

    let browser = by_key(&found, &format!("firefox-{}", HASH_A.to_lowercase()));
    assert_eq!(ids(browser), ["Profiles/b.work", "Profiles/a.home"]);
    assert!(browser.profiles[0].is_default);
    assert!(!browser.profiles[1].is_default);
    assert_eq!(
        browser.profile_order,
        ["Profiles/b.work", "Profiles/a.home"]
    );
    assert!(
        browser
            .profile_sources
            .contains(&mozilla(&machine).join("profiles.ini"))
    );
}

#[test]
fn two_firefox_installs_sharing_one_profiles_ini_each_mark_their_own_default() {
    let machine = Machine::new("prof-two-firefox");
    let (release, esr) = (format!("Firefox-{HASH_A}"), format!("Firefox ESR-{HASH_B}"));
    firefox(&machine, &release, "Mozilla Firefox", Some("release"));
    firefox(&machine, &esr, "Mozilla Firefox", Some("esr"));
    two_profiles(
        &machine,
        &format!(
            "[Install{HASH_A}]\nDefault=Profiles/a.home\n\n[Install{HASH_B}]\nDefault=Profiles/b.work\n"
        ),
    );

    let found = machine.detected_with_roaming(None);

    let release = by_key(&found, &format!("firefox-{}", HASH_A.to_lowercase()));
    let esr = by_key(&found, &format!("firefox-esr-{}", HASH_B.to_lowercase()));
    assert_eq!(release.name, "Mozilla Firefox");
    assert_eq!(esr.name, "Mozilla Firefox ESR");
    assert_eq!(esr.former_names, ["Mozilla Firefox"]);
    assert_eq!(
        release.profiles.iter().find(|p| p.is_default).unwrap().id,
        "Profiles/a.home"
    );
    assert_eq!(
        esr.profiles.iter().find(|p| p.is_default).unwrap().id,
        "Profiles/b.work"
    );
}

#[test]
fn a_profile_that_only_a_profile_group_store_lists_is_offered_by_its_folder() {
    let machine = Machine::new("prof-group");
    firefox(
        &machine,
        &format!("Firefox-{HASH_A}"),
        "Mozilla Firefox",
        None,
    );
    let root = mozilla(&machine);
    folders(&root, &["Profiles/a.home", "Profiles/c.shared"]);
    write(
        &root.join("profiles.ini"),
        &format!(
            "[Profile0]\nName=home\nIsRelative=1\nPath=Profiles/a.home\nStoreID=1a2b3c4d\n\n\
             [Install{HASH_A}]\nDefault=Profiles/a.home\n"
        ),
    );
    let store = root.join(r"Profile Groups\1a2b3c4d.sqlite");
    std::fs::create_dir_all(store.parent().unwrap()).unwrap();
    let connection = Connection::open(&store).unwrap();
    connection
        .execute_batch(
            r#"CREATE TABLE IF NOT EXISTS "Profiles" (id INTEGER NOT NULL, path TEXT NOT NULL UNIQUE, name TEXT NOT NULL, avatar TEXT NOT NULL, themeId TEXT NOT NULL, themeFg TEXT NOT NULL, themeBg TEXT NOT NULL, PRIMARY KEY(id));"#,
        )
        .unwrap();
    for (path, name) in [
        (r"Profiles\a.home", "Home"),
        (r"Profiles\c.shared", "Shared"),
    ] {
        connection
            .execute(
                "INSERT INTO Profiles (path, name, avatar, themeId, themeFg, themeBg) VALUES (?1, ?2, 'book', 'theme', 'fg', 'rgb(1, 2, 3)')",
                (path, name),
            )
            .unwrap();
    }
    drop(connection);

    let found = machine.detected_with_roaming(None);

    let browser = &found[0];
    let shared = browser
        .profiles
        .iter()
        .find(|p| p.name == "Shared")
        .expect("the profile only the store knows");
    assert_eq!(
        shared.args,
        [
            "--profile".to_owned(),
            root.join(r"Profiles\c.shared")
                .to_string_lossy()
                .into_owned()
        ]
    );
    assert!(browser.profile_sources.contains(&store));
    assert!(
        browser
            .profiles
            .iter()
            .any(|p| p.name == "Home" && p.is_default)
    );
}

#[test]
fn chromium_of_a_vendor_the_table_lacks_is_found_by_the_generic_rule() {
    let machine = Machine::new("prof-yandex");
    let exe = machine
        .store
        .dir
        .join(r"Apps\Yandex\YandexBrowser\Application\browser.exe");
    machine.list(
        "user",
        "Yandex",
        "Yandex Browser",
        &format!("\"{}\"", exe.display()),
    );
    let data = machine.local.join(r"Yandex\YandexBrowser\User Data");
    write(
        &data.join("Local State"),
        r#"{"profile":{"last_used":"Profile 1","info_cache":{"Default":{"name":"One","profile_color_seed":-16776961,"use_gaia_picture":true},"Profile 1":{"name":"Two"}}}}"#,
    );
    a_photo(&data.join(r"Default\Google Profile Picture.png"));

    let found = machine.detected_with_roaming(None);

    let browser = by_key(&found, "yandex");
    assert_eq!(ids(browser), ["Profile 1", "Default"]);
    assert_eq!(browser.profile_order, ["Profile 1", "Default"]);
    let one = browser.profiles.iter().find(|p| p.id == "Default").unwrap();
    assert_eq!(one.color.as_deref(), Some("#0000ff"));
    assert_eq!(
        Path::new(one.picture.as_deref().unwrap()),
        data.join(r"Default\Google Profile Picture.png")
    );
    assert!(browser.profiles.iter().all(|p| !p.is_default));
    assert!(browser.profile_sources.contains(&data.join("Local State")));
}

#[test]
fn a_standalone_chromium_reads_the_user_data_beside_its_application_folder() {
    let machine = Machine::new("prof-portable");
    let exe = machine
        .store
        .dir
        .join(r"Portable\Vivaldi\Application\vivaldi.exe");
    machine.list(
        "user",
        "Vivaldi",
        "Vivaldi",
        &format!("\"{}\"", exe.display()),
    );
    write(
        &machine
            .store
            .dir
            .join(r"Portable\Vivaldi\User Data\Local State"),
        r#"{"profile":{"info_cache":{"Default":{"name":"Me"}}}}"#,
    );

    let found = machine.detected_with_roaming(None);

    assert_eq!(ids(by_key(&found, "vivaldi")), ["Default"]);
}

#[test]
fn opera_reads_its_profiles_from_the_roaming_folder() {
    let machine = Machine::new("prof-opera");
    let exe = machine.store.dir.join(r"Programs\Opera\opera.exe");
    machine.list(
        "user",
        "OperaStable",
        "Opera Stable",
        &format!("\"{}\"", exe.display()),
    );
    write(
        &machine
            .roaming
            .join(r"Opera Software\Opera Stable\Local State"),
        r#"{"profile":{"info_cache":{"Default":{"name":"Me"}}}}"#,
    );

    let found = machine.detected_with_roaming(None);

    assert_eq!(ids(by_key(&found, "operastable")), ["Default"]);
}

#[test]
fn tor_browser_gets_no_profiles_even_with_a_mozilla_folder_present() {
    let machine = Machine::new("prof-tor");
    let exe = machine.store.dir.join(r"Tor Browser\Browser\firefox.exe");
    machine.list(
        "user",
        "Tor",
        "Tor Browser",
        &format!("\"{}\"", exe.display()),
    );
    two_profiles(&machine, "");

    let found = machine.detected_with_roaming(None);

    let tor = by_key(&found, "tor");
    assert!(tor.profiles.is_empty());
    assert!(tor.profile_order.is_empty());
}

#[test]
fn a_store_firefox_reads_the_profiles_in_its_own_package_folder_when_desktop_has_none() {
    let machine = Machine::new("prof-store-own");
    machine.package(FIREFOX_FULL, "Firefox (Store)");
    let root = machine.local.join(format!(
        r"Packages\{FIREFOX_FAMILY}\LocalCache\Roaming\Mozilla\Firefox"
    ));
    folders(&root, &["Profiles/s.store"]);
    write(
        &root.join("profiles.ini"),
        "[Profile0]\nName=store\nIsRelative=1\nPath=Profiles/s.store\nDefault=1\n",
    );

    let found = machine.detected_with_roaming(None);

    let browser = by_key(&found, "mozilla-mozillafirefox-jag0gd4e3s9p2");
    assert_eq!(ids(browser), ["Profiles/s.store"]);
    assert!(browser.profile_sources.contains(&root.join("profiles.ini")));
}

#[test]
fn a_store_firefox_takes_the_install_no_desktop_key_claims() {
    let machine = Machine::new("prof-store-shared");
    machine.package(FIREFOX_FULL, "Firefox (Store)");
    firefox(
        &machine,
        &format!("Firefox-{HASH_A}"),
        "Mozilla Firefox",
        None,
    );
    two_profiles(
        &machine,
        &format!(
            "[Install{HASH_A}]\nDefault=Profiles/a.home\n\n[Install{HASH_B}]\nDefault=Profiles/b.work\n"
        ),
    );

    let found = machine.detected_with_roaming(None);

    let store = by_key(&found, "mozilla-mozillafirefox-jag0gd4e3s9p2");
    assert_eq!(
        store.profiles.iter().find(|p| p.is_default).unwrap().id,
        "Profiles/b.work"
    );
    let desktop = by_key(&found, &format!("firefox-{}", HASH_A.to_lowercase()));
    assert_eq!(
        desktop.profiles.iter().find(|p| p.is_default).unwrap().id,
        "Profiles/a.home"
    );
}

fn private_copy(machine: &Machine) -> std::path::PathBuf {
    machine.local.join(format!(
        r"Packages\{FIREFOX_FAMILY}\LocalCache\Roaming\Mozilla\Firefox"
    ))
}

#[test]
fn a_store_firefox_prefers_its_own_copy_over_the_shared_folder() {
    let machine = Machine::new("prof-store-private");
    machine.package(FIREFOX_FULL, "Firefox (Store)");
    two_profiles(&machine, "");
    let root = private_copy(&machine);
    folders(&root, &["Profiles/s.store"]);
    write(
        &root.join("profiles.ini"),
        "[Profile0]\nName=store\nIsRelative=1\nPath=Profiles/s.store\n",
    );

    let found = machine.detected_with_roaming(None);

    let browser = by_key(&found, "mozilla-mozillafirefox-jag0gd4e3s9p2");
    assert_eq!(ids(browser), ["Profiles/s.store"]);
}

fn store_with_installs(machine: &Machine, installs: &str) {
    machine.package(FIREFOX_FULL, "Firefox (Store)");
    firefox(
        machine,
        &format!("Firefox-{HASH_A}"),
        "Mozilla Firefox",
        None,
    );
    let root = mozilla(machine);
    folders(&root, &["Profiles/a.home", "Profiles/b.work"]);
    write(
        &root.join("profiles.ini"),
        &format!(
            "[Profile0]\nName=zulu\nIsRelative=1\nPath=Profiles/a.home\nDefault=1\n\n\
             [Profile1]\nName=alpha\nIsRelative=1\nPath=Profiles/b.work\n\n{installs}"
        ),
    );
}

#[test]
fn a_store_firefox_with_two_unclaimed_installs_marks_no_default() {
    let machine = Machine::new("prof-store-two-unclaimed");
    store_with_installs(
        &machine,
        &format!(
            "[InstallAAAAAAAAAAAAAAAA]\nDefault=Profiles/a.home\n\n[Install{HASH_B}]\nDefault=Profiles/b.work\n"
        ),
    );

    let found = machine.detected_with_roaming(None);

    let store = by_key(&found, "mozilla-mozillafirefox-jag0gd4e3s9p2");
    assert_eq!(store.profiles.len(), 2);
    assert!(store.profiles.iter().all(|p| !p.is_default));
    assert_eq!(store.profile_order, ["Profiles/b.work", "Profiles/a.home"]);
    assert_eq!(ids(store), ["Profiles/b.work", "Profiles/a.home"]);
}

#[test]
fn a_store_firefox_with_every_install_claimed_marks_no_default() {
    let machine = Machine::new("prof-store-none-unclaimed");
    store_with_installs(
        &machine,
        &format!("[Install{HASH_A}]\nDefault=Profiles/b.work\n"),
    );

    let found = machine.detected_with_roaming(None);

    let store = by_key(&found, "mozilla-mozillafirefox-jag0gd4e3s9p2");
    assert_eq!(store.profiles.len(), 2);
    assert!(store.profiles.iter().all(|p| !p.is_default));
    assert_eq!(store.profile_order, ["Profiles/b.work", "Profiles/a.home"]);
    assert_eq!(ids(store), ["Profiles/b.work", "Profiles/a.home"]);
}

#[test]
fn a_store_firefox_with_no_profiles_ini_anywhere_still_reads_its_private_path() {
    let machine = Machine::new("prof-store-nothing");
    machine.package(FIREFOX_FULL, "Firefox (Store)");

    let found = machine.detected_with_roaming(None);

    let store = by_key(&found, "mozilla-mozillafirefox-jag0gd4e3s9p2");
    assert!(store.profiles.is_empty());
    assert!(
        store
            .profile_sources
            .contains(&private_copy(&machine).join("profiles.ini"))
    );
}
