use super::*;

const ENTRY: &str = "[Desktop Entry]\nType=Application\nName=tabear\n\
    Exec=linkunbound-shell %u\n\
    MimeType=x-scheme-handler/http;x-scheme-handler/https;text/html;application/xhtml+xml;\n\
    Categories=Network;WebBrowser;\n";

#[test]
fn the_package_template_runs_the_resident_with_a_url_and_declares_every_type() {
    let template =
        include_str!("../../../../app/src-tauri/linux/dev.rgdevment.linkunbound.desktop");
    let entry = Entry::parse(template);
    assert!(entry.opens_web_links_in_the_resident(), "{entry:?}");
    assert_eq!(entry.program.as_deref(), Some(RESIDENT));
    for mime in every_type() {
        assert!(entry.types.contains(&mime), "{mime} missing");
    }
    assert!(template.contains("\nCategories=Network;WebBrowser;\n"));
    assert!(template.contains("\nStartupWMClass=dev.rgdevment.linkunbound\n"));
    let bundle = include_str!("../../../../app/src-tauri/tauri.conf.json");
    let told = |key: &str| {
        template
            .lines()
            .find_map(|line| line.strip_prefix(key)?.strip_prefix('='))
            .unwrap()
    };
    assert_eq!(told("Name"), linkunbound_core::APP_NAME);
    let comment = told("Comment");
    assert!(
        bundle.contains(&format!("\"shortDescription\": \"{comment}\"")),
        "Comment={comment} is not the shortDescription the bundle declares"
    );
}

#[test]
fn the_package_template_answers_for_our_own_scheme_and_it_never_counts_as_a_browser_type() {
    let template =
        include_str!("../../../../app/src-tauri/linux/dev.rgdevment.linkunbound.desktop");
    let mut without = template.to_owned();
    for own in OWN_SCHEMES.map(scheme_type) {
        assert!(Entry::parse(template).types.contains(&own), "{own}");
        assert!(!every_type().contains(&own), "{own}");
        without = without.replace(&format!("{own};"), "");
        assert!(!Entry::parse(&without).types.contains(&own), "{own}");
    }
    assert!(Entry::parse(&without).opens_web_links_in_the_resident());
}

#[test]
fn our_own_scheme_keeps_its_default_whoever_opens_the_web_links() {
    for own in OWN_SCHEMES.map(scheme_type) {
        let mut file = MimeApps::parse(&format!(
            "[Default Applications]\n{own}=tabear.desktop;\nx-scheme-handler/https=tabear.desktop;\n"
        ));
        let firefox = vec!["firefox.desktop".to_owned()];
        let before = HashMap::from([
            (own.clone(), firefox.clone()),
            ("x-scheme-handler/https".to_owned(), firefox.clone()),
        ]);
        keep_previous_behind_ours(&mut file, "tabear.desktop", &before);
        assert_eq!(file.defaults_for(&own), ["tabear.desktop"]);
        drop_ours(&mut file);
        assert_eq!(file.defaults_for(&own), ["tabear.desktop"]);
        assert_eq!(file.defaults_for("x-scheme-handler/https"), firefox);
    }
}

#[test]
fn the_entry_the_bundler_names_after_the_product_stays_hidden_and_claims_no_type() {
    let leftover = include_str!("../../../../app/src-tauri/linux/tabear.desktop");
    assert!(leftover.lines().any(|line| line == "NoDisplay=true"));
    assert!(Entry::parse(leftover).types.is_empty());
}

#[test]
fn an_entry_counts_only_when_it_runs_the_resident_with_a_url_for_both_schemes() {
    let counts = |text: &str| Entry::parse(text).opens_web_links_in_the_resident();
    assert!(counts(ENTRY));
    assert!(!counts(&ENTRY.replace(" %u", "")));
    assert!(!counts(
        &ENTRY.replace("linkunbound-shell", "linkunbound-settings")
    ));
    assert!(!counts(&ENTRY.replace("x-scheme-handler/https;", "")));
    assert!(counts(
        &ENTRY.replace("linkunbound-shell", "/usr/bin/linkunbound-shell")
    ));
    let with_action = format!("{ENTRY}[Desktop Action x]\nExec=firefox %u\n");
    assert_eq!(
        Entry::parse(&with_action).program.as_deref(),
        Some(RESIDENT)
    );
}

