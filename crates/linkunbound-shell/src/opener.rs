//! Beside the browsers, for a document on this machine: the apps Windows itself offers for its
//! type, as «Open with» lists them. A rule names one as it names a browser, by an id that starts
//! with `app:`, and what opens it is the shell, never a command line built here.

use std::collections::BTreeMap;
use std::path::Path;

use linkunbound_core::{Browser, LaunchError, Store, local_file_type};

use crate::Listed;
use crate::platform::{Current, Focus, OpenWith};

pub const APP: &str = "app:";

/// Past the browsers a picker has room for a few more, and a machine where every app claims
/// every type would otherwise push the browsers off the screen.
const MOST_APPS: usize = 6;

#[must_use]
pub fn is_app(id: &str) -> bool {
    id.starts_with(APP)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offered {
    pub key: String,
    pub name: String,
    pub icon: String,
    pub package: Option<String>,
}

fn is_this_app(key: &str) -> bool {
    key.to_ascii_lowercase().ends_with("linkunbound-shell.exe") || Current.is_this_package(key)
}

/// The browsers already listed, as an offered app would name them.
struct BrowsersListed<'a> {
    browsers: &'a [Browser],
    programs: Vec<String>,
    packages: Vec<String>,
}

impl BrowsersListed<'_> {
    fn has(&self, app: &Offered) -> bool {
        self.programs
            .iter()
            .any(|program| program.eq_ignore_ascii_case(&app.key))
            || self
                .browsers
                .iter()
                .any(|b| b.name.eq_ignore_ascii_case(&app.name))
            || app.package.as_deref().is_some_and(|theirs| {
                self.packages
                    .iter()
                    .any(|package| package.eq_ignore_ascii_case(theirs))
            })
    }
}

/// The apps worth a row: not one of the browsers already listed, under its program, its name or
/// its package, and not this app, which would only hand the document back to itself.
fn worth_a_row(offered: Vec<Offered>, browsers: &[Browser]) -> Vec<Offered> {
    let listed = BrowsersListed {
        browsers,
        programs: browsers.iter().map(|b| Current.key_of(&b.exe)).collect(),
        packages: browsers
            .iter()
            .filter_map(|b| Current.package_of(&b.exe))
            .collect(),
    };
    offered
        .into_iter()
        .filter(|app| !is_this_app(&app.key) && !listed.has(app))
        .collect()
}

/// The apps that can be chosen for this type, in settings or by a rule.
#[must_use]
pub fn apps_of_type(kind: &str, browsers: &[Browser]) -> Vec<Offered> {
    worth_a_row(Current.offered(kind), browsers)
}

/// A key as saved, in a list or in a rule, as an offered app's key reads today.
#[must_use]
pub fn current_key(saved: &str) -> String {
    Current.current_key(saved)
}

/// A rule's destination as it reads today: an app's key may have been saved by an older version.
#[must_use]
pub fn current_id(id: &str) -> String {
    id.strip_prefix(APP)
        .map_or_else(|| id.to_owned(), |key| format!("{APP}{}", current_key(key)))
}

/// Of what is offered, the apps chosen, in the order they were chosen: one chosen that Windows
/// no longer offers for the type is left out, and one chosen twice is listed once.
pub(crate) fn chosen_of(offered: &[Offered], chosen: &[String]) -> Vec<Offered> {
    let mut found: Vec<Offered> = Vec::new();
    for key in chosen.iter().map(|key| current_key(key)) {
        if let Some(app) = offered.iter().find(|app| app.key == key)
            && !found.iter().any(|one| one.key == key)
        {
            found.push(app.clone());
        }
    }
    found.truncate(MOST_APPS);
    found
}

/// The rows for a link: the browsers, and for a document on this machine the apps the person
/// chose for its type after them. Nothing is chosen until the person chooses it.
#[must_use]
pub fn with_apps(
    mut listed: Vec<Listed>,
    browsers: &[Browser],
    file_apps: &BTreeMap<String, Vec<String>>,
    url: &str,
    icon_side: u32,
    icons: &Path,
) -> Vec<Listed> {
    let Some(chosen) = local_file_type(url).and_then(|kind| {
        let picked = file_apps.get(&kind).filter(|picked| !picked.is_empty())?;
        Some(chosen_of(&apps_of_type(&kind, browsers), picked))
    }) else {
        return listed;
    };
    for app in chosen {
        let id = format!("{APP}{}", app.key);
        listed.push(Listed {
            icon: Current.app_icon(&app.icon, &id, icons, icon_side),
            browser_id: id,
            profile_id: None,
            name: app.name,
            profile: String::new(),
            can_private: false,
            key: None,
        });
    }
    listed
}

