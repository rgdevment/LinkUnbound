use std::cmp::Reverse;

use serde::{Deserialize, Serialize};

pub use crate::scope::{Scope, file_type_named, is_public_suffix, site_of};

/// The app a link came from. `key` is what a rule saves and stays put, a Mac bundle id or a
/// Windows executable; `label` is what the person reads, and on a Mac follows the language.
/// A rule answers to either, so one saved by the name the person reads still holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Origin {
    pub key: String,
    pub label: String,
}

impl Origin {
    #[must_use]
    pub fn named(name: &str) -> Self {
        Self {
            key: name.to_owned(),
            label: name.to_owned(),
        }
    }

    #[must_use]
    pub fn answers_to(&self, said: &str) -> bool {
        same_name(said, &self.key) || same_name(said, &self.label)
    }
}

/// Some apps name themselves with an invisible direction mark in front (WhatsApp is
/// `\u{200E}WhatsApp`); a person typing the name never types it, and a rule must still match.
#[must_use]
pub fn visible(name: &str) -> String {
    name.chars()
        .filter(|c| {
            !matches!(c, '\u{061C}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{2069}' | '\u{FEFF}')
        })
        .collect()
}

fn replaces(existing: &Rule, rule: &Rule, origin: Option<&Origin>) -> bool {
    if existing.scope != rule.scope {
        return false;
    }
    if same_origin(existing.source_app.as_deref(), rule.source_app.as_deref()) {
        return true;
    }
    match (
        rule.source_app.as_ref(),
        existing.source_app.as_deref(),
        origin,
    ) {
        (Some(_), Some(saved), Some(origin)) => origin.answers_to(saved),
        _ => false,
    }
}

fn same_origin(a: Option<&str>, b: Option<&str>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => same_name(a, b),
        _ => false,
    }
}