#[test]
fn a_list_keeps_every_other_line_and_only_touches_its_defaults() {
    let text = "# mine\n[Added Associations]\ntext/html=firefox.desktop;\n\n\
        [Default Applications]\nx-scheme-handler/https=firefox.desktop\nimage/png=eog.desktop;\n";
    let mut file = MimeApps::parse(text);
    assert_eq!(
        file.defaults_for("x-scheme-handler/https"),
        ["firefox.desktop"]
    );
    assert!(file.defaults_for("text/html").is_empty());
    file.set_defaults(
        "x-scheme-handler/https",
        &["a.desktop".into(), "b.desktop".into()],
    );
    file.set_defaults("text/html", &["a.desktop".into()]);
    let out = file.render();
    assert!(out.starts_with("# mine\n[Added Associations]\ntext/html=firefox.desktop;\n"));
    assert!(out.contains("x-scheme-handler/https=a.desktop;b.desktop;\n"));
    assert!(out.contains("image/png=eog.desktop;\ntext/html=a.desktop;\n"));
}

#[test]
fn a_list_with_no_defaults_group_gains_one() {
    let mut file = MimeApps::parse("[Added Associations]\nx=y;");
    file.set_defaults("text/html", &["a.desktop".into()]);
    assert_eq!(
        file.render(),
        "[Added Associations]\nx=y;\n\n[Default Applications]\ntext/html=a.desktop;\n"
    );
}

#[test]
fn the_browser_before_stays_behind_ours_and_ours_is_never_its_own_fallback() {
    let mut file = MimeApps::parse(
        "[Default Applications]\nx-scheme-handler/https=tabear.desktop\n\
         x-scheme-handler/about=tabear.desktop\ntext/plain=gedit.desktop\n",
    );
    let before = HashMap::from([
        (
            "x-scheme-handler/https".to_owned(),
            vec!["tabear.desktop".to_owned(), "firefox.desktop".to_owned()],
        ),
        (
            "x-scheme-handler/about".to_owned(),
            vec!["firefox.desktop".to_owned()],
        ),
    ]);
    keep_previous_behind_ours(&mut file, "tabear.desktop", &before);
    assert_eq!(
        file.defaults_for("x-scheme-handler/https"),
        ["tabear.desktop", "firefox.desktop"]
    );
    assert_eq!(
        file.defaults_for("x-scheme-handler/about"),
        ["tabear.desktop", "firefox.desktop"]
    );
    assert_eq!(file.defaults_for("text/plain"), ["gedit.desktop"]);

    drop_ours(&mut file);
    assert_eq!(
        file.defaults_for("x-scheme-handler/https"),
        ["firefox.desktop"]
    );
    assert_eq!(file.defaults_for("text/plain"), ["gedit.desktop"]);
}

#[test]
fn the_panel_follows_every_name_the_session_goes_by() {
    assert_eq!(
        default_apps_panel("ubuntu:GNOME").map(|(program, _)| program),
        Some("gnome-control-center")
    );
    assert_eq!(
        default_apps_panel("KDE").map(|(program, args)| (program, args.to_vec())),
        Some(("systemsettings", vec!["kcm_componentchooser"]))
    );
    assert!(default_apps_panel("XFCE").is_none());
    assert!(default_apps_panel("").is_none());
}

#[test]
fn the_cache_lists_who_takes_a_type() {
    let cache = "[MIME Cache]\nx-scheme-handler/https=chromium.desktop;firefox.desktop;\n";
    assert_eq!(
        handlers_in_cache(cache, "x-scheme-handler/https"),
        ["chromium.desktop", "firefox.desktop"]
    );
    assert!(handlers_in_cache(cache, "text/html").is_empty());
}

#[derive(Clone, Copy)]
enum Xdg {
    Double,
    Absent,
}

const EVERY_MODE: [Xdg; 2] = [Xdg::Double, Xdg::Absent];

