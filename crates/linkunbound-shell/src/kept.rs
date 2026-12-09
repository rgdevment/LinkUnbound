use linkunbound_core::{Origin, Rule, Scope, Target, host_for_rules, local_file_type};
use linkunbound_shell::opener::is_app;
use linkunbound_shell::{Listed, Reaches};

use crate::{notice, store};

pub fn forget(rule_id: &str) {
    if let Err(why) = store().edit_rules(|rules| rules.remove(rule_id)) {
        notice::noted("rules", &why.to_string());
    }
}

/// Reports rather than swallows: the window says the choice was remembered, and
/// a failed write would leave that claim false with nothing on screen to correct
/// it.
pub fn remember(
    url: &str,
    chosen: &Listed,
    private: bool,
    reach: Reaches,
    source: Option<Origin>,
) -> bool {
    let key = source.as_ref().map(|origin| origin.key.clone());
    let Some(rule) = rule_for(url, chosen, private, reach, key) else {
        return true;
    };
    store()
        .edit_rules(|rules| {
            rules.upsert_from(rule.clone(), source.as_ref());
            true
        })
        .map_err(|why| notice::noted("rules", &why.to_string()))
        .is_ok()
}

/// `None` when there is nothing to remember. Only the origin reach carries the
/// app: the others answer the same link whichever one produced it, and without
/// a known origin that reach has nothing to bind to.
pub fn rule_for(
    url: &str,
    chosen: &Listed,
    private: bool,
    reach: Reaches,
    source_app: Option<String>,
) -> Option<Rule> {
    let host = host_for_rules(url)?;
    let scope = reach.scope(url, &host)?;
    if reach.binds_to_the_source() && source_app.is_none() {
        return None;
    }
    let to_an_app = is_app(&chosen.browser_id);
    let scope = if to_an_app {
        Scope::FileType(local_file_type(url)?)
    } else {
        scope
    };
    Some(Rule {
        id: String::new(),
        scope,
        source_app: reach.binds_to_the_source().then_some(source_app).flatten(),
        target: Target {
            browser_id: chosen.browser_id.clone(),
            profile_id: chosen.profile_id.clone(),
        },
        private: private && !to_an_app,
    })
}

#[cfg(test)]
mod tests {
    use super::rule_for;
    use linkunbound_core::Scope;
    use linkunbound_shell::{Listed, Reaches};

    fn chosen() -> Listed {
        Listed {
            browser_id: "chrome".to_owned(),
            profile_id: Some("Default".to_owned()),
            name: "Google Chrome".to_owned(),
            profile: "Personal".to_owned(),
            icon: None,
            can_private: true,
            key: None,
            ..Default::default()
        }
    }

    fn app_row() -> Listed {
        Listed {
            browser_id: "app:irfanview/i_view64.exe".to_owned(),
            profile_id: None,
            name: "IrfanView".to_owned(),
            profile: String::new(),
            icon: None,
            can_private: false,
            key: None,
            ..Default::default()
        }
    }

    /// The origin is read when the link arrives, because by the time the user
    /// picks, the picker itself is the foreground window.
    #[test]
    fn only_the_origin_reach_binds_the_rule_to_an_app() {
        let url = "https://github.com/a";

        let bound = rule_for(
            url,
            &chosen(),
            false,
            Reaches::FromApp,
            Some("teams".to_owned()),
        )
        .expect("an origin reach with a known origin makes a rule");
        assert_eq!(bound.source_app.as_deref(), Some("teams"));
        assert_eq!(bound.scope, Scope::Any, "it covers any address");

        let site = rule_for(
            url,
            &chosen(),
            false,
            Reaches::Site,
            Some("teams".to_owned()),
        )
        .expect("a site reach makes a rule too");
        assert_eq!(
            site.source_app, None,
            "but it answers whichever app produced the link"
        );
        assert_eq!(site.scope, Scope::Site("github.com".to_owned()));
    }

    /// The picker offers both for a document and used to close as if it had kept either, having
    /// written nothing: a document has no host, and the rule was built from one.
    #[test]
    fn a_document_is_remembered_by_its_type_or_by_the_app_it_came_from() {
        let report = "file:///C:/Users/ana/Downloads/Report.PDF";
        let by_type = rule_for(report, &chosen(), false, Reaches::Site, None)
            .expect("the type of a document makes a rule");
        assert_eq!(by_type.scope, Scope::FileType("pdf".to_owned()));
        assert_eq!(by_type.source_app, None);

        let explorer = Some("explorer".to_owned());
        let by_app = rule_for(report, &chosen(), false, Reaches::FromApp, explorer)
            .expect("the app a document came from makes a rule");
        assert_eq!(by_app.scope, Scope::Any);
        assert_eq!(by_app.source_app.as_deref(), Some("explorer"));

        let elsewhere = "file://host/share/Report.pdf";
        assert!(rule_for(elsewhere, &chosen(), false, Reaches::Site, None).is_none());
    }

