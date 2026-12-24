use super::{Replaced, Rule, RuleSet, Scope, Target};

fn rule(id: &str, scope: Scope, app: Option<&str>, browser: &str) -> Rule {
    Rule {
        id: id.to_owned(),
        scope,
        source_app: app.map(str::to_owned),
        target: Target {
            browser_id: browser.to_owned(),
            profile_id: None,
        },
        private: false,
    }
}

#[test]
fn two_rules_that_upsert_would_merge_cannot_hold_different_ids() {
    let a = rule(
        "x",
        Scope::Site("github.com".to_owned()),
        Some("Slack"),
        "chrome",
    );
    let b = rule(
        "y",
        Scope::Site("github.com".to_owned()),
        Some("slack"),
        "firefox",
    );
    assert_eq!(a.identity(), b.identity());

    let c = rule("z", Scope::Host("github.com".to_owned()), None, "chrome");
    assert_ne!(a.identity(), c.identity());
}

#[test]
fn saving_a_rule_names_it_after_what_it_covers() {
    let mut set = RuleSet::default();
    set.upsert(rule(
        "ignored",
        Scope::Site("github.com".to_owned()),
        None,
        "chrome",
    ));
    assert_eq!(set.rules[0].id, "site:github.com");
}

fn upserted(rules: &[(Scope, Option<&str>, &str)]) -> RuleSet {
    let mut set = RuleSet::default();
    for (scope, app, browser) in rules {
        set.upsert(rule("", scope.clone(), *app, browser));
    }
    set
}

#[test]
fn an_address_that_ends_like_an_app_and_that_app_s_rule_are_reached_each_by_its_own_id() {
    let set = upserted(&[
        (
            Scope::Url("https://x.test/@slack".to_owned()),
            None,
            "chrome",
        ),
        (
            Scope::Url("https://x.test/".to_owned()),
            Some("slack"),
            "edge",
        ),
    ]);
    assert_eq!(set.rules.len(), 2);
    assert_ne!(set.rules[0].id, set.rules[1].id);

    for (at, other) in [(0, 1), (1, 0)] {
        let id = set.rules[at].id.clone();

        let mut taken = set.clone();
        assert_eq!(taken.take(&id).map(|(from, _)| from), Some(at));
        assert_eq!(taken.rules, [set.rules[other].clone()]);

        let mut moved = set.clone();
        assert!(moved.retarget(
            &id,
            Target {
                browser_id: "firefox".to_owned(),
                profile_id: None,
            }
        ));
        assert_eq!(moved.rules[at].target.browser_id, "firefox");
        assert_eq!(moved.rules[other], set.rules[other]);

        let mut rewritten = set.clone();
        let edited = rule("", Scope::Host("y.test".to_owned()), None, "safari");
        assert_eq!(rewritten.replace(&id, edited), Replaced::Done);
        assert_eq!(rewritten.rules[at].id, "host:y.test");
        assert_eq!(rewritten.rules[other], set.rules[other]);
    }
}

#[test]
fn an_app_name_carrying_the_separators_cannot_spell_another_rule_s_id() {
    let url = |u: &str| Scope::Url(u.to_owned());
    for (one, another) in [
        ((url("u@b"), Some("c")), (url("u"), Some("b@c"))),
        ((url("x:any"), Some("a")), (Scope::Any, Some("a:url:x"))),
        ((url("u@slack"), None), (url("u"), Some("slack"))),
    ] {
        let first = rule("", one.0, one.1, "chrome").identity();
        let second = rule("", another.0, another.1, "chrome").identity();
        assert_ne!(first, second);
    }
}

#[test]
fn only_rules_that_share_an_id_are_named_again() {
    let shared = "url:https://x.test/@slack";
    let mut set = RuleSet {
        schema_version: 2,
        rules: vec![
            rule(
                shared,
                Scope::Url("https://x.test/@slack".to_owned()),
                None,
                "chrome",
            ),
            rule("migrated-0", Scope::Site("b.test".to_owned()), None, "edge"),
            rule(
                shared,
                Scope::Url("https://x.test/".to_owned()),
                Some("slack"),
                "firefox",
            ),
            rule(
                "site:a.test@slack",
                Scope::Site("a.test".to_owned()),
                Some("slack"),
                "safari",
            ),
        ],
    };

    set.tell_apart();

    let ids: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(
        ids,
        [
            shared,
            "migrated-0",
            "app:5:slack:url:https://x.test/",
            "site:a.test@slack"
        ]
    );
}