const XDG_MIME_DOUBLE: &str = r##"#!/bin/sh
list=${XDG_CONFIG_HOME:-$HOME/.config}/mimeapps.list
data_dirs() { echo "$XDG_DATA_HOME:$XDG_DATA_DIRS" | tr ':' ' '; }
installed() {
  for dir in $(data_dirs); do [ -f "$dir/applications/$1" ] && return 0; done
  return 1
}
ids_in() {
  awk -F= -v group="$2" -v type="$3" '/^\[/ { in_group = ($0 == group); next } in_group && $1 == type { print $2 }' "$1" 2>/dev/null
}
first_installed() {
  for id in $(echo "$1" | tr ';' ' '); do installed "$id" && { echo "$id"; return 0; }; done
  return 1
}
query() {
  first_installed "$(ids_in "$list" '[Default Applications]' "$1")" && return 0
  for dir in $(data_dirs); do
first_installed "$(ids_in "$dir/applications/mimeinfo.cache" '[MIME Cache]' "$1")" && return 0
  done
  return 1
}
set_default() {
  id=$1
  shift
  mkdir -p "$(dirname "$list")"
  touch "$list"
  for type; do
awk -v type="$type" -v id="$id" '
  function put() { if (in_group && !done) { print type "=" id ";"; done = 1 } }
  /^\[/ { put(); in_group = ($0 == "[Default Applications]"); seen = seen || in_group; print; next }
  in_group && index($0, type "=") == 1 { put(); next }
  { print }
  END { put(); if (!seen) { print "[Default Applications]"; print type "=" id ";" } }
' "$list" > "$list.new" && cat "$list.new" > "$list"
rm -f "$list.new"
  done
}
case $1 in
  default) shift; set_default "$@" ;;
  query) query "$3" ;;
esac
"##;

const XDG_SETTINGS_DOUBLE: &str = r##"#!/bin/sh
case $1 in
  set) xdg-mime default "$3" x-scheme-handler/http x-scheme-handler/https text/html ;;
  get) xdg-mime query default x-scheme-handler/http ;;
  check) [ "$(xdg-mime query default x-scheme-handler/http)" = "$3" ] && echo yes || echo no ;;
esac
"##;

const KDE_XDG_SETTINGS_DOUBLE: &str = r##"#!/bin/sh
case $1 in
  check)
for type in x-scheme-handler/http x-scheme-handler/https text/html; do
  [ "$(xdg-mime query default "$type")" = "$3" ] || { echo no; exit 0; }
done
echo yes ;;
esac
"##;

const BROWSER_TYPES: &str =
    "x-scheme-handler/http;x-scheme-handler/https;text/html;application/xhtml+xml;";

const FIREFOX_FIRST: &str = "[Added Associations]\nimage/png=eog.desktop;\n\n\
    [Default Applications]\nx-scheme-handler/http=firefox.desktop;\n\
    x-scheme-handler/https=firefox.desktop;\ntext/html=firefox.desktop;\n\
    image/png=eog.desktop;\n";

struct Fixture {
    root: PathBuf,
    desk: Desk,
    beside: PathBuf,
}

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

impl Fixture {
    fn new(name: &str, xdg: Xdg, browsers: bool) -> Self {
        static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "lu-registration-{}-{}-{name}",
            std::process::id(),
            NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        let beside = root.join("bin");
        std::fs::create_dir_all(&beside).unwrap();
        std::fs::create_dir_all(root.join("sys/applications")).unwrap();
        std::fs::create_dir_all(root.join("none")).unwrap();
        std::fs::create_dir_all(root.join("fakebin")).unwrap();
        for (name, script) in [
            ("xdg-mime", XDG_MIME_DOUBLE),
            ("xdg-settings", XDG_SETTINGS_DOUBLE),
        ] {
            let path = root.join("fakebin").join(name);
            std::fs::write(&path, script).unwrap();
            std::fs::set_permissions(&path, std::os::unix::fs::PermissionsExt::from_mode(0o755))
                .unwrap();
        }
        let resident = beside.join(RESIDENT);
        std::fs::write(&resident, "#!/bin/sh\n").unwrap();
        std::fs::set_permissions(
            &resident,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();

        let mut overrides: Vec<(&'static str, OsString)> = vec![
            ("HOME", root.join("home").into()),
            ("XDG_CONFIG_HOME", root.join("config").into()),
            ("XDG_DATA_HOME", root.join("data").into()),
            ("XDG_DATA_DIRS", root.join("sys").into()),
        ];
        let path = match xdg {
            Xdg::Double => format!("{}:/usr/bin:/bin", root.join("fakebin").display()).into(),
            Xdg::Absent => root.join("none").into(),
        };
        overrides.push(("PATH", path));
        let fixture = Self {
            desk: Desk {
                overrides_for_tests: overrides,
            },
            beside,
            root,
        };
        if browsers {
            fixture.install("firefox.desktop", "/usr/bin/true %u", BROWSER_TYPES);
            fixture.install("chromium.desktop", "/usr/bin/true %u", BROWSER_TYPES);
        }
        let ours = format!("{} %u", resident.display());
        fixture.install("tabear.desktop", &ours, BROWSER_TYPES);
        fixture
    }

    fn install(&self, id: &str, exec: &str, types: &str) {
        self.install_named(id, id, exec, types);
    }

    fn install_named(&self, id: &str, name: &str, exec: &str, types: &str) {
        let text = format!(
            "[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\nMimeType={types}\n"
        );
        std::fs::write(self.root.join("sys/applications").join(id), text).unwrap();
        self.refresh();
    }

    fn uninstall(&self, id: &str) {
        std::fs::remove_file(self.root.join("sys/applications").join(id)).unwrap();
        self.refresh();
    }

    fn refresh(&self) {
        let dir = self.root.join("sys/applications");
        let mut files: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|file| file.unwrap().path())
            .filter(|path| path.extension().is_some_and(|ext| ext == "desktop"))
            .collect();
        files.sort();
        let mut by_type: std::collections::BTreeMap<String, Vec<String>> = Default::default();
        for file in files {
            let id = file.file_name().unwrap().to_string_lossy().into_owned();
            let text = std::fs::read_to_string(&file).unwrap();
            let types = text.lines().find_map(|line| line.strip_prefix("MimeType="));
            for mime in types
                .unwrap_or_default()
                .split(';')
                .filter(|m| !m.is_empty())
            {
                by_type.entry(mime.to_owned()).or_default().push(id.clone());
            }
        }
        let mut cache = String::from("[MIME Cache]\n");
        for (mime, ids) in by_type {
            cache.push_str(&format!("{mime}={};\n", ids.join(";")));
        }
        std::fs::write(dir.join("mimeinfo.cache"), cache).unwrap();
    }