/// The browsers a picker lists, and for a document on this machine the apps after them.
#[must_use]
pub fn listed(browsers: &[Browser], url: &str, icon_side: u32, data: &Path) -> Vec<Listed> {
    let file_apps = local_file_type(url)
        .and_then(|_| Store::at(data).browsers().ok())
        .map(|config| config.file_apps)
        .unwrap_or_default();
    with_apps(
        crate::destinations(browsers),
        browsers,
        &file_apps,
        url,
        icon_side,
        &data.join("icons"),
    )
}

/// What a notice calls a rule's destination: the browser's name, the app's, or failing both the id.
#[must_use]
pub fn called(browsers: &[Browser], id: &str, url: &str) -> String {
    browsers
        .iter()
        .find(|b| b.id == id)
        .map_or_else(|| named(id, url), |b| b.name.clone())
}

/// An app, looked for among the apps of the types given: `None` once it is gone.
#[must_use]
pub fn app_found(id: &str, kinds: &[&str]) -> Option<Offered> {
    let key = current_key(id.strip_prefix(APP)?);
    kinds
        .iter()
        .find_map(|kind| Current.offered(kind).into_iter().find(|app| app.key == key))
}

/// What a notice calls the destination: the app's own name when it is one.
#[must_use]
pub fn named(id: &str, url: &str) -> String {
    id.strip_prefix(APP)
        .and_then(|key| {
            let key = current_key(key);
            let kind = local_file_type(url)?;
            Current
                .offered(&kind)
                .into_iter()
                .find(|app| app.key == key)
        })
        .map_or_else(|| id.to_owned(), |app| app.name)
}

/// A browser is started as before; an app is asked through the shell to open the document. An
/// app has no private window to give, so the request for one is let go rather than refused.
pub fn launch(
    browsers: &[Browser],
    id: &str,
    profile: Option<&str>,
    private: bool,
    url: &str,
) -> Result<(), LaunchError> {
    let began = std::time::Instant::now();
    let launched = started(browsers, id, profile, private, url);
    linkunbound_core::capture::slow(
        linkunbound_core::capture::SLOW_LAUNCH,
        began.elapsed(),
        linkunbound_core::capture::LAUNCH_SLOW_AFTER,
    );
    launched
}

