use crate::{Browser, LaunchRefused, RuleSet, host_of};
use linkunbound_platform::{Current, Launching};

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("no browser is registered under {0}")]
    UnknownBrowser(String),
    #[error(transparent)]
    Refused(#[from] LaunchRefused),
    #[error("the browser would not start: {0}")]
    Spawn(#[from] std::io::Error),
}

/// The URL is never taken from the webview: it comes from the state the core
/// already validated, so the argument-injection guard stays on the path. `token` is the
/// compositor's leave for the browser to take the front, where there is one.
pub fn open(
    browsers: &[Browser],
    browser_id: &str,
    profile_id: Option<&str>,
    private: bool,
    url: &str,
    token: Option<&str>,
) -> Result<(), LaunchError> {
    open_on(
        &Current, browsers, browser_id, profile_id, private, url, token,
    )
}

fn open_on(
    system: &impl Launching,
    browsers: &[Browser],
    browser_id: &str,
    profile_id: Option<&str>,
    private: bool,
    url: &str,
    token: Option<&str>,
) -> Result<(), LaunchError> {
    let browser = browsers
        .iter()
        .find(|b| b.id == browser_id)
        .ok_or_else(|| LaunchError::UnknownBrowser(browser_id.to_owned()))?;

    let args = if system.takes_only_links(&browser.exe) {
        if private {
            return Err(LaunchRefused::PrivateImpossible.into());
        }
        vec![url.to_owned()]
    } else {
        browser.launch(profile_id, private, url)?
    };
    system.spawn(&browser.exe, &args, token)?;
    Ok(())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    pub browser_id: String,
    pub profile_id: Option<String>,
    pub private: bool,
}

#[must_use]
pub fn where_ours_opens(
    browsers: &[Browser],
    rules: Option<&RuleSet>,
    url: &str,
) -> Option<Destination> {
    let ruled = rules
        .zip(host_of(url))
        .and_then(|(rules, host)| rules.resolve_from(url, &host, None))
        .filter(|rule| browsers.iter().any(|b| b.id == rule.target.browser_id));
    if let Some(rule) = ruled {
        return Some(Destination {
            browser_id: rule.target.browser_id.clone(),
            profile_id: rule.target.profile_id.clone(),
            private: rule.private,
        });
    }
    browsers.iter().find(|b| !b.hidden).map(|b| Destination {
        browser_id: b.id.clone(),
        profile_id: None,
        private: false,
    })
}

pub fn spawn_and_forget(command: &mut std::process::Command) -> Result<(), std::io::Error> {
    let child = command.spawn()?;
    Current.forget(child);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Profile, Rule, Scope, Target};
    use linkunbound_platform::fake::{self, WindowsLike};

    fn catalogue() -> Vec<Browser> {
        vec![Browser {
            id: "chrome".to_owned(),
            name: "Chrome".to_owned(),
            exe: "definitely-not-a-real-binary".to_owned(),
            profiles: vec![Profile {
                id: "Profile 2".to_owned(),
                name: "Work".to_owned(),
                args: vec!["--profile-directory=Profile 2".to_owned()],
                ..Default::default()
            }],
            private_flag: Some("--incognito".to_owned()),
            ..Default::default()
        }]
    }

    fn browser_named(id: &str, hidden: bool) -> Browser {
        Browser {
            id: id.to_owned(),
            hidden,
            ..catalogue().remove(0)
        }
    }

    fn rules_for(site: &str, browser: &str, profile: Option<&str>, private: bool) -> RuleSet {
        RuleSet {
            schema_version: 1,
            rules: vec![Rule {
                id: format!("site:{site}"),
                scope: Scope::Site(site.to_owned()),
                source_app: None,
                target: Target {
                    browser_id: browser.to_owned(),
                    profile_id: profile.map(str::to_owned),
                },
                private,
            }],
        }
    }

    const PAGE: &str = "https://github.com/rgment-dev/LinkUnbound/releases/latest";

    #[test]
    fn a_rule_for_the_site_of_the_page_picks_its_browser_profile_and_private_flag() {
        let browsers = [browser_named("edge", false), browser_named("chrome", false)];
        let rules = rules_for("github.com", "chrome", Some("Profile 2"), true);
        let to = where_ours_opens(&browsers, Some(&rules), PAGE).unwrap();
        assert_eq!(
            to,
            Destination {
                browser_id: "chrome".to_owned(),
                profile_id: Some("Profile 2".to_owned()),
                private: true,
            }
        );
    }

    #[test]
    fn a_rule_whose_browser_is_not_installed_falls_back_to_the_first_visible_browser() {
        let browsers = [browser_named("edge", false), browser_named("chrome", false)];
        let rules = rules_for("github.com", "gone", Some("Profile 2"), true);
        let to = where_ours_opens(&browsers, Some(&rules), PAGE).unwrap();
        assert_eq!(to.browser_id, "edge");
        assert_eq!(to.profile_id, None);
        assert!(!to.private);
    }

    #[test]
    fn a_rule_for_another_site_does_not_apply() {
        let browsers = [browser_named("edge", false), browser_named("chrome", false)];
        let rules = rules_for("other.test", "chrome", None, true);
        let to = where_ours_opens(&browsers, Some(&rules), PAGE).unwrap();
        assert_eq!(to.browser_id, "edge");
        assert!(!to.private);
    }

    #[test]
    fn with_no_rules_the_first_visible_browser_is_chosen() {
        let browsers = [browser_named("edge", false), browser_named("chrome", false)];
        let to = where_ours_opens(&browsers, None, PAGE).unwrap();
        assert_eq!(to.browser_id, "edge");
    }

    #[test]
    fn a_hidden_first_browser_is_skipped() {
        let browsers = [browser_named("edge", true), browser_named("chrome", false)];
        let to = where_ours_opens(&browsers, None, PAGE).unwrap();
        assert_eq!(to.browser_id, "chrome");
    }

    #[test]
    fn only_hidden_browsers_leave_nowhere_to_open() {
        let browsers = [browser_named("edge", true)];
        assert_eq!(where_ours_opens(&browsers, None, PAGE), None);
    }

    #[test]
    fn no_browsers_leave_nowhere_to_open() {
        let rules = rules_for("github.com", "chrome", None, false);
        assert_eq!(where_ours_opens(&[], Some(&rules), PAGE), None);
    }

    #[test]
    fn a_browser_that_is_not_in_the_catalogue_is_refused_by_name() {
        let err = open(&catalogue(), "ghost", None, false, "https://a.test", None).unwrap_err();
        assert!(matches!(err, LaunchError::UnknownBrowser(id) if id == "ghost"));
    }

    #[test]
    fn a_promise_that_cannot_be_kept_never_reaches_the_process() {
        let err = open(
            &catalogue(),
            "chrome",
            Some("gone"),
            false,
            "https://a.test",
            None,
        )
        .unwrap_err();
        assert!(matches!(
            err,
            LaunchError::Refused(LaunchRefused::ProfileGone(_))
        ));
    }

    #[test]
    fn a_browser_that_takes_only_links_gets_the_link_whatever_was_saved_and_never_a_private_one() {
        let exe = "definitely-not-a-real-binary";
        let system = fake::System::<WindowsLike>::new()
            .with_installed(exe)
            .with_only_links(exe);
        let mut browsers = catalogue();
        browsers[0].extra_args = vec!["--disable-sync".to_owned()];
        let sent = |profile, private| {
            open_on(
                &system,
                &browsers,
                "chrome",
                profile,
                private,
                "https://a.test",
                None,
            )
        };
        for profile in [None, Some("Profile 2"), Some("gone")] {
            sent(profile, false).expect("the link is opened");
        }
        let link = (exe.to_owned(), vec!["https://a.test".to_owned()]);
        assert_eq!(system.spawned(), vec![link; 3]);
        assert!(matches!(
            sent(None, true).unwrap_err(),
            LaunchError::Refused(LaunchRefused::PrivateImpossible)
        ));
        assert_eq!(system.spawned().len(), 3, "nothing opened in plain sight");
    }

    /// A path that names nothing has to fail here rather than at the browser, which nothing
    /// waits for: `open` would exit non-zero into a void and the picker would report success.
    #[test]
    fn a_browser_whose_path_names_nothing_is_reported_rather_than_handed_over() {
        let err = open(&catalogue(), "chrome", None, false, "https://a.test", None).unwrap_err();
        assert!(matches!(err, LaunchError::Spawn(_)));
    }

    /// What the browser is asked to start is its own path and the arguments the core settled.
    #[test]
    fn the_browser_is_handed_its_path_and_the_settled_arguments_once() {
        let system =
            fake::System::<WindowsLike>::new().with_installed("definitely-not-a-real-binary");
        open_on(
            &system,
            &catalogue(),
            "chrome",
            Some("Profile 2"),
            true,
            "https://a.test",
            Some("a-token"),
        )
        .expect("an installed browser starts");
        let expected = catalogue()[0]
            .launch(Some("Profile 2"), true, "https://a.test")
            .expect("a kept promise");
        assert_eq!(
            system.spawned(),
            [("definitely-not-a-real-binary".to_owned(), expected)]
        );
        assert_eq!(system.tokens(), [Some("a-token".to_owned())]);
    }

    #[test]
    fn a_refused_launch_never_asks_the_system_for_a_process() {
        let system =
            fake::System::<WindowsLike>::new().with_installed("definitely-not-a-real-binary");
        assert!(
            open_on(
                &system,
                &catalogue(),
                "ghost",
                None,
                false,
                "https://a.test",
                None
            )
            .is_err()
        );
        assert!(
            open_on(
                &system,
                &catalogue(),
                "chrome",
                Some("gone"),
                false,
                "https://a.test",
                None
            )
            .is_err()
        );
        assert!(system.spawned().is_empty());
    }

    #[test]
    fn a_program_that_is_not_there_is_reported_rather_than_forgotten() {
        let nowhere = std::env::temp_dir()
            .join("linkunbound-launch-nowhere")
            .join("browser");
        assert!(spawn_and_forget(&mut std::process::Command::new(nowhere)).is_err());
    }

    #[test]
    fn a_program_that_is_not_there_is_an_error_and_one_that_is_runs_and_is_let_go() {
        let missing = spawn_and_forget(&mut std::process::Command::new(
            "definitely-not-a-real-binary",
        ));
        assert!(missing.is_err());
        let me = std::env::current_exe().expect("this test binary");
        let mut quick = std::process::Command::new(me);
        quick.arg("--list");
        quick.stdout(std::process::Stdio::null());
        assert!(spawn_and_forget(&mut quick).is_ok());
    }
}