    fn answer_like_kde(&self) {
        std::fs::write(
            self.root.join("fakebin/xdg-settings"),
            KDE_XDG_SETTINGS_DOUBLE,
        )
        .unwrap();
    }

    fn mimeapps_path(&self) -> PathBuf {
        self.root.join("config/mimeapps.list")
    }

    fn write_mimeapps(&self, text: &str) {
        std::fs::create_dir_all(self.root.join("config")).unwrap();
        std::fs::write(self.mimeapps_path(), text).unwrap();
    }

    fn mimeapps_text(&self) -> String {
        std::fs::read_to_string(self.mimeapps_path()).unwrap_or_default()
    }

    fn mimeapps(&self) -> MimeApps {
        MimeApps::read(&self.mimeapps_path())
    }

    fn register(&self) -> Result<(), String> {
        register_at(&self.desk, Some(&self.beside))
    }
}

fn schemes_held(desk: &Desk) -> Vec<(String, bool)> {
    report_at(desk)
        .into_iter()
        .take(SCHEMES.len())
        .map(|(told, held, _)| (told, held))
        .collect()
}

fn with_firefox_before(name: &str, xdg: Xdg) -> Fixture {
    let fixture = Fixture::new(name, xdg, true);
    fixture.write_mimeapps(FIREFOX_FIRST);
    fixture
}

fn registers_and_keeps_firefox_behind(xdg: Xdg) {
    let fixture = with_firefox_before("register", xdg);
    assert_eq!(fixture.register(), Ok(()));
    assert!(is_default_at(&fixture.desk));
    assert_eq!(
        schemes_held(&fixture.desk),
        [("http".to_owned(), true), ("https".to_owned(), true)]
    );
    let file = fixture.mimeapps();
    for mime in [
        "x-scheme-handler/http",
        "x-scheme-handler/https",
        "text/html",
    ] {
        assert_eq!(
            file.defaults_for(mime),
            ["tabear.desktop", "firefox.desktop"],
            "{mime}\n{}",
            fixture.mimeapps_text()
        );
    }
    let text = fixture.mimeapps_text();
    assert!(text.contains("[Added Associations]"), "{text}");
    assert!(text.contains("image/png=eog.desktop;"), "{text}");
    assert_eq!(file.defaults_for("image/png"), ["eog.desktop"]);
}

fn falls_back_to_firefox_when_the_package_is_removed(xdg: Xdg) {
    let fixture = with_firefox_before("removed", xdg);
    assert_eq!(fixture.register(), Ok(()));
    fixture.uninstall("tabear.desktop");
    assert_eq!(
        default_for(&fixture.desk, "x-scheme-handler/https").as_deref(),
        Some("firefox.desktop"),
        "{}",
        fixture.mimeapps_text()
    );
    assert!(!is_default_at(&fixture.desk));
}

