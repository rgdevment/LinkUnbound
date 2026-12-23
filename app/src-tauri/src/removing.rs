//! Deleting a rule, and putting it back as it was.

use linkunbound_core::{Rule, Store};
use serde::{Deserialize, Serialize};

use crate::rules::{RuleView, rules_list};
use crate::store;

/// The rule as stored and where it stood. The page keeps it unread, only to hand it back.
#[derive(Serialize, Deserialize)]
pub struct Removed {
    at: usize,
    rule: Rule,
}

#[derive(Serialize)]
pub struct Removal {
    rules: Vec<RuleView>,
    /// Nothing when the rule was already gone.
    removed: Option<Removed>,
}

#[tauri::command]
pub fn rules_remove(id: String) -> Result<Removal, String> {
    let removed = remove_in(&store(), &id)?;
    Ok(Removal {
        rules: rules_list()?,
        removed,
    })
}

fn remove_in(store: &Store, id: &str) -> Result<Option<Removed>, String> {
    let mut removed = None;
    store
        .edit_rules(|rules| {
            removed = rules.take(id).map(|(at, rule)| Removed { at, rule });
            removed.is_some()
        })
        .map_err(|e| e.to_string())?;
    Ok(removed)
}

#[tauri::command]
pub fn rules_restore(removed: Removed) -> Result<Vec<RuleView>, String> {
    restore_in(&store(), removed)?;
    rules_list()
}

fn restore_in(store: &Store, removed: Removed) -> Result<(), String> {
    let restored = store
        .edit_rules(|rules| rules.put_back(removed.at, removed.rule))
        .map_err(|e| e.to_string())?;
    if restored {
        Ok(())
    } else {
        Err("ruleExists".to_owned())
    }
}

#[cfg(test)]
impl Removal {
    /// A filled-in value for the IPC contract test, which pins what the page receives.
    pub(crate) fn sample() -> Self {
        Self {
            rules: vec![RuleView::sample()],
            removed: Some(Removed {
                at: 1,
                rule: tests::rule("rule-1", "example.com"),
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use linkunbound_core::{Rule, RuleSet, Scope, Store, Target};

    use super::{Removed, remove_in, restore_in};

    pub(super) fn rule(id: &str, site: &str) -> Rule {
        Rule {
            id: id.to_owned(),
            scope: Scope::Site(site.to_owned()),
            source_app: Some("com.example.mail".to_owned()),
            target: Target {
                browser_id: "gone".to_owned(),
                profile_id: Some("Default".to_owned()),
            },
            private: true,
        }
    }

    fn store_of(rules: Vec<Rule>) -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().unwrap();
        let store = Store::at(dir.path());
        store
            .save_rules(&RuleSet {
                schema_version: 2,
                rules,
            })
            .unwrap();
        (dir, store)
    }

    fn three() -> Vec<Rule> {
        vec![
            rule("migrated-0", "a.test"),
            rule("migrated-1", "b.test"),
            rule("migrated-2", "c.test"),
        ]
    }

    /// The page only holds the rule as JSON, so it makes the same trip here.
    fn held(removed: &Removed) -> Removed {
        serde_json::from_str(&serde_json::to_string(removed).unwrap()).unwrap()
    }

    /// Its browser is not installed: the form would refuse it, and undoing must not.
    #[test]
    fn a_rule_comes_back_as_it_was_and_where_it_was_even_without_its_browser() {
        let (_dir, store) = store_of(three());
        let removed = remove_in(&store, "migrated-1").unwrap().unwrap();
        assert_eq!(store.rules().unwrap().rules.len(), 2);
        restore_in(&store, held(&removed)).unwrap();
        assert_eq!(store.rules().unwrap().rules, three());
    }

    #[test]
    fn a_rule_comes_back_even_when_the_list_got_shorter_meanwhile() {
        let (_dir, store) = store_of(three());
        let last = remove_in(&store, "migrated-2").unwrap().unwrap();
        remove_in(&store, "migrated-0").unwrap();
        restore_in(&store, last).unwrap();
        assert_eq!(store.rules().unwrap().rules, three()[1..]);
    }

    #[test]
    fn undoing_twice_does_not_leave_the_rule_twice() {
        let (_dir, store) = store_of(three());
        let removed = remove_in(&store, "migrated-1").unwrap().unwrap();
        restore_in(&store, held(&removed)).unwrap();
        assert_eq!(restore_in(&store, removed), Err("ruleExists".to_owned()));
        assert_eq!(store.rules().unwrap().rules, three());
    }

    /// 1.x let two rules cover the same thing, and undoing must not lose either.
    #[test]
    fn a_rule_comes_back_beside_another_that_already_covered_the_same() {
        let twins = vec![rule("migrated-0", "a.test"), rule("migrated-1", "a.test")];
        let (_dir, store) = store_of(twins.clone());
        let removed = remove_in(&store, "migrated-0").unwrap().unwrap();
        restore_in(&store, removed).unwrap();
        assert_eq!(store.rules().unwrap().rules, twins);
    }

    #[test]
    fn a_rule_saved_again_meanwhile_stays_and_the_deleted_one_does_not_return() {
        let (_dir, store) = store_of(Vec::new());
        let save = || {
            store
                .edit_rules(|rules| {
                    rules.upsert(rule("", "b.test"));
                    true
                })
                .unwrap()
        };
        save();
        let id = store.rules().unwrap().rules[0].id.clone();
        let removed = remove_in(&store, &id).unwrap().unwrap();
        save();
        let now = store.rules().unwrap().rules;
        assert_eq!(restore_in(&store, removed), Err("ruleExists".to_owned()));
        assert_eq!(store.rules().unwrap().rules, now);
    }

    /// The older one would win, and the choice just made would never apply.
    #[test]
    fn a_rule_from_1x_does_not_return_over_the_one_saved_in_its_place() {
        let (_dir, store) = store_of(three());
        let removed = remove_in(&store, "migrated-1").unwrap().unwrap();
        store
            .edit_rules(|rules| {
                rules.upsert(rule("", "b.test"));
                true
            })
            .unwrap();
        let now = store.rules().unwrap().rules;
        assert_eq!(restore_in(&store, removed), Err("ruleExists".to_owned()));
        assert_eq!(store.rules().unwrap().rules, now);
    }

    #[test]
    fn deleting_a_rule_that_is_gone_leaves_nothing_to_undo() {
        let (_dir, store) = store_of(three());
        assert!(remove_in(&store, "nothing-like-it").unwrap().is_none());
        assert_eq!(store.rules().unwrap().rules, three());
    }
}