    #[test]
    fn an_origin_rule_is_not_written_without_an_origin() {
        assert!(
            rule_for(
                "https://github.com/a",
                &chosen(),
                false,
                Reaches::FromApp,
                None
            )
            .is_none()
        );
    }

    #[test]
    fn just_this_time_leaves_nothing_behind() {
        assert!(
            rule_for(
                "https://github.com/a",
                &chosen(),
                false,
                Reaches::Once,
                None
            )
            .is_none()
        );
    }

    #[test]
    fn the_rule_carries_the_profile_and_the_private_choice() {
        let rule = rule_for("https://github.com/a", &chosen(), true, Reaches::Site, None)
            .expect("should make a rule");
        assert_eq!(rule.target.browser_id, "chrome");
        assert_eq!(rule.target.profile_id.as_deref(), Some("Default"));
        assert!(rule.private);
    }

    #[test]
    fn a_prefix_reach_remembers_the_canonical_first_folder_of_the_link() {
        let rule = rule_for(
            "https://GitHub.com/enterprise1/repo?x#y",
            &chosen(),
            false,
            Reaches::Prefix,
            None,
        )
        .expect("a prefix rule");
        assert_eq!(
            rule.scope,
            Scope::Prefix("https://github.com/enterprise1".to_owned())
        );
        assert_eq!(rule.source_app, None);
    }

    #[test]
    fn an_ending_and_a_piece_reach_remember_what_the_picker_offered() {
        let url = "https://github.com/Enterprise1/Report.PDF?dl=1";
        let ending = rule_for(url, &chosen(), false, Reaches::Suffix, None).expect("an ending");
        assert_eq!(ending.scope, Scope::Suffix(".pdf".to_owned()));
        let piece = rule_for(url, &chosen(), false, Reaches::Contains, None).expect("a piece");
        assert_eq!(piece.scope, Scope::Contains("enterprise1".to_owned()));
        assert_eq!(piece.source_app, None);
        assert!(
            rule_for(
                "https://github.com/",
                &chosen(),
                false,
                Reaches::Suffix,
                None
            )
            .is_none()
        );
        assert!(
            rule_for(
                "https://github.com/",
                &chosen(),
                false,
                Reaches::Contains,
                None
            )
            .is_none()
        );
    }

    #[test]
    fn a_prefix_reach_on_a_root_link_makes_no_rule() {
        assert!(
            rule_for(
                "https://github.com/",
                &chosen(),
                false,
                Reaches::Prefix,
                None
            )
            .is_none()
        );
    }

    #[test]
    fn an_app_row_is_always_remembered_by_the_type_of_the_document() {
        let report = "file:///C:/Users/ana/Downloads/Report.PDF";
        for reach in [Reaches::Url, Reaches::Host, Reaches::Site] {
            let rule = rule_for(report, &app_row(), false, reach, None)
                .expect("an app row makes a rule whichever the reach");
            assert_eq!(rule.scope, Scope::FileType("pdf".to_owned()));
            assert_eq!(rule.target.browser_id, "app:irfanview/i_view64.exe");
        }
        let by_type = rule_for(report, &app_row(), false, Reaches::Site, None)
            .expect("an app row makes a rule by the type");
        assert_eq!(by_type.scope, Scope::FileType("pdf".to_owned()));
        assert_eq!(by_type.source_app, None);
    }

    #[test]
    fn an_app_row_keeps_the_source_bound_but_the_scope_stays_the_type() {
        let rule = rule_for(
            "file:///C:/Users/ana/Downloads/Report.PDF",
            &app_row(),
            false,
            Reaches::FromApp,
            Some("explorer".to_owned()),
        )
        .expect("an origin reach with a known origin makes a rule");
        assert_eq!(rule.scope, Scope::FileType("pdf".to_owned()));
        assert_eq!(rule.source_app.as_deref(), Some("explorer"));
    }

    #[test]
    fn an_app_row_is_never_private() {
        let rule = rule_for(
            "file:///C:/Users/ana/Downloads/Report.PDF",
            &app_row(),
            true,
            Reaches::Site,
            None,
        )
        .expect("an app row makes a rule");
        assert!(!rule.private);
    }

    #[test]
    fn an_app_row_makes_no_rule_for_a_web_address() {
        assert!(
            rule_for(
                "https://github.com/a",
                &app_row(),
                false,
                Reaches::Site,
                None
            )
            .is_none()
        );
        assert!(
            rule_for(
                "https://github.com/a",
                &app_row(),
                false,
                Reaches::FromApp,
                Some("teams".to_owned())
            )
            .is_none()
        );
    }
}