fn unregisters_to_the_previous_browser(xdg: Xdg) {
    let fixture = with_firefox_before("unregister", xdg);
    assert_eq!(fixture.register(), Ok(()));
    assert_eq!(unregister_at(&fixture.desk), Ok(()));
    assert!(!is_default_at(&fixture.desk));
    let text = fixture.mimeapps_text();
    assert!(!text.contains("tabear"), "{text}");
    assert_eq!(
        default_for(&fixture.desk, "x-scheme-handler/https").as_deref(),
        Some("firefox.desktop"),
        "{text}"
    );
    assert!(text.contains("image/png=eog.desktop;"), "{text}");
}

const EVERY_TYPE: [&str; 4] = ["http", "https", "text/html", "application/xhtml+xml"];

fn owners_by_name_before_and_after_registering(xdg: Xdg) {
    let fixture = with_firefox_before("owners", xdg);
    fixture.install_named(
        "firefox.desktop",
        "Firefox",
        "/usr/bin/true %u",
        BROWSER_TYPES,
    );
    let ours = format!("{} %u", fixture.beside.join(RESIDENT).display());
    fixture.install_named("tabear.desktop", "Tabear", &ours, BROWSER_TYPES);

    let before = report_at(&fixture.desk);
    assert_eq!(
        before.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
        EVERY_TYPE
    );
    for row in &before[..3] {
        assert_eq!(
            (row.1, row.2.as_ref().map(|h| h.name.as_str())),
            (false, Some("Firefox")),
            "{}",
            row.0
        );
    }
    // The xdg-mime double falls back to mimeinfo.cache (chromium sorts first); without it
    // only mimeapps.list answers, and it names nobody for this type.
    let xhtml = if matches!(xdg, Xdg::Double) {
        Some("chromium.desktop")
    } else {
        None
    };
    assert_eq!(
        (before[3].1, before[3].2.as_ref().map(|h| h.name.as_str())),
        (false, xhtml)
    );

    assert_eq!(fixture.register(), Ok(()));
    let after = report_at(&fixture.desk);
    assert_eq!(
        after.iter().map(|row| row.0.as_str()).collect::<Vec<_>>(),
        EVERY_TYPE
    );
    for row in &after {
        assert_eq!(
            (row.1, row.2.as_ref().map(|h| h.name.as_str())),
            (true, Some("Tabear")),
            "{}",
            row.0
        );
    }
}

#[test]
fn the_report_names_the_owner_before_and_after_registering_with_the_xdg_double() {
    owners_by_name_before_and_after_registering(Xdg::Double);
}

#[test]
fn the_report_names_the_owner_before_and_after_registering_without_xdg_utils() {
    owners_by_name_before_and_after_registering(Xdg::Absent);
}

#[test]
fn every_mode_lists_the_same_labels_in_the_same_order() {
    for xdg in EVERY_MODE {
        let fixture = Fixture::new("labels", xdg, true);
        let labels: Vec<String> = report_at(&fixture.desk)
            .into_iter()
            .map(|row| row.0)
            .collect();
        assert_eq!(labels, EVERY_TYPE);
    }
}

#[test]
fn an_entry_takes_its_name_from_the_main_group_alone() {
    let text = "[Desktop Entry]\nName[es]=Navegador\nName= Firefox \nExec=firefox %u\n\n\
        [Desktop Action new-window]\nName=New Window\n";
    assert_eq!(Entry::parse(text).name.as_deref(), Some("Firefox"));

    let only_action = "[Desktop Entry]\nExec=x\n\n[Desktop Action a]\nName=Action\n";
    assert_eq!(Entry::parse(only_action).name, None);
    assert_eq!(
        Entry::parse("[Desktop Entry]\nName[es]=Navegador\n").name,
        None
    );
    assert_eq!(Entry::parse("[Desktop Entry]\nName=\n").name, None);
    assert_eq!(Entry::parse("[Desktop Entry]\nName=   \n").name, None);
}

