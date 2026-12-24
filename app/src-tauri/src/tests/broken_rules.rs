use super::describe;
use crate::tests::detected;
use linkunbound_core::{Browser, Rule, Scope, Target};

fn rule_for(browser: &str, profile: Option<&str>) -> Rule {
    Rule {
        id: "r1".to_owned(),
        scope: Scope::Site("github.com".to_owned()),
        source_app: None,
        target: Target {
            browser_id: browser.to_owned(),
            profile_id: profile.map(str::to_owned),
        },
        private: false,
    }
}

#[test]
fn a_rule_pointing_at_a_browser_that_is_gone_is_not_called_resolved() {
    let installed = [detected("chrome")];

    let live = describe(&rule_for("chrome", Some("Default")), &installed);
    assert!(live.resolved);
    assert_eq!(live.browser.as_deref(), Some("Google Chrome"));
    assert_eq!(live.profile.as_deref(), Some("Personal"));

    let gone = describe(&rule_for("brave", None), &installed);
    assert!(
        !gone.resolved,
        "an uninstalled browser must not read as live"
    );
    assert_eq!(
        gone.browser.as_deref(),
        Some("brave"),
        "and it still names what it was"
    );
}

#[test]
fn a_rule_of_a_removed_browser_added_by_hand_does_not_name_it_by_its_id() {
    // The last two are the ones 1.x gave to a new browser and to a copy.
    for id in [
        "custom-1",
        "custom-my-browser",
        "custom-chrome-copy-1712345678901",
    ] {
        let gone = describe(&rule_for(id, None), &[detected("chrome")]);
        assert!(!gone.resolved);
        assert_eq!(gone.browser, None, "{id}");
    }
    let there = describe(&rule_for("custom-1", None), &[detected("custom-1")]);
    assert_eq!(there.browser.as_deref(), Some("Google Chrome"));
}

#[test]
fn a_rule_whose_profile_is_gone_says_so_apart_from_a_gone_browser() {
    let installed = [detected("chrome")];
    let profile = describe(&rule_for("chrome", Some("Work")), &installed);
    assert!(!profile.resolved);
    assert!(profile.profile_gone);
    let browser = describe(&rule_for("brave", Some("Work")), &installed);
    assert!(!browser.resolved);
    assert!(
        !browser.profile_gone,
        "the browser itself is what is missing"
    );
    assert!(!describe(&rule_for("chrome", Some("Default")), &installed).profile_gone);
}

#[test]
fn a_private_rule_whose_browser_opens_no_private_window_is_not_called_resolved() {
    let private = Rule {
        private: true,
        ..rule_for("chrome", None)
    };
    let without = [Browser {
        private_flag: None,
        ..detected("chrome")
    }];

    let stuck = describe(&private, &without);
    assert!(!stuck.resolved, "the launch refuses it every time");
    assert!(stuck.private_gone);
    assert!(!stuck.profile_gone);

    let plain = describe(&rule_for("chrome", None), &without);
    assert!(plain.resolved && !plain.private_gone);
    let able = describe(&private, &[detected("chrome")]);
    assert!(able.resolved && !able.private_gone);
    let removed = describe(&private, &[]);
    assert!(!removed.resolved && !removed.private_gone);
}

#[test]
fn a_rule_carries_the_destination_it_was_saved_with() {
    let view = describe(&rule_for("chrome", Some("Default")), &[detected("chrome")]);
    assert_eq!(view.browser_id, "chrome");
    assert_eq!(view.profile_id.as_deref(), Some("Default"));
}
