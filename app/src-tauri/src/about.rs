use serde::Serialize;

use linkunbound_core::{Language, yes_or_no};

use crate::rules::shown_origin;
use crate::{HERE, catalogue, platform, shop, store, system, update};
use linkunbound_core::same_name;

const NOTICES: &str = include_str!("../../../THIRD-PARTY-BUNDLED.md");
const LICENCES: &str = include_str!("../../../THIRD-PARTY-LICENSES.md");

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Build {
    version: &'static str,
    license: &'static str,
    repository: &'static str,
    candidates: bool,
    candidates_apply: bool,
    kept_by_the_store: bool,
    not_sold: bool,
}

#[tauri::command]
pub fn about() -> Build {
    let kept = update::looked(store().dir());
    let store_copy = update::route().route == update::Route::Store;
    Build {
        version: HERE,
        license: "GPL-3.0-only",
        repository: "https://github.com/rgdevment/LinkUnbound",
        candidates: update::tracking(HERE, kept.candidates),
        candidates_apply: <platform::Current as platform::Updates>::OFFERS_RELEASES && !store_copy,
        kept_by_the_store: store_copy,
        not_sold: store_copy && !shop::sold(),
    }
}

#[tauri::command]
pub fn notices(licences: bool) -> &'static str {
    if licences { LICENCES } else { NOTICES }
}

/// The system facts a report opens with, in the words of the language the person chose.
fn facts(
    state: &system::SystemState,
    browsers: &[String],
    words: &linkunbound_core::Strings,
) -> Vec<(String, String)> {
    let yes_no = |on| yes_or_no(on, words).to_owned();
    let held = state.associations.iter().filter(|a| a.held).count();
    vec![
        (
            words.report_fact_version.to_owned(),
            env!("CARGO_PKG_VERSION").to_owned(),
        ),
        (
            words.report_fact_system.to_owned(),
            std::env::consts::OS.to_owned(),
        ),
        (
            words.report_fact_registered.to_owned(),
            yes_no(state.registered),
        ),
        (
            words.report_fact_default.to_owned(),
            yes_no(state.is_default),
        ),
        (
            words.report_fact_health.to_owned(),
            health_name(state.health, words).to_owned(),
        ),
        (
            words.report_fact_associations.to_owned(),
            words.report_associations(&held.to_string(), &state.associations.len().to_string()),
        ),
        (
            words.report_fact_startup.to_owned(),
            yes_no(state.starts_with_system),
        ),
        (
            words.report_fact_edge.to_owned(),
            yes_no(state.edge_installed),
        ),
        (words.report_fact_browsers.to_owned(), browsers.join(", ")),
    ]
}

fn health_name(health: system::Health, words: &linkunbound_core::Strings) -> &'static str {
    use system::Health;
    match health {
        Health::Fine => words.report_health_fine,
        Health::Stale => words.report_health_stale,
        Health::BuildTree => words.report_health_build_tree,
        Health::WrongBinary => words.report_health_wrong_binary,
        Health::NoResident => words.report_health_no_resident,
        Health::Mounted => words.report_health_mounted,
        Health::NotRegistered => words.report_health_not_registered,
    }
}

#[tauri::command]
pub fn maintenance_report() -> Result<String, String> {
    let store = store();
    let prefs = store.prefs();
    let words = Language::chosen(&prefs.locale).strings();
    let state = platform::Registration::state(&platform::Current);
    let names: Vec<String> = catalogue().iter().map(|b| b.name.clone()).collect();
    let facts = facts(&state, &names, &words);
    let mut rules = store.rules().unwrap_or_default();
    for rule in &mut rules.rules {
        // The name a person reads, with the key the rule matches by when they differ.
        rule.source_app = rule
            .source_app
            .as_deref()
            .map(|saved| match shown_origin(saved) {
                name if same_name(&name, saved) => name,
                name => format!("{name} ({saved})"),
            });
    }
    let errors = linkunbound_core::journal(store.dir());
    let body = linkunbound_core::diagnostics(HERE, &facts, &rules, &prefs, &words, &errors);

    let named = format!("{}.md", words.report_file);
    let target = std::env::var_os("USERPROFILE")
        .or_else(|| std::env::var_os("HOME"))
        .map_or_else(std::env::temp_dir, std::path::PathBuf::from)
        .join("Desktop")
        .join(&named);
    let target = if target.parent().is_some_and(std::path::Path::is_dir) {
        target
    } else {
        std::env::temp_dir().join(&named)
    };
    std::fs::write(&target, body).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().into_owned())
}

#[cfg(test)]
impl Build {
    /// A filled-in value for the IPC contract test, which pins what the page receives.
    pub(crate) fn sample() -> Self {
        Self {
            version: "1.2.3",
            license: "MIT",
            repository: "https://example.test/repo",
            candidates: true,
            candidates_apply: true,
            kept_by_the_store: true,
            not_sold: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{facts, health_name};
    use crate::system::{Association, Health, SystemState};
    use linkunbound_core::Language;

    fn state(health: Health) -> SystemState {
        SystemState {
            registered: true,
            is_default: false,
            health,
            associations: vec![
                Association {
                    scheme: "http".to_owned(),
                    held: true,
                },
                Association {
                    scheme: "https".to_owned(),
                    held: false,
                },
            ],
            starts_with_system: true,
            edge_installed: false,
            startup_is_ours: true,
            registered_path: None,
        }
    }

    #[test]
    fn the_facts_come_from_the_chosen_language_and_never_from_a_debug() {
        let browsers = ["Firefox".to_owned(), "Brave".to_owned()];
        for (code, yes, no, held, health) in [
            ("es", "sí", "no", "1 de 2", "todo en orden"),
            ("en", "yes", "no", "1 of 2", "all good"),
        ] {
            let words = Language::of_code(code).expect("embedded").strings();
            let got = facts(&state(Health::Fine), &browsers, &words);
            let value = |label: &str| {
                got.iter()
                    .find(|(k, _)| k == label)
                    .unwrap_or_else(|| panic!("{label} in {got:?}"))
                    .1
                    .clone()
            };
            assert_eq!(value(words.report_fact_registered), yes);
            assert_eq!(value(words.report_fact_default), no);
            assert_eq!(value(words.report_fact_associations), held);
            assert_eq!(value(words.report_fact_health), health);
            assert_eq!(value(words.report_fact_browsers), "Firefox, Brave");
            assert!(
                got.iter()
                    .all(|(_, v)| v != "true" && v != "false" && v != "Fine")
            );
        }
    }

    #[test]
    fn every_health_has_its_own_sentence() {
        for code in ["es", "en"] {
            let words = Language::of_code(code).expect("embedded").strings();
            let all = [
                Health::Fine,
                Health::Stale,
                Health::BuildTree,
                Health::WrongBinary,
                Health::NoResident,
                Health::NotRegistered,
            ];
            let said: std::collections::HashSet<_> =
                all.iter().map(|h| health_name(*h, &words)).collect();
            assert_eq!(said.len(), all.len());
        }
    }
}