#[test]
fn holder_of_gives_the_name_or_falls_back_to_the_id_without_its_suffix() {
    let fixture = Fixture::new("name-of", Xdg::Absent, false);
    fixture.install_named("named.desktop", "A Name", "/usr/bin/true %u", BROWSER_TYPES);
    std::fs::write(
        fixture.root.join("sys/applications/nameless.desktop"),
        "[Desktop Entry]\nType=Application\nExec=/usr/bin/true\n",
    )
    .unwrap();
    assert_eq!(fixture.desk.holder_of("named.desktop").name, "A Name");
    assert_eq!(fixture.desk.holder_of("nameless.desktop").name, "nameless");
    assert_eq!(fixture.desk.holder_of("gone.desktop").name, "gone");
    assert_eq!(fixture.desk.holder_of("no-suffix").name, "no-suffix");
}

#[test]
fn entry_takes_the_icon_of_the_main_group_trimmed() {
    let text = "[Desktop Entry]\nIcon=  firefox \n[Desktop Action new]\nIcon=other\n";
    assert_eq!(Entry::parse(text).icon.as_deref(), Some("firefox"));
    assert_eq!(Entry::parse("[Desktop Entry]\nIcon=\n").icon, None);
    assert_eq!(Entry::parse("[Desktop Entry]\nIcon=   \n").icon, None);
    let only_action = "[Desktop Entry]\nName=X\n[Desktop Action new]\nIcon=other\n";
    assert_eq!(Entry::parse(only_action).icon, None);
}

#[test]
fn holder_of_gives_the_icon_as_written_or_none() {
    let fixture = Fixture::new("holder-icon", Xdg::Absent, false);
    write_with_icon(&fixture, "with.desktop", Some("firefox"));
    write_with_icon(&fixture, "without.desktop", None);
    let with = fixture.desk.holder_of("with.desktop");
    assert_eq!(with.icon.as_deref(), Some("firefox"));
    assert_eq!(with.id, "with.desktop");
    assert_eq!(fixture.desk.holder_of("without.desktop").icon, None);
    assert_eq!(fixture.desk.holder_of("gone.desktop").icon, None);
}

#[test]
fn report_carries_the_icon_of_the_owner() {
    let fixture = with_firefox_before("owner-icon", Xdg::Absent);
    write_with_icon(&fixture, "firefox.desktop", Some("firefox"));
    let report = report_at(&fixture.desk);
    assert!(!report.is_empty());
    for row in report.iter().take(3) {
        let holder = row.2.as_ref().expect(&row.0);
        assert_eq!(holder.id, "firefox.desktop", "{}", row.0);
        assert_eq!(holder.icon.as_deref(), Some("firefox"), "{}", row.0);
    }
}

fn write_with_icon(fixture: &Fixture, id: &str, icon: Option<&str>) {
    let icon = icon
        .map(|icon| format!("Icon={icon}\n"))
        .unwrap_or_default();
    let text = format!(
        "[Desktop Entry]\nType=Application\nName=Firefox\nExec=/usr/bin/true %u\n{icon}MimeType={BROWSER_TYPES}\n"
    );
    std::fs::write(fixture.root.join("sys/applications").join(id), text).unwrap();
    fixture.refresh();
}

#[test]
fn the_default_holds_on_http_and_https_alone_when_kde_leaves_text_html_with_firefox() {
    let fixture = Fixture::new("kde-panel", Xdg::Double, true);
    fixture.answer_like_kde();
    let both = concat!(
        "[Default Applications]\n",
        "x-scheme-handler/http=tabear.desktop;\n",
        "x-scheme-handler/https=tabear.desktop;\n",
        "text/html=firefox.desktop;\n",
    );
    fixture.write_mimeapps(both);
    assert_eq!(
        fixture.desk.ask(
            "xdg-settings",
            &["check", "default-web-browser", "tabear.desktop"]
        ),
        Some("no".to_owned())
    );
    assert!(is_default_at(&fixture.desk));
    assert_eq!(
        schemes_held(&fixture.desk),
        [("http".to_owned(), true), ("https".to_owned(), true)]
    );

    fixture.write_mimeapps(&both.replace(
        "x-scheme-handler/https=tabear.desktop;",
        "x-scheme-handler/https=firefox.desktop;",
    ));
    assert!(!is_default_at(&fixture.desk));
    assert_eq!(
        schemes_held(&fixture.desk),
        [("http".to_owned(), true), ("https".to_owned(), false)]
    );
}