fn started(
    browsers: &[Browser],
    id: &str,
    profile: Option<&str>,
    private: bool,
    url: &str,
) -> Result<(), LaunchError> {
    let Some(key) = id.strip_prefix(APP).map(current_key) else {
        let token = Current.token_for_whoever_opens_next();
        return linkunbound_core::launch(browsers, id, profile, private, url, token.as_deref());
    };
    let opened = !is_this_app(&key)
        && local_file_type(url)
            .zip(linkunbound_core::local_document_path(url))
            .is_some_and(|(kind, path)| Current.open(&key, &kind, &path));
    if opened {
        Ok(())
    } else {
        Err(LaunchError::UnknownBrowser(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::{Offered, is_app, is_this_app, launch, worth_a_row};
    use crate::platform::OpenWith;
    use linkunbound_core::Browser;

    fn browser(name: &str, exe: &str) -> Browser {
        Browser {
            id: name.to_lowercase(),
            name: name.to_owned(),
            exe: exe.to_owned(),
            profiles: Vec::new(),
            extra_args: Vec::new(),
            private_flag: None,
            icon_path: None,
            custom: false,
            hidden: false,
            hidden_profiles: Default::default(),
            profile_order: Default::default(),
            keys: Default::default(),
        }
    }

    fn app(key: &str, name: &str) -> Offered {
        Offered {
            key: key.to_owned(),
            name: name.to_owned(),
            icon: String::new(),
            package: None,
        }
    }

    #[test]
    fn a_browser_already_listed_and_this_app_are_not_offered_again() {
        let browsers = [browser(
            "Vivaldi",
            r"C:\Apps\Vivaldi\Application\vivaldi.exe",
        )];
        let kept = worth_a_row(
            vec![
                app(&super::Current.key_of(&browsers[0].exe), "Vivaldi"),
                app("DuckDuckGo", "vivaldi"),
                app("programs/linkunbound-shell.exe", "LinkUnbound"),
                app("irfanview/i_view64.exe", "IrfanView"),
                app("Photos", "Photos"),
            ],
            &browsers,
        );
        let names: Vec<&str> = kept.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["IrfanView", "Photos"]);
    }

    fn packaged(key: &str, name: &str, package: Option<&str>) -> Offered {
        Offered {
            package: package.map(str::to_owned),
            ..app(key, name)
        }
    }

    #[test]
    fn an_app_of_a_package_already_listed_is_not_offered_again() {
        let duck = "63909duckduckgoinc.duckduckgoprivatebrowser_qzdjx70tn762j";
        let browsers = [browser(
            "DuckDuckGo Browser",
            r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\Duck\DuckDuckGoBrowser.exe",
        )];
        let listed = super::BrowsersListed {
            browsers: &browsers,
            programs: vec!["duck/duckduckgobrowser.exe".to_owned()],
            packages: vec![duck.to_owned()],
        };
        assert!(listed.has(&packaged(
            "windowsbrowser/duckduckgo.exe",
            "DuckDuckGo",
            Some(duck)
        )));
        assert!(listed.has(&packaged(
            "windowsbrowser/duckduckgo.exe",
            "DuckDuckGo",
            Some(&duck.to_uppercase())
        )));
        assert!(!listed.has(&packaged(
            "thebrowsercompany.arc/arc.exe",
            "Arc",
            Some("thebrowsercompany.arc_ttt1ap7aakyb4")
        )));
        assert!(!listed.has(&packaged("irfanview/i_view64.exe", "IrfanView", None)));
    }

    #[test]
    fn a_store_browser_program_is_left_out_where_the_system_knows_its_package() {
        let alias = r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\63909DuckDuckGoInc.DuckDuckGoPrivateBrowser_qzdjx70tn762j\DuckDuckGoBrowser.exe";
        let offered = vec![packaged(
            "windowsbrowser/duckduckgo.exe",
            "DuckDuckGo",
            Some("63909duckduckgoinc.duckduckgoprivatebrowser_qzdjx70tn762j"),
        )];
        let kept = worth_a_row(offered, &[browser("DuckDuckGo Browser", alias)]);
        assert_eq!(kept.is_empty(), super::Current.package_of(alias).is_some());
    }

    #[test]
    fn no_more_apps_than_a_picker_has_room_for() {
        let many: Vec<Offered> = (0..20)
            .map(|at| app(&format!("a/{at}.exe"), &format!("App {at}")))
            .collect();
        let all: Vec<String> = many.iter().map(|one| one.key.clone()).collect();
        assert_eq!(super::chosen_of(&many, &all).len(), super::MOST_APPS);
    }

    #[test]
    fn the_apps_chosen_come_in_the_order_chosen_and_only_while_still_offered() {
        let offered = [app("Photos", "Photos"), app("gimp/gimp.exe", "GIMP")];
        let chosen = ["gimp/gimp.exe", "gone/gone.exe", "Photos"].map(str::to_owned);
        let names: Vec<String> = super::chosen_of(&offered, &chosen)
            .into_iter()
            .map(|one| one.name)
            .collect();
        assert_eq!(names, ["GIMP", "Photos"]);
    }

    #[test]
    fn an_app_chosen_twice_is_listed_once() {
        let offered = [app("gimp/gimp.exe", "GIMP")];
        let chosen = ["gimp/gimp.exe", "gimp/gimp.exe"].map(str::to_owned);
        assert_eq!(super::chosen_of(&offered, &chosen).len(), 1);
    }

    #[test]
    fn a_rule_naming_a_browser_or_an_app_of_today_keeps_its_id() {
        assert_eq!(super::current_id("vivaldi"), "vivaldi");
        assert_eq!(
            super::current_id("app:irfanview/i_view64.exe"),
            "app:irfanview/i_view64.exe"
        );
    }

    #[test]
    fn an_app_is_told_from_a_browser_by_its_id() {
        assert!(is_app("app:irfanview/i_view64.exe"));
        assert!(!is_app("vivaldi"));
    }

    /// A web link never goes to an app, whatever a rule says: only a document on this machine can.
    #[test]
    fn an_app_is_never_handed_a_web_link() {
        let refused = launch(
            &[],
            "app:irfanview/i_view64.exe",
            None,
            false,
            "https://a.test/x.webp",
        );
        assert!(refused.is_err());
    }

    #[test]
    fn this_app_is_known_by_its_program_whatever_the_case() {
        assert!(is_this_app("programs/LinkUnbound-Shell.EXE"));
        assert!(!is_this_app("irfanview/i_view64.exe"));
    }

    #[test]
    fn this_app_is_never_launched_as_an_app_for_a_document() {
        assert!(
            launch(
                &[],
                "app:programs/linkunbound-shell.exe",
                None,
                false,
                "file:///C:/Users/ana/Report.pdf"
            )
            .is_err()
        );
    }

    fn row(id: &str) -> crate::Listed {
        crate::Listed {
            browser_id: id.to_owned(),
            profile_id: None,
            name: id.to_owned(),
            profile: String::new(),
            can_private: false,
            icon: None,
            key: None,
        }
    }

    fn chosen(kind: &str, key: &str) -> std::collections::BTreeMap<String, Vec<String>> {
        [(kind.to_owned(), vec![key.to_owned()])].into()
    }

    const NO_SUCH_APP: &str = "linkunbound-test-no-such-app";
    const A_DOCUMENT: &str = "file:///C:/Users/ana/Report.pdf";

    fn ids(listed: &[crate::Listed]) -> Vec<&str> {
        listed.iter().map(|one| one.browser_id.as_str()).collect()
    }

    #[test]
    fn a_web_link_keeps_the_browsers_alone() {
        let listed = super::with_apps(
            vec![row("vivaldi")],
            &[],
            &chosen("pdf", NO_SUCH_APP),
            "https://a.test/x.pdf",
            32,
            std::path::Path::new("icons"),
        );
        assert_eq!(ids(&listed), ["vivaldi"]);
    }

    #[test]
    fn a_document_with_no_app_chosen_keeps_the_browsers_alone() {
        let nothing = super::with_apps(
            vec![row("vivaldi")],
            &[],
            &std::collections::BTreeMap::new(),
            A_DOCUMENT,
            32,
            std::path::Path::new("icons"),
        );
        let empty = super::with_apps(
            vec![row("vivaldi")],
            &[],
            &[("pdf".to_owned(), Vec::new())].into(),
            A_DOCUMENT,
            32,
            std::path::Path::new("icons"),
        );
        assert_eq!(ids(&nothing), ["vivaldi"]);
        assert_eq!(ids(&empty), ["vivaldi"]);
    }

    #[test]
    fn an_app_chosen_that_the_system_no_longer_offers_gets_no_row() {
        let listed = super::with_apps(
            vec![row("vivaldi")],
            &[],
            &chosen("pdf", NO_SUCH_APP),
            A_DOCUMENT,
            32,
            std::path::Path::new("icons"),
        );
        assert_eq!(ids(&listed), ["vivaldi"]);
    }

    #[test]
    fn a_destination_is_called_by_its_browser_then_its_app_then_its_id() {
        let browsers = [browser("Vivaldi", "vivaldi.exe")];
        assert_eq!(super::called(&browsers, "vivaldi", A_DOCUMENT), "Vivaldi");
        let app_id = format!("app:{NO_SUCH_APP}");
        assert_eq!(super::called(&browsers, &app_id, A_DOCUMENT), app_id);
        assert_eq!(super::named("gone", "https://a.test"), "gone");
        assert_eq!(super::named(&app_id, "https://a.test"), app_id);
    }

    #[test]
    fn an_app_is_found_only_by_an_app_id_the_system_still_offers() {
        assert!(super::app_found("vivaldi", &["pdf"]).is_none());
        assert!(super::app_found(&format!("app:{NO_SUCH_APP}"), &["pdf", "txt"]).is_none());
        assert!(super::app_found(&format!("app:{NO_SUCH_APP}"), &[]).is_none());
    }

    #[test]
    fn a_browser_is_launched_as_before_and_an_unknown_one_is_refused() {
        assert!(super::launch(&[], "nobody", None, false, "https://a.test").is_err());
    }
}
