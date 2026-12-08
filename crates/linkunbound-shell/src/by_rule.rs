use linkunbound_core::{Origin, host_for_rules};
use linkunbound_shell::opener;
use linkunbound_shell::platform::{Current, Focus};

use crate::{catalogue, notice, store};

pub struct Fired {
    pub rule_id: String,
    pub browser: String,
    pub host: String,
}

/// What a rule answered a link with, before the browser it names is started.
pub struct ByRule {
    pub fired: Fired,
    browsers: Vec<linkunbound_core::Browser>,
    browser_id: String,
    profile_id: Option<String>,
    private: bool,
    pub url: String,
    pub source: Option<Origin>,
}

pub fn answered_by_rule(url: &str, source: Option<&Origin>) -> Option<ByRule> {
    let rules = store()
        .rules()
        .map_err(|why| {
            notice::troubled("rules", &why.to_string(), |words| {
                (
                    words.notice_rules_unreadable.into(),
                    words.notice_pick_instead.into(),
                )
            });
        })
        .ok()?;
    let host = host_for_rules(url)?;
    let rule = rules.resolve_from(url, &host, source)?;
    let browsers = catalogue();
    let browser = opener::called(&browsers, &rule.target.browser_id, url);
    Some(ByRule {
        fired: Fired {
            rule_id: rule.id.clone(),
            browser,
            host: linkunbound_core::local_file_parts(url).map_or(host, |(name, _)| name),
        },
        browsers,
        browser_id: rule.target.browser_id.clone(),
        profile_id: rule.target.profile_id.clone(),
        private: rule.private,
        url: url.to_owned(),
        source: source.cloned(),
    })
}

/// A rule that cannot be honoured falls through to the picker, never elsewhere.
pub fn fire(by_rule: &ByRule) -> bool {
    Current.let_whoever_opens_next_come_forward();
    let launched = opener::launch(
        &by_rule.browsers,
        &by_rule.browser_id,
        by_rule.profile_id.as_deref(),
        by_rule.private,
        &by_rule.url,
    )
    .map_err(|why| {
        let browser = &by_rule.fired.browser;
        notice::troubled("launch", &format!("{browser}: {why}"), |words| {
            (words.notice_rule_failed(browser), words.on_failure(&why))
        });
    });
    if launched.is_ok() {
        store().note_picked();
    }
    launched.is_ok()
}