#[test]
fn kde_names_its_browser_in_the_general_group_alone() {
    let globals = "[Colors:Window]\nBrowserApplication=no.desktop\n\n\
        [General]\nBrowserApplication[$e]=firefox.desktop\n";
    assert_eq!(
        browser_application_in(globals).as_deref(),
        Some("firefox.desktop")
    );
    assert_eq!(
        browser_application_in("[General]\nBrowserApplication=\n"),
        None
    );
    assert_eq!(
        browser_application_in("[KDE]\nBrowserApplication=x\n"),
        None
    );
    assert!(is_kde("ubuntu:KDE") && is_kde("kde") && !is_kde("GNOME"));
}

#[test]
fn on_kde_the_browser_it_names_must_be_ours_too() {
    let fixture = Fixture::new("kde-globals", Xdg::Double, true);
    fixture.answer_like_kde();
    fixture.write_mimeapps(
        "[Default Applications]\nx-scheme-handler/http=tabear.desktop;\n\
         x-scheme-handler/https=tabear.desktop;\n",
    );
    let mut desk = fixture.desk.clone();
    desk.overrides_for_tests
        .push(("XDG_CURRENT_DESKTOP", OsString::from("KDE")));
    let globals = fixture.root.join("config/kdeglobals");
    assert!(
        is_default_at(&desk),
        "no kdeglobals leaves the schemes to decide"
    );

    for (named, ours) in [
        ("firefox.desktop", false),
        ("tabear.desktop", true),
        ("tabear", true),
    ] {
        std::fs::write(&globals, format!("[General]\nBrowserApplication={named}\n")).unwrap();
        assert_eq!(is_default_at(&desk), ours, "{named}");
    }

    std::fs::write(&globals, "[General]\nBrowserApplication=firefox.desktop\n").unwrap();
    assert!(
        is_default_at(&fixture.desk),
        "outside KDE its browser is not asked"
    );
}

#[test]
fn unregistering_on_kde_hands_the_links_back_though_text_html_stayed_with_firefox() {
    let fixture = Fixture::new("kde-unregister", Xdg::Double, true);
    fixture.answer_like_kde();
    fixture.write_mimeapps(
        "[Default Applications]\nx-scheme-handler/http=tabear.desktop;firefox.desktop;\n\
         x-scheme-handler/https=tabear.desktop;firefox.desktop;\n\
         text/html=firefox.desktop;\n",
    );
    assert!(is_default_at(&fixture.desk));
    assert_eq!(unregister_at(&fixture.desk), Ok(()));
    assert!(!is_default_at(&fixture.desk));
    let text = fixture.mimeapps_text();
    assert!(!text.contains("tabear"), "{text}");
    assert_eq!(
        default_for(&fixture.desk, "x-scheme-handler/https").as_deref(),
        Some("firefox.desktop"),
        "{text}"
    );
}

#[test]
fn it_refuses_when_the_entry_is_not_installed() {
    let fixture = with_firefox_before("not-installed", Xdg::Double);
    fixture.uninstall("tabear.desktop");
    assert_eq!(fixture.register(), Err("notBundled".to_owned()));
    assert_eq!(fixture.mimeapps_text(), FIREFOX_FIRST);
}

#[test]
fn it_refuses_when_there_is_no_resident_beside() {
    let fixture = with_firefox_before("no-resident", Xdg::Double);
    let empty = fixture.root.join("none");
    assert_eq!(
        register_at(&fixture.desk, Some(&empty)),
        Err("notBundled".to_owned())
    );
    assert_eq!(
        register_at(&fixture.desk, None),
        Err("notBundled".to_owned())
    );
    assert_eq!(fixture.mimeapps_text(), FIREFOX_FIRST);
}

#[test]
fn it_refuses_when_the_entry_runs_another_program() {
    let fixture = with_firefox_before("other-program", Xdg::Double);
    let other = fixture.root.join("other");
    std::fs::create_dir_all(&other).unwrap();
    std::fs::write(other.join(RESIDENT), "#!/bin/sh\n").unwrap();
    fixture.install(
        "tabear.desktop",
        &format!("{} %u", other.join(RESIDENT).display()),
        BROWSER_TYPES,
    );
    assert_eq!(fixture.register(), Err("notBundled".to_owned()));
    assert_eq!(fixture.mimeapps_text(), FIREFOX_FIRST);
}

#[test]
fn it_registers_and_keeps_firefox_behind_with_the_xdg_double() {
    registers_and_keeps_firefox_behind(Xdg::Double);
}

