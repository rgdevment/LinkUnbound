//! Beside the browsers, for a document on this machine: the apps Windows itself offers for its
//! type, as «Open with» lists them. A rule names one as it names a browser, by an id that starts
//! with `app:`, and what opens it is the shell, never a command line built here.

use std::collections::BTreeMap;

use linkunbound_core::{Browser, LaunchError, Store, data_dir, local_file_type};

use crate::Listed;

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
}

#[cfg(windows)]
mod platform {
    use super::Offered;

    pub fn offered(kind: &str) -> Vec<Offered> {
        linkunbound_win::apps_for(&format!(".{kind}"))
            .into_iter()
            .map(|app| Offered {
                key: app.key,
                name: app.name,
                icon: app.icon,
            })
            .collect()
    }

    pub fn open(key: &str, kind: &str, path: &std::path::Path) -> bool {
        linkunbound_win::open_with(key, &format!(".{kind}"), path)
    }

    pub fn key_of(exe: &str) -> String {
        linkunbound_win::app_key(exe)
    }

    pub fn is_this_package(key: &str) -> bool {
        linkunbound_win::is_this_package(key)
    }

    pub fn icon(source: &str, id: &str, side: u32) -> Option<String> {
        let dir = linkunbound_core::data_dir().join("icons");
        linkunbound_win::icon_for(source, id, &dir, side).map(|p| p.to_string_lossy().into_owned())
    }
}

#[cfg(not(windows))]
mod platform {
    use super::Offered;

    pub fn offered(_kind: &str) -> Vec<Offered> {
        Vec::new()
    }

    pub fn open(_key: &str, _kind: &str, _path: &std::path::Path) -> bool {
        false
    }

    pub fn key_of(exe: &str) -> String {
        exe.to_owned()
    }

    pub fn is_this_package(_key: &str) -> bool {
        false
    }

    pub fn icon(_source: &str, _id: &str, _side: u32) -> Option<String> {
        None
    }
}

fn is_this_app(key: &str) -> bool {
    key.to_ascii_lowercase().ends_with("linkunbound-shell.exe") || platform::is_this_package(key)
}

/// The apps worth a row: not one of the browsers already listed, under its program or its name,
/// and not this app, which would only hand the document back to itself.
fn worth_a_row(offered: Vec<Offered>, browsers: &[Browser]) -> Vec<Offered> {
    let programs: Vec<String> = browsers.iter().map(|b| platform::key_of(&b.exe)).collect();
    offered
        .into_iter()
        .filter(|app| {
            !is_this_app(&app.key)
                && !programs
                    .iter()
                    .any(|program| program.eq_ignore_ascii_case(&app.key))
                && !browsers
                    .iter()
                    .any(|b| b.name.eq_ignore_ascii_case(&app.name))
        })
        .collect()
}

/// The apps that can be chosen for this type, in settings or by a rule.
#[must_use]
pub fn apps_of_type(kind: &str, browsers: &[Browser]) -> Vec<Offered> {
    worth_a_row(platform::offered(kind), browsers)
}

/// Of what is offered, the apps chosen, in the order they were chosen: one chosen that Windows
/// no longer offers for the type is left out.
fn chosen_of(offered: &[Offered], chosen: &[String]) -> Vec<Offered> {
    chosen
        .iter()
        .filter_map(|key| offered.iter().find(|app| &app.key == key).cloned())
        .take(MOST_APPS)
        .collect()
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
            icon: platform::icon(&app.icon, &id, icon_side),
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
pub fn listed(browsers: &[Browser], url: &str, icon_side: u32) -> Vec<Listed> {
    let file_apps = local_file_type(url)
        .and_then(|_| Store::at(data_dir()).browsers().ok())
        .map(|config| config.file_apps)
        .unwrap_or_default();
    with_apps(
        crate::destinations(browsers),
        browsers,
        &file_apps,
        url,
        icon_side,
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
    let key = id.strip_prefix(APP)?;
    kinds.iter().find_map(|kind| {
        platform::offered(kind)
            .into_iter()
            .find(|app| app.key == key)
    })
}

/// What a notice calls the destination: the app's own name when it is one.
#[must_use]
pub fn named(id: &str, url: &str) -> String {
    id.strip_prefix(APP)
        .and_then(|key| {
            let kind = local_file_type(url)?;
            platform::offered(&kind)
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
    let Some(key) = id.strip_prefix(APP) else {
        return linkunbound_core::launch(browsers, id, profile, private, url);
    };
    let opened = !is_this_app(key)
        && local_file_type(url)
            .zip(linkunbound_core::local_document_path(url))
            .is_some_and(|(kind, path)| platform::open(key, &kind, &path));
    if opened {
        Ok(())
    } else {
        Err(LaunchError::UnknownBrowser(id.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::{Offered, is_app, is_this_app, launch, worth_a_row};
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
                app(&super::platform::key_of(&browsers[0].exe), "Vivaldi"),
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
}