/// How two names for an app are compared everywhere: without the invisible marks some apps
/// carry, and without case in any alphabet, «Übersicht» being «übersicht» as much as «Slack» is
/// «slack».
#[must_use]
pub fn same_name(a: &str, b: &str) -> bool {
    visible(a).to_lowercase() == visible(b).to_lowercase()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Target {
    pub browser_id: String,
    #[serde(default)]
    pub profile_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub id: String,
    pub scope: Scope,
    #[serde(default)]
    pub source_app: Option<String>,
    pub target: Target,
    #[serde(default)]
    pub private: bool,
}

impl Rule {
    /// What `upsert` already treats as the same rule, so the id cannot name two.
    #[must_use]
    pub fn identity(&self) -> String {
        let scope = match &self.scope {
            Scope::Any => "any".to_owned(),
            Scope::Url(u) => format!("url:{u}"),
            Scope::Host(h) => format!("host:{h}"),
            Scope::Prefix(p) => format!("prefix:{p}"),
            Scope::Suffix(e) => format!("suffix:{e}"),
            Scope::Contains(c) => format!("contains:{c}"),
            Scope::Site(d) => format!("site:{d}"),
            Scope::FileType(kind) => format!("type:{kind}"),
        };
        match &self.source_app {
            Some(app) => format!("{scope}@{}", app.to_ascii_lowercase()),
            None => scope,
        }
    }

    fn specificity(&self) -> u64 {
        let origin = if self.source_app.is_some() {
            1_000_000_000
        } else {
            0
        };
        origin + self.scope.specificity()
    }

    fn applies(&self, url: &str, host: &str, origin: Option<&Origin>) -> bool {
        if !self.scope.matches(url, host) {
            return false;
        }
        match (&self.source_app, origin) {
            (None, _) => true,
            (Some(want), Some(got)) => got.answers_to(want),
            (Some(_), None) => false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RuleSet {
    pub schema_version: u32,
    pub rules: Vec<Rule>,
}

impl RuleSet {
    /// Replaces the rule covering the same scope and origin instead of appending.
    /// Without this, choosing "always here" a second time for the same site adds
    /// a rule that never wins and the app appears to ignore the request.
    pub fn upsert(&mut self, rule: Rule) {
        self.upsert_from(rule, None);
    }

    /// The same, knowing the app the link came from: a rule saved for it by name is that app
    /// too, and would otherwise keep winning over the one saved now by key. Every such rule
    /// gives way to the new one, which takes the first one's place.
    pub fn upsert_from(&mut self, mut rule: Rule, origin: Option<&Origin>) {
        rule.id = rule.identity();
        let same: Vec<usize> = self
            .rules
            .iter()
            .enumerate()
            .filter(|(_, r)| replaces(r, &rule, origin))
            .map(|(at, _)| at)
            .collect();
        let Some((&first, rest)) = same.split_first() else {
            self.rules.push(rule);
            return;
        };
        self.rules[first] = rule;
        for &at in rest.iter().rev() {
            self.rules.remove(at);
        }
    }

    /// The rule `upsert` would replace, if there is one: a form that adds a rule wants to say
    /// so rather than quietly overwrite what the person wrote before.
    #[must_use]
    pub fn standing_in_for(&self, rule: &Rule) -> Option<&Rule> {
        self.rules.iter().find(|r| {
            r.scope == rule.scope
                && same_origin(r.source_app.as_deref(), rule.source_app.as_deref())
        })
    }

    /// Points an existing rule at another browser without touching its reach or
    /// its place in the order: the user is correcting where it opens, not
    /// rewriting what it covers.
    pub fn retarget(&mut self, id: &str, target: Target) -> bool {
        let Some(rule) = self.rules.iter_mut().find(|r| r.id == id) else {
            return false;
        };
        rule.target = target;
        true
    }

    /// In place: remaking the rule would send it to the end of the order.
    pub fn replace(&mut self, id: &str, mut rule: Rule) -> Replaced {
        rule.id = rule.identity();
        let Some(at) = self.rules.iter().position(|r| r.id == id) else {
            return Replaced::Gone;
        };
        let taken = self.rules.iter().enumerate().any(|(i, r)| {
            i != at
                && r.scope == rule.scope
                && same_origin(r.source_app.as_deref(), rule.source_app.as_deref())
        });
        if taken {
            return Replaced::Taken;
        }
        self.rules[at] = rule;
        Replaced::Done
    }

    pub fn remove(&mut self, id: &str) -> bool {
        self.take(id).is_some()
    }

    /// Removes a rule and says where it stood, for `put_back`.
    pub fn take(&mut self, id: &str) -> Option<(usize, Rule)> {
        let at = self.rules.iter().position(|r| r.id == id)?;
        Some((at, self.rules.remove(at)))
    }

    /// Undoes `take`. Refused when saved again meanwhile, which gives one from 1.x its id of today.
    pub fn put_back(&mut self, at: usize, rule: Rule) -> bool {
        let today = rule.identity();
        let free = !self.rules.iter().any(|r| r.id == rule.id || r.id == today);
        if free {
            self.rules.insert(at.min(self.rules.len()), rule);
        }
        free
    }

    #[cfg(test)]
    pub fn resolve(&self, url: &str, host: &str, source_app: Option<&str>) -> Option<&Rule> {
        self.resolve_from(url, host, source_app.map(Origin::named).as_ref())
    }

    #[must_use]
    pub fn resolve_from(&self, url: &str, host: &str, origin: Option<&Origin>) -> Option<&Rule> {
        self.ranked()
            .into_iter()
            .find(|r| r.applies(url, host, origin))
    }

    /// Every rule, the one that would win first. The sort is stable, so of equally specific rules
    /// the one saved earlier comes first.
    #[must_use]
    pub fn ranked(&self) -> Vec<&Rule> {
        let mut all: Vec<&Rule> = self.rules.iter().collect();
        all.sort_by_key(|r| Reverse(r.specificity()));
        all
    }

    #[must_use]
    pub fn matching_from(&self, url: &str, host: &str, origin: Option<&Origin>) -> Vec<&Rule> {
        let mut found = self.ranked();
        found.retain(|r| r.applies(url, host, origin));
        found
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Replaced {
    Done,
    Gone,
    /// Another rule already covers the same thing from the same origin.
    Taken,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Why {
    Alone,
    Origin,
    /// Of a narrower kind, or as narrow a kind over more of the address.
    Narrower,
    Earlier,
}

#[must_use]
pub fn why_first(winner: &Rule, next: Option<&Rule>) -> Why {
    let Some(next) = next else {
        return Why::Alone;
    };
    if winner.source_app.is_some() && next.source_app.is_none() {
        Why::Origin
    } else if winner.specificity() != next.specificity() {
        Why::Narrower
    } else {
        Why::Earlier
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_app_name_is_the_same_name_in_any_case_and_any_alphabet() {
        assert!(super::same_name("Übersicht", "übersicht"));
        assert!(super::same_name("Почта", "почта"));
        assert!(super::same_name("\u{200E}WhatsApp", "whatsapp"));
        assert!(!super::same_name("slack", "teams"));
    }

    #[test]
    fn an_app_whose_name_carries_an_invisible_mark_answers_to_its_plain_name() {
        let whatsapp = super::Origin {
            key: "net.whatsapp.WhatsApp".to_owned(),
            label: "\u{200E}whatsapp".to_owned(),
        };
        assert!(whatsapp.answers_to("whatsapp"));
        assert!(whatsapp.answers_to("WhatsApp"));
        assert_eq!(super::visible("\u{200E}WhatsApp\u{FEFF}"), "WhatsApp");
        assert_eq!(super::visible("café ñandú"), "café ñandú");
    }

    /// A Mac rule saved by name and one saved by bundle id are the same app: choosing again has
    /// to replace it, not sit behind it unheard.
    #[test]
    fn choosing_again_for_an_app_replaces_its_rule_however_it_was_saved() {
        let slack = super::Origin {
            key: "com.tinyspeck.slackmacgap".to_owned(),
            label: "slack".to_owned(),
        };
        let mut set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule("by-name", Scope::Any, Some("slack"), "chrome"),
                rule("site", Scope::Site("github.com".to_owned()), None, "safari"),
                rule(
                    "by-id",
                    Scope::Any,
                    Some("com.tinyspeck.slackmacgap"),
                    "edge",
                ),
            ],
        };

        set.upsert_from(
            rule("", Scope::Any, Some("com.tinyspeck.slackmacgap"), "firefox"),
            Some(&slack),
        );

        let browsers: Vec<&str> = set
            .rules
            .iter()
            .map(|r| r.target.browser_id.as_str())
            .collect();
        assert_eq!(
            browsers,
            ["firefox", "safari"],
            "one rule for the app, in the first one's place"
        );
        let fired = set
            .resolve_from("https://a.test/", "a.test", Some(&slack))
            .expect("a rule");
        assert_eq!(fired.target.browser_id, "firefox");
    }

    #[test]
    fn a_rule_for_every_app_is_never_taken_for_one_app() {
        let slack = super::Origin::named("slack");
        let mut set = RuleSet {
            schema_version: 2,
            rules: vec![rule(
                "app",
                Scope::Site("github.com".to_owned()),
                Some("slack"),
                "chrome",
            )],
        };
        set.upsert_from(
            rule("", Scope::Site("github.com".to_owned()), None, "firefox"),
            Some(&slack),
        );
        assert_eq!(set.rules.len(), 2);
    }

    #[test]
    fn an_ending_many_sites_share_is_told_apart_from_a_site() {
        for suffix in ["co.uk", "github.io", "com", "CO.UK"] {
            assert!(super::is_public_suffix(suffix), "{suffix}");
        }
        for site in [
            "bbc.co.uk",
            "me.github.io",
            "intranet",
            "192.168.1.5",
            "[::1]",
        ] {
            assert!(!super::is_public_suffix(site), "{site}");
        }
    }

    /// A Mac origin can be saved as a bundle id or by the name the app shows, which changes with
    /// the system language. Either one has to keep finding the app.
    #[test]
    fn an_app_rule_holds_whether_it_was_saved_by_bundle_id_or_by_name() {
        let slack = super::Origin {
            key: "com.tinyspeck.slackmacgap".to_owned(),
            label: "slack".to_owned(),
        };
        for saved in ["com.tinyspeck.slackmacgap", "Slack"] {
            let set = RuleSet {
                schema_version: 2,
                rules: vec![rule("r", Scope::Any, Some(saved), "brave")],
            };
            assert!(
                set.resolve_from("https://a.test/", "a.test", Some(&slack))
                    .is_some(),
                "{saved}"
            );
            assert!(
                set.resolve_from("https://a.test/", "a.test", None)
                    .is_none()
            );
        }
    }

    #[test]
    fn a_host_written_with_its_closing_dot_is_held_to_the_same_rules() {
        let host = crate::host_of("https://gist.github.com./x").expect("a host");
        assert!(Scope::Site("github.com".into()).matches("https://gist.github.com./x", &host));
        assert!(Scope::Host("gist.github.com".into()).matches("https://gist.github.com./x", &host));
        assert!(
            Scope::Host("gist.github.com.".into()).matches("https://gist.github.com/x", &host),
            "a rule saved with the dot still holds"
        );
    }

    /// Which rule answers is this arithmetic and nothing else, and the bands have to stay apart:
    /// any URL beats any subdomain, any subdomain beats any site, and a longer match inside a
    /// band beats a shorter one. Tested as an order rather than as numbers, because the numbers
    /// are an implementation detail and the order is the promise.
    #[test]
    fn precision_is_ordered_band_by_band_and_length_inside_each() {
        let ranked = [
            Scope::Any,
            Scope::Site("a.test".to_owned()),
            Scope::Site("longer.example.test".to_owned()),
            Scope::Host("a.test".to_owned()),
            Scope::Host("longer.example.test".to_owned()),
            Scope::Url("https://a.test".to_owned()),
            Scope::Url("https://a.test/a/longer/path".to_owned()),
        ];

        for pair in ranked.windows(2) {
            assert!(
                pair[0].specificity() < pair[1].specificity(),
                "{:?} should be less precise than {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    /// Length breaks the tie inside a band one character at a time. Were it to scale the band
    /// instead, a long enough match would climb into the next one and answer links it was never
    /// written for.
    #[test]
    fn one_more_character_is_worth_exactly_one_more_point() {
        for (short, long) in [
            (Scope::Site("a".to_owned()), Scope::Site("ab".to_owned())),
            (Scope::Host("a".to_owned()), Scope::Host("ab".to_owned())),
            (Scope::Url("a".to_owned()), Scope::Url("ab".to_owned())),
        ] {
            assert_eq!(
                long.specificity() - short.specificity(),
                1,
                "{short:?} against {long:?}"
            );
        }
    }

    /// The longest site there is must still lose to the shortest subdomain, or a rule for one
    /// long site would quietly outrank every subdomain rule.
    #[test]
    fn no_length_inside_a_band_can_reach_the_next_one() {
        let longest = "a".repeat(10_000);

        assert!(
            Scope::Site(longest.clone()).specificity() < Scope::Host("a".to_owned()).specificity()
        );
        assert!(Scope::Host(longest).specificity() < Scope::Url("a".to_owned()).specificity());
    }

    /// The return value is what tells a caller whether anything happened, and the screen shows a
    /// rule as removed on the strength of it.
    #[test]
    fn removing_says_whether_it_removed_anything() {
        let mut set = RuleSet::default();
        set.rules.push(rule(
            "site:a.test",
            Scope::Site("a.test".to_owned()),
            None,
            "chrome",
        ));
        set.rules.push(rule(
            "site:b.test",
            Scope::Site("b.test".to_owned()),
            None,
            "chrome",
        ));

        assert!(set.remove("site:a.test"), "it was there");
        assert_eq!(set.rules.len(), 1);
        assert_eq!(set.rules[0].id, "site:b.test", "and the other one stayed");

        assert!(!set.remove("site:a.test"), "it is not there any more");
        assert!(!set.remove("nothing-like-it"));
        assert_eq!(set.rules.len(), 1);
    }

    use super::{Rule, RuleSet, Scope, Target, site_of};

    const URL: &str = "https://github.com/rgdevment/LinkUnbound";

    fn rule(id: &str, scope: Scope, source_app: Option<&str>, browser: &str) -> Rule {
        Rule {
            id: id.to_owned(),
            scope,
            source_app: source_app.map(str::to_owned),
            target: Target {
                browser_id: browser.to_owned(),
                profile_id: None,
            },
            private: false,
        }
    }

    #[test]
    fn a_site_covers_the_domain_and_every_subdomain() {
        let p = Scope::Site("github.com".to_owned());
        assert!(p.matches(URL, "github.com"));
        assert!(p.matches(URL, "gist.github.com"));
        assert!(!p.matches(URL, "notgithub.com"));
        assert!(!p.matches(URL, "github.com.evil.test"));
    }

    #[test]
    fn the_site_of_a_host_is_its_registrable_domain() {
        assert_eq!(site_of("docs.google.com"), "google.com");
        assert_eq!(site_of("google.com"), "google.com");
        assert_eq!(site_of("www.bbc.co.uk"), "bbc.co.uk");
        assert_eq!(site_of("bbc.co.uk"), "bbc.co.uk");
        assert_eq!(site_of("a.b.c.github.io"), "c.github.io");
    }

    #[test]
    fn an_unrecognised_host_keeps_itself_as_its_site() {
        assert_eq!(site_of("localhost"), "localhost");
        assert_eq!(site_of("box.invalid-tld-xyz"), "box.invalid-tld-xyz");
    }

    /// The form takes the address as typed and the link arrives as the browser spells it.
    #[test]
    fn an_exact_url_rule_matches_the_address_however_it_was_spelled() {
        let rule = Scope::Url("https://Docs.Google.com/x".to_owned());
        assert!(rule.matches("https://docs.google.com/x", "docs.google.com"));
        assert!(!rule.matches("https://docs.google.com/y", "docs.google.com"));
    }

    #[test]
    fn a_rule_the_form_would_overwrite_is_named_first() {
        let site = || Scope::Site("a.test".to_owned());
        let mut set = RuleSet::default();
        set.upsert(rule("", site(), None, "chrome"));
        assert!(
            set.standing_in_for(&rule("", site(), None, "firefox"))
                .is_some()
        );
        assert!(
            set.standing_in_for(&rule("", Scope::Site("b.test".to_owned()), None, "firefox"))
                .is_none()
        );
        assert!(
            set.standing_in_for(&rule("", site(), Some("slack"), "firefox"))
                .is_none(),
            "another origin is another rule"
        );
    }

    #[test]
    fn an_exact_host_beats_the_site_that_also_covers_it() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule(
                    "wide",
                    Scope::Site("github.com".to_owned()),
                    None,
                    "firefox",
                ),
                rule(
                    "narrow",
                    Scope::Host("gist.github.com".to_owned()),
                    None,
                    "chrome",
                ),
            ],
        };
        assert_eq!(
            set.resolve(URL, "gist.github.com", None).unwrap().id,
            "narrow"
        );
        assert_eq!(set.resolve(URL, "github.com", None).unwrap().id, "wide");
    }

    #[test]
    fn one_link_beats_the_host_that_also_covers_it() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule(
                    "host",
                    Scope::Host("github.com".to_owned()),
                    None,
                    "firefox",
                ),
                rule("link", Scope::Url(URL.to_owned()), None, "chrome"),
            ],
        };
        assert_eq!(set.resolve(URL, "github.com", None).unwrap().id, "link");
        assert_eq!(
            set.resolve("https://github.com/other", "github.com", None)
                .unwrap()
                .id,
            "host"
        );
    }

    #[test]
    fn a_link_rule_ignores_a_query_it_was_not_saved_with() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![rule("link", Scope::Url(URL.to_owned()), None, "chrome")],
        };
        assert!(
            set.resolve(&format!("{URL}?tab=readme"), "github.com", None)
                .is_none()
        );
    }

    #[test]
    fn naming_the_origin_outranks_any_host_precision() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule("link", Scope::Url(URL.to_owned()), None, "firefox"),
                rule("origin", Scope::Any, Some("slack"), "brave"),
            ],
        };
        assert_eq!(
            set.resolve(URL, "github.com", Some("slack")).unwrap().id,
            "origin"
        );
        assert_eq!(set.resolve(URL, "github.com", None).unwrap().id, "link");
    }

    #[test]
    fn choosing_always_here_twice_changes_the_answer_instead_of_being_ignored() {
        let mut set = RuleSet {
            schema_version: 2,
            rules: vec![rule(
                "first",
                Scope::Site("github.com".to_owned()),
                None,
                "firefox",
            )],
        };
        set.upsert(rule(
            "second",
            Scope::Site("github.com".to_owned()),
            None,
            "chrome",
        ));
        assert_eq!(set.rules.len(), 1);
        assert_eq!(
            set.resolve(URL, "github.com", None)
                .unwrap()
                .target
                .browser_id,
            "chrome"
        );
    }

    #[test]
    fn a_narrower_scope_over_the_same_host_is_a_different_rule() {
        let mut set = RuleSet {
            schema_version: 2,
            rules: vec![rule(
                "site",
                Scope::Site("github.com".to_owned()),
                None,
                "firefox",
            )],
        };
        set.upsert(rule("link", Scope::Url(URL.to_owned()), None, "chrome"));
        assert_eq!(set.rules.len(), 2);
    }

    #[test]
    fn a_rule_for_a_different_origin_is_a_different_rule() {
        let mut set = RuleSet {
            schema_version: 2,
            rules: vec![rule(
                "anywhere",
                Scope::Site("github.com".to_owned()),
                None,
                "firefox",
            )],
        };
        set.upsert(rule(
            "from-slack",
            Scope::Site("github.com".to_owned()),
            Some("slack"),
            "brave",
        ));
        assert_eq!(set.rules.len(), 2);
    }

    #[test]
    fn equally_specific_rules_are_decided_by_the_order_the_user_sees() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule(
                    "first",
                    Scope::Host("github.com".to_owned()),
                    None,
                    "firefox",
                ),
                rule(
                    "second",
                    Scope::Host("github.com".to_owned()),
                    None,
                    "chrome",
                ),
            ],
        };
        assert_eq!(set.resolve(URL, "github.com", None).unwrap().id, "first");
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

    #[test]
    fn removing_a_rule_takes_only_that_one() {
        let mut set = RuleSet::default();
        set.upsert(rule(
            "a",
            Scope::Site("github.com".to_owned()),
            None,
            "chrome",
        ));
        set.upsert(rule("b", Scope::Url(URL.to_owned()), None, "firefox"));
        assert!(set.remove("site:github.com"));
        assert!(!set.remove("site:github.com"));
        assert_eq!(set.rules.len(), 1);
    }

    #[test]
    fn a_rule_taken_out_goes_back_as_it_was_and_where_it_was() {
        let mut set = a_site_a_host_and_an_app_rule();
        let before = set.rules.clone();
        let (at, taken) = set.take("host").expect("it was there");
        assert!(set.put_back(at, taken.clone()));
        assert_eq!(set.rules, before);
        assert!(!set.put_back(at, taken), "it is there already");
        assert_eq!(set.rules, before);
    }

    #[test]
    fn a_rule_goes_back_at_the_end_of_a_list_that_got_shorter() {
        let mut set = a_site_a_host_and_an_app_rule();
        let (at, last) = set.take("other").expect("it was there");
        set.rules.truncate(1);
        assert!(set.put_back(at, last));
        assert_eq!(set.rules[1].id, "other");
    }

    #[test]
    fn the_rules_are_ranked_by_which_would_win() {
        let mut set = a_site_a_host_and_an_app_rule();
        set.rules.push(rule("any", Scope::Any, None, "edge"));
        let ids: Vec<&str> = set.ranked().iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["slack", "host", "site", "other", "any"]);
        let (url, host) = ("https://gist.github.com/a", "gist.github.com");
        let won = set.resolve_from(url, host, None).map(|r| r.id.as_str());
        let mut matching = set.ranked().into_iter();
        let first = matching.find(|r| r.applies(url, host, None));
        assert_eq!(won, first.map(|r| r.id.as_str()));
        assert_eq!(won, Some("host"));
    }

    /// The 1.x settings screen let a rule be pointed elsewhere without being
    /// deleted and made again, which would lose its place in the order.
    #[test]
    fn a_rule_can_be_pointed_at_another_browser_without_losing_its_place() {
        let mut set = RuleSet::default();
        set.upsert(Rule {
            id: String::new(),
            scope: Scope::Site("github.com".to_owned()),
            source_app: None,
            target: Target {
                browser_id: "firefox".to_owned(),
                profile_id: None,
            },
            private: true,
        });
        set.upsert(Rule {
            id: String::new(),
            scope: Scope::Site("gitlab.com".to_owned()),
            source_app: None,
            target: Target {
                browser_id: "firefox".to_owned(),
                profile_id: None,
            },
            private: false,
        });
        let first = set.rules[0].id.clone();

        assert!(set.retarget(
            &first,
            Target {
                browser_id: "chrome".to_owned(),
                profile_id: Some("Work".to_owned()),
            }
        ));

        assert_eq!(set.rules[0].id, first, "it stays where it was");
        assert_eq!(set.rules[0].target.browser_id, "chrome");
        assert_eq!(set.rules[0].target.profile_id.as_deref(), Some("Work"));
        assert_eq!(
            set.rules[0].scope,
            Scope::Site("github.com".to_owned()),
            "the reach is untouched"
        );
        assert!(set.rules[0].private, "and so is the private flag");
        assert_eq!(set.rules[1].target.browser_id, "firefox");
    }

    #[test]
    fn retargeting_a_rule_that_is_not_there_says_so() {
        let mut set = RuleSet::default();
        assert!(!set.retarget(
            "nope",
            Target {
                browser_id: "chrome".to_owned(),
                profile_id: None,
            }
        ));
    }

    #[test]
    fn a_rule_bound_to_an_origin_never_fires_without_one() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![rule("origin", Scope::Any, Some("slack"), "brave")],
        };
        assert!(set.resolve(URL, "github.com", None).is_none());
        assert!(set.resolve(URL, "github.com", Some("SLACK")).is_some());
    }

    #[test]
    fn an_ip_v4_literal_keeps_itself_as_its_site() {
        assert_eq!(site_of("192.168.1.50"), "192.168.1.50");
        assert_eq!(site_of("10.0.1.50"), "10.0.1.50");
        assert_eq!(site_of("127.0.0.1"), "127.0.0.1");
        assert_eq!(site_of("8.8.8.8"), "8.8.8.8");
    }

    #[test]
    fn an_ipv6_literal_keeps_itself_as_its_site() {
        assert_eq!(site_of("[::1]"), "[::1]");
    }

    #[test]
    fn a_host_carrying_a_port_is_not_split_by_it() {
        assert_eq!(site_of("example.com:8443"), "example.com:8443");
    }

    #[test]
    fn a_site_rule_built_from_one_machines_ip_never_matches_a_different_machine() {
        let scope = Scope::Site(site_of("192.168.1.50"));
        assert!(scope.matches("https://192.168.1.50/admin", "192.168.1.50"));
        assert!(!scope.matches("https://10.0.1.50/admin", "10.0.1.50"));
    }

    #[test]
    fn upserting_a_rule_replaces_one_saved_for_the_same_origin_in_a_different_case() {
        let mut set = RuleSet {
            schema_version: 2,
            rules: vec![rule(
                "legacy",
                Scope::Site("github.com".to_owned()),
                Some("Slack"),
                "firefox",
            )],
        };
        set.upsert(rule(
            "updated",
            Scope::Site("github.com".to_owned()),
            Some("slack"),
            "chrome",
        ));
        assert_eq!(set.rules.len(), 1);
        assert_eq!(
            set.resolve(URL, "github.com", Some("slack"))
                .unwrap()
                .target
                .browser_id,
            "chrome"
        );
    }

    fn a_site_a_host_and_an_app_rule() -> RuleSet {
        RuleSet {
            schema_version: 2,
            rules: vec![
                rule("site", Scope::Site("github.com".to_owned()), None, "chrome"),
                rule(
                    "host",
                    Scope::Host("gist.github.com".to_owned()),
                    None,
                    "edge",
                ),
                rule("slack", Scope::Any, Some("slack"), "firefox"),
                rule("other", Scope::Site("gitlab.com".to_owned()), None, "brave"),
            ],
        }
    }

    #[test]
    fn matching_lists_every_rule_that_applies_best_first() {
        let set = a_site_a_host_and_an_app_rule();
        let slack = super::Origin::named("slack");

        let ids = |origin: Option<&super::Origin>| -> Vec<String> {
            set.matching_from("https://gist.github.com/a", "gist.github.com", origin)
                .iter()
                .map(|r| r.id.clone())
                .collect()
        };
        assert_eq!(ids(None), ["host", "site"]);
        assert_eq!(
            ids(Some(&slack)),
            ["slack", "host", "site"],
            "an origin that is named outranks any host"
        );
    }

    #[test]
    fn the_first_match_is_the_rule_resolving_picks() {
        let set = a_site_a_host_and_an_app_rule();
        let slack = super::Origin::named("slack");
        for (url, host, origin) in [
            ("https://gist.github.com/a", "gist.github.com", None),
            ("https://gist.github.com/a", "gist.github.com", Some(&slack)),
            ("https://github.com/a", "github.com", None),
            ("https://gitlab.com/", "gitlab.com", None),
            ("https://nowhere.test/", "nowhere.test", None),
        ] {
            let first = set.matching_from(url, host, origin).first().copied();
            assert_eq!(
                first.map(|r| &r.id),
                set.resolve_from(url, host, origin).map(|r| &r.id),
                "{url}"
            );
        }
    }

    #[test]
    fn matching_keeps_the_order_the_user_sees_among_equals() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule(
                    "a",
                    Scope::Site("github.com".to_owned()),
                    Some("slack"),
                    "x",
                ),
                rule(
                    "b",
                    Scope::Site("github.com".to_owned()),
                    Some("teams"),
                    "y",
                ),
                rule("c", Scope::Site("github.com".to_owned()), None, "z"),
            ],
        };
        let teams = super::Origin::named("teams");
        let found: Vec<&str> = set
            .matching_from("https://github.com/", "github.com", Some(&teams))
            .iter()
            .map(|r| r.id.as_str())
            .collect();
        assert_eq!(found, ["b", "c"], "a rule for another app is left out");

        let twins = RuleSet {
            schema_version: 2,
            rules: vec![
                rule("first", Scope::Host("a.test".to_owned()), None, "x"),
                rule("second", Scope::Host("a.test".to_owned()), None, "y"),
            ],
        };
        let found: Vec<&str> = twins
            .matching_from("https://a.test/", "a.test", None)
            .iter()
            .map(|r| r.id.as_str())
            .collect();
        assert_eq!(found, ["first", "second"]);
        assert!(
            twins
                .matching_from("https://b.test/", "b.test", None)
                .is_empty()
        );
    }

    #[test]
    fn replacing_a_rule_rewrites_it_in_its_place_under_its_new_id() {
        let mut set = a_site_a_host_and_an_app_rule();
        let edited = rule(
            "",
            Scope::Host("www.github.com".to_owned()),
            None,
            "firefox",
        );

        assert_eq!(set.replace("host", edited), super::Replaced::Done);

        let ids: Vec<&str> = set.rules.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, ["site", "host:www.github.com", "slack", "other"]);
        assert_eq!(set.rules[1].target.browser_id, "firefox");
    }

    #[test]
    fn replacing_a_rule_with_itself_changed_only_in_where_it_opens_is_not_a_clash() {
        let mut set = a_site_a_host_and_an_app_rule();
        let same_scope = rule("", Scope::Site("github.com".to_owned()), None, "safari");
        assert_eq!(set.replace("site", same_scope), super::Replaced::Done);
        assert_eq!(set.rules[0].id, "site:github.com");
        assert_eq!(set.rules[0].target.browser_id, "safari");
        assert_eq!(set.rules.len(), 4);
    }

    #[test]
    fn replacing_a_rule_that_is_not_there_says_it_is_gone() {
        let mut set = a_site_a_host_and_an_app_rule();
        let before = set.rules.len();
        let edited = rule("", Scope::Site("x.test".to_owned()), None, "chrome");
        assert_eq!(set.replace("nothing", edited), super::Replaced::Gone);
        assert_eq!(set.rules.len(), before);
    }

    #[test]
    fn replacing_a_rule_with_what_another_already_covers_is_refused_and_changes_nothing() {
        let mut set = a_site_a_host_and_an_app_rule();
        let onto_the_site = rule("", Scope::Site("github.com".to_owned()), None, "firefox");

        assert_eq!(set.replace("host", onto_the_site), super::Replaced::Taken);

        assert_eq!(set.rules[1].id, "host");
        assert_eq!(set.rules[1].target.browser_id, "edge");
        assert_eq!(set.rules[0].target.browser_id, "chrome");
    }

    #[test]
    fn the_same_scope_for_another_origin_is_not_taken() {
        let mut set = a_site_a_host_and_an_app_rule();
        let for_an_app = rule(
            "",
            Scope::Site("github.com".to_owned()),
            Some("teams"),
            "firefox",
        );
        assert_eq!(set.replace("host", for_an_app), super::Replaced::Done);
        assert_eq!(set.rules[1].id, "site:github.com@teams");
    }

    const REPORT: &str = "file:///C:/Users/ana/Downloads/Report.PDF";

    #[test]
    fn a_file_type_is_kept_the_one_way_however_it_was_written() {
        use super::file_type_named;
        for said in ["pdf", "PDF", ".pdf", "*.pdf", "  .Pdf "] {
            assert_eq!(file_type_named(said).as_deref(), Some("pdf"), "{said}");
        }
        for said in [
            "",
            ".",
            "*.",
            "pdf/x",
            "p df",
            "../pdf",
            "ñ",
            "abcdefghijklmnopq",
        ] {
            assert!(file_type_named(said).is_none(), "{said}");
        }
    }

    #[test]
    fn a_file_type_answers_for_every_document_of_that_type_and_nothing_else() {
        let pdf = Scope::FileType("pdf".to_owned());
        assert!(pdf.matches(REPORT, ""));
        assert!(pdf.matches("file:///Users/ana/a.pdf", ""));
        assert!(!pdf.matches("file:///Users/ana/a.html", ""));
        assert!(
            !pdf.matches("https://a.test/report.pdf", "a.test"),
            "a link is not a document on this machine"
        );
        assert!(Scope::FileType(".PDF".to_owned()).matches(REPORT, ""));
    }

    /// A document has no host to offer, and a site or host saved empty would claim every one.
    #[test]
    fn no_host_or_site_answers_for_a_document() {
        for scope in [
            Scope::Site(String::new()),
            Scope::Host(String::new()),
            Scope::Site("github.com".to_owned()),
        ] {
            assert!(!scope.matches(REPORT, ""), "{scope:?}");
        }
    }

    /// A type for every app, the app the document came from for that app: the same order a site
    /// and an app rule keep, and an exact file above both.
    #[test]
    fn a_document_is_answered_by_its_file_its_app_and_its_type_in_that_order() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule("type", Scope::FileType("pdf".to_owned()), None, "firefox"),
                rule("app", Scope::Any, Some("explorer"), "edge"),
                rule("file", Scope::Url(REPORT.to_owned()), None, "chrome"),
                rule("site", Scope::Site("github.com".to_owned()), None, "safari"),
            ],
        };
        let winner =
            |url: &str, from: Option<&str>| set.resolve(url, "", from).map(|r| r.id.as_str());
        assert_eq!(winner("file:///C:/x/other.pdf", None), Some("type"));
        assert_eq!(
            winner("file:///C:/x/other.pdf", Some("explorer")),
            Some("app")
        );
        assert_eq!(winner(REPORT, None), Some("file"));
        assert_eq!(winner("file:///C:/x/page.html", None), None);
        let saved = rule("", Scope::FileType("pdf".to_owned()), None, "x");
        assert_eq!(saved.identity(), "type:pdf");
    }

    #[test]
    fn the_reason_a_rule_answers_is_told_for_each_way_it_can_win() {
        use super::{Why, why_first};
        let site = rule("a", Scope::Site("github.com".to_owned()), None, "x");
        let longer_site = rule("b", Scope::Site("gist.github.com".to_owned()), None, "x");
        let host = rule("c", Scope::Host("github.com".to_owned()), None, "x");
        let host_twin = rule("d", Scope::Host("github.com".to_owned()), None, "x");
        let from_app = rule(
            "e",
            Scope::Site("github.com".to_owned()),
            Some("slack"),
            "x",
        );

        assert_eq!(why_first(&site, None), Why::Alone);
        assert_eq!(why_first(&from_app, Some(&site)), Why::Origin);
        assert_eq!(why_first(&host, Some(&site)), Why::Narrower);
        assert_eq!(
            why_first(&longer_site, Some(&site)),
            Why::Narrower,
            "as narrow a kind over more of the address"
        );
        assert_eq!(why_first(&host, Some(&host_twin)), Why::Earlier);
    }

    #[test]
    fn a_prefix_answers_its_folder_and_never_a_sibling_or_a_document() {
        let scope = Scope::Prefix("https://github.com/enterprise1".to_owned());
        assert!(scope.matches("https://github.com/enterprise1/repo", "github.com"));
        assert!(!scope.matches("https://github.com/enterprise10", "github.com"));
        assert!(!scope.matches("https://github.com/Enterprise1", "github.com"));
        assert!(!scope.matches("https://gist.github.com/enterprise1/x", "gist.github.com"));
        for empty in [
            Scope::Prefix(String::new()),
            Scope::Prefix("file:///C:/x".to_owned()),
        ] {
            assert!(!empty.matches(REPORT, ""), "{empty:?}");
            assert!(!empty.matches(URL, "github.com"), "{empty:?}");
        }
        assert!(!scope.matches(REPORT, ""));
    }

    #[test]
    fn a_prefix_sits_between_a_host_and_an_exact_url() {
        let ranked = [
            Scope::Site("longer.example.test".to_owned()),
            Scope::Host("longer.example.test".to_owned()),
            Scope::Prefix("https://a.test/".to_owned()),
            Scope::Prefix("https://a.test/a/longer/path".to_owned()),
            Scope::Url("https://a.test".to_owned()),
        ];
        for pair in ranked.windows(2) {
            assert!(
                pair[0].specificity() < pair[1].specificity(),
                "{:?} should be less precise than {:?}",
                pair[0],
                pair[1]
            );
        }
    }

    #[test]
    fn no_prefix_length_reaches_a_url_and_no_host_length_reaches_a_prefix() {
        let longest = "a".repeat(10_000);
        assert!(
            Scope::Host(longest.clone()).specificity()
                < Scope::Prefix("a".to_owned()).specificity()
        );
        assert!(Scope::Prefix(longest).specificity() < Scope::Url("a".to_owned()).specificity());
    }

    #[test]
    fn a_longer_prefix_is_more_precise_than_a_shorter_one() {
        assert!(
            Scope::Prefix("https://a.test/ab".to_owned()).specificity()
                > Scope::Prefix("https://a.test/a".to_owned()).specificity()
        );
    }

    #[test]
    fn a_prefix_rule_sends_its_folder_elsewhere_than_the_site_rule() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule(
                    "site",
                    Scope::Site("github.com".to_owned()),
                    None,
                    "firefox",
                ),
                rule(
                    "prefix",
                    Scope::Prefix("https://github.com/enterprise1".to_owned()),
                    None,
                    "chrome",
                ),
            ],
        };
        let winner = |url: &str| {
            let host = crate::url::host_of(url).unwrap_or_default();
            set.resolve(url, &host, None).map(|r| r.id.clone())
        };
        assert_eq!(
            winner("https://github.com/enterprise1/repo").as_deref(),
            Some("prefix")
        );
        assert_eq!(
            winner("https://github.com/enterprise1").as_deref(),
            Some("prefix")
        );
        assert_eq!(
            winner("https://github.com/companyx/repo").as_deref(),
            Some("site")
        );
        assert_eq!(
            winner("https://github.com/enterprise10").as_deref(),
            Some("site")
        );
    }

    #[test]
    fn an_exact_url_beats_a_prefix_and_a_prefix_beats_a_host() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule("host", Scope::Host("github.com".to_owned()), None, "safari"),
                rule(
                    "prefix",
                    Scope::Prefix("https://github.com/enterprise1".to_owned()),
                    None,
                    "chrome",
                ),
                rule(
                    "url",
                    Scope::Url("https://github.com/enterprise1/repo".to_owned()),
                    None,
                    "edge",
                ),
            ],
        };
        let winner = |url: &str| set.resolve(url, "github.com", None).map(|r| r.id.clone());
        assert_eq!(
            winner("https://github.com/enterprise1/repo").as_deref(),
            Some("url")
        );
        assert_eq!(
            winner("https://github.com/enterprise1/other").as_deref(),
            Some("prefix")
        );
        assert_eq!(
            winner("https://github.com/elsewhere").as_deref(),
            Some("host")
        );
    }

    #[test]
    fn the_longer_of_two_prefixes_wins_whatever_the_order() {
        for order in [[0, 1], [1, 0]] {
            let both = [
                rule(
                    "short",
                    Scope::Prefix("https://github.com/a".to_owned()),
                    None,
                    "chrome",
                ),
                rule(
                    "long",
                    Scope::Prefix("https://github.com/a/b".to_owned()),
                    None,
                    "edge",
                ),
            ];
            let set = RuleSet {
                schema_version: 2,
                rules: order.iter().map(|&at| both[at].clone()).collect(),
            };
            let winner = |url: &str| set.resolve(url, "github.com", None).map(|r| r.id.clone());
            assert_eq!(winner("https://github.com/a/b/c").as_deref(), Some("long"));
            assert_eq!(winner("https://github.com/a/x").as_deref(), Some("short"));
        }
    }

    #[test]
    fn a_prefix_and_a_url_with_the_same_text_are_different_rules() {
        let text = "https://github.com/enterprise1";
        assert_eq!(
            rule("", Scope::Prefix(text.to_owned()), None, "chrome").identity(),
            format!("prefix:{text}")
        );
        let mut set = RuleSet::default();
        set.upsert(rule("", Scope::Prefix(text.to_owned()), None, "chrome"));
        set.upsert(rule("", Scope::Url(text.to_owned()), None, "firefox"));
        assert_eq!(set.rules.len(), 2);
        assert_ne!(set.rules[0].id, set.rules[1].id);
    }

    #[test]
    fn choosing_a_prefix_again_replaces_it() {
        let text = "https://github.com/enterprise1";
        let mut set = RuleSet::default();
        set.upsert(rule("", Scope::Prefix(text.to_owned()), None, "chrome"));
        set.upsert(rule("", Scope::Prefix(text.to_owned()), None, "firefox"));
        assert_eq!(set.rules.len(), 1);
        assert_eq!(set.rules[0].target.browser_id, "firefox");
        assert_eq!(set.rules[0].id, format!("prefix:{text}"));
    }

    #[test]
    fn a_prefix_rule_survives_the_file_and_an_older_file_still_loads() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![rule(
                "prefix:https://github.com/a",
                Scope::Prefix("https://github.com/a".to_owned()),
                None,
                "chrome",
            )],
        };
        let json = serde_json::to_string(&set).expect("serialises");
        assert!(
            json.contains(r#""kind":"prefix","value":"https://github.com/a""#),
            "{json}"
        );
        let back: RuleSet = serde_json::from_str(&json).expect("loads");
        assert_eq!(back.rules[0].scope, set.rules[0].scope);

        let older = r#"{"schema_version":2,"rules":[{"id":"site:a.test","scope":{"kind":"site","value":"a.test"},"target":{"browser_id":"chrome"}}]}"#;
        let loaded: RuleSet = serde_json::from_str(older).expect("an old file loads");
        assert_eq!(loaded.rules[0].scope, Scope::Site("a.test".to_owned()));
    }

    #[test]
    fn a_suffix_and_a_contains_match_by_their_text_and_never_a_document() {
        let ends = Scope::Suffix(".pdf".to_owned());
        assert!(ends.matches("https://a.test/Report.PDF?dl=1", "a.test"));
        assert!(!ends.matches("https://a.test/report.html", "a.test"));
        assert!(!ends.matches("file:///C:/Users/ana/Report.pdf", ""));
        let has = Scope::Contains("enterprise1".to_owned());
        assert!(has.matches("https://github.com/Enterprise1/x", "github.com"));
        assert!(!has.matches("https://github.com/other", "github.com"));
        assert!(!has.matches("file:///C:/enterprise1/a.pdf", ""));
        for empty in [
            Scope::Suffix(String::new()),
            Scope::Contains("/".to_owned()),
        ] {
            assert!(!empty.matches(URL, "github.com"), "{empty:?}");
        }
    }

    #[test]
    fn the_three_text_kinds_sit_between_a_host_and_an_exact_url() {
        let longest = "a".repeat(10_000);
        let kinds: [fn(String) -> Scope; 3] = [Scope::Prefix, Scope::Suffix, Scope::Contains];
        for kind in kinds {
            assert!(
                Scope::Host(longest.clone()).specificity() < kind("a".to_owned()).specificity()
            );
            assert!(kind(longest.clone()).specificity() < Scope::Url("a".to_owned()).specificity());
        }
    }

    #[test]
    fn in_the_text_band_a_longer_piece_wins_whatever_its_kind() {
        let kinds: [fn(String) -> Scope; 3] = [Scope::Prefix, Scope::Suffix, Scope::Contains];
        for short in kinds {
            for long in kinds {
                assert!(
                    short("ab".to_owned()).specificity() < long("abc".to_owned()).specificity()
                );
            }
        }
    }

    #[test]
    fn on_equal_length_starts_with_beats_ends_with_beats_contains() {
        let prefix = Scope::Prefix("abc".to_owned()).specificity();
        let suffix = Scope::Suffix("abc".to_owned()).specificity();
        let contains = Scope::Contains("abc".to_owned()).specificity();
        assert!(prefix > suffix && suffix > contains);
    }

    #[test]
    fn suffix_and_contains_have_their_own_identity_and_kind_in_the_file() {
        let ending = rule("", Scope::Suffix(".pdf".to_owned()), None, "chrome");
        let piece = rule("", Scope::Contains("utm_source".to_owned()), None, "chrome");
        assert_eq!(ending.identity(), "suffix:.pdf");
        assert_eq!(piece.identity(), "contains:utm_source");
        let json = serde_json::to_string(&[ending.scope.clone(), piece.scope.clone()])
            .expect("serialises");
        assert!(json.contains(r#""kind":"suffix","value":".pdf""#), "{json}");
        assert!(
            json.contains(r#""kind":"contains","value":"utm_source""#),
            "{json}"
        );
        let back: Vec<Scope> = serde_json::from_str(&json).expect("loads");
        assert_eq!(back, [ending.scope, piece.scope]);
    }

    #[test]
    fn a_pdf_ending_rule_beats_a_site_and_loses_to_a_longer_prefix() {
        let set = RuleSet {
            schema_version: 2,
            rules: vec![
                rule("site", Scope::Site("a.test".to_owned()), None, "firefox"),
                rule("pdf", Scope::Suffix(".pdf".to_owned()), None, "chrome"),
                rule(
                    "folder",
                    Scope::Prefix("https://a.test/private".to_owned()),
                    None,
                    "edge",
                ),
            ],
        };
        let winner = |url: &str| set.resolve(url, "a.test", None).map(|r| r.id.clone());
        assert_eq!(winner("https://a.test/x/y.pdf").as_deref(), Some("pdf"));
        assert_eq!(
            winner("https://a.test/private/y.pdf").as_deref(),
            Some("folder")
        );
        assert_eq!(winner("https://a.test/x/y.html").as_deref(), Some("site"));
    }
}