#[test]
fn it_registers_and_keeps_firefox_behind_without_xdg_utils() {
    registers_and_keeps_firefox_behind(Xdg::Absent);
}

#[test]
fn removing_the_package_falls_back_to_firefox_with_the_xdg_double() {
    falls_back_to_firefox_when_the_package_is_removed(Xdg::Double);
}

#[test]
fn removing_the_package_falls_back_to_firefox_without_xdg_utils() {
    falls_back_to_firefox_when_the_package_is_removed(Xdg::Absent);
}

#[test]
fn unregistering_hands_links_to_firefox_with_the_xdg_double() {
    unregisters_to_the_previous_browser(Xdg::Double);
}

#[test]
fn unregistering_hands_links_to_firefox_without_xdg_utils() {
    unregisters_to_the_previous_browser(Xdg::Absent);
}

#[test]
fn unregistering_with_no_other_browser_reports_no_previous_browser() {
    for xdg in EVERY_MODE {
        let fixture = Fixture::new("alone", xdg, false);
        assert_eq!(fixture.register(), Ok(()));
        assert_eq!(
            unregister_at(&fixture.desk),
            Err("noPreviousBrowser".to_owned())
        );
    }
}

#[test]
fn unregistering_when_not_the_default_leaves_the_current_browser_alone() {
    for xdg in EVERY_MODE {
        let fixture = Fixture::new("not-default", xdg, true);
        std::fs::write(
            fixture.root.join("sys/applications/mimeinfo.cache"),
            "[MIME Cache]
x-scheme-handler/https=chromium.desktop;firefox.desktop;tabear.desktop;
",
        )
        .unwrap();
        fixture.write_mimeapps(
            "[Default Applications]
x-scheme-handler/https=firefox.desktop;tabear.desktop;
             image/png=eog.desktop;
",
        );
        assert!(!is_default_at(&fixture.desk));
        assert_eq!(unregister_at(&fixture.desk), Ok(()));
        let text = fixture.mimeapps_text();
        assert!(!text.contains("tabear"), "{text}");
        assert_eq!(
            fixture.mimeapps().defaults_for("x-scheme-handler/https"),
            ["firefox.desktop"],
            "{text}"
        );
        assert!(text.contains("image/png=eog.desktop;"), "{text}");
    }
}

#[test]
fn the_leftover_entry_of_an_earlier_package_is_never_kept_nor_handed_the_links() {
    const OURS: &str = "dev.rgdevment.linkunbound.desktop";
    for xdg in EVERY_MODE {
        let fixture = Fixture::new("leftover", xdg, true);
        let resident = format!("{} %u", fixture.beside.join(RESIDENT).display());
        fixture.install(OURS, &resident, BROWSER_TYPES);
        fixture.install("tabear.desktop", &resident, "");
        fixture.write_mimeapps(
            "[Default Applications]
x-scheme-handler/https=tabear.desktop;firefox.desktop;
",
        );

        assert_eq!(fixture.register(), Ok(()));
        let kept = fixture.mimeapps().defaults_for("x-scheme-handler/https");
        assert_eq!(kept[..2], [OURS, "firefox.desktop"]);
        assert!(
            !fixture.mimeapps_text().contains("tabear"),
            "{}",
            fixture.mimeapps_text()
        );

        assert_eq!(unregister_at(&fixture.desk), Ok(()));
        let text = fixture.mimeapps_text();
        assert!(!text.contains("tabear") && !text.contains(OURS), "{text}");
    }
}

#[test]
fn a_symlinked_list_stays_a_link_and_its_target_gets_the_change() {
    let fixture = Fixture::new("symlink", Xdg::Absent, true);
    let target = fixture.root.join("dotfiles/mimeapps.list");
    std::fs::create_dir_all(target.parent().unwrap()).unwrap();
    std::fs::write(&target, FIREFOX_FIRST).unwrap();
    std::fs::create_dir_all(fixture.root.join("config")).unwrap();
    std::os::unix::fs::symlink(&target, fixture.mimeapps_path()).unwrap();

    assert_eq!(fixture.register(), Ok(()));

    let link = std::fs::symlink_metadata(fixture.mimeapps_path()).unwrap();
    assert!(link.file_type().is_symlink());
    let kept = MimeApps::read(&target);
    assert_eq!(
        kept.defaults_for("x-scheme-handler/https"),
        ["tabear.desktop", "firefox.desktop"]
    );
}
