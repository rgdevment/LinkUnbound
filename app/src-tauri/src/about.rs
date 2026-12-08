use serde::Serialize;

use linkunbound_core::{ReportFacts, Veil, compose_report};

use crate::platform::Diagnostics;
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
    let kept = update::looked(&crate::folders::own_dir());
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

/// What the registration looks like today, in the report's fixed English.
fn registration_said(state: &system::SystemState) -> String {
    let yes_no = |on: bool| if on { "yes" } else { "no" };
    let held = state.associations.iter().filter(|a| a.held).count();
    format!(
        "registered {} · default {} · health {} · associations {held} of {} · starts with the system {} · Edge installed {}",
        yes_no(state.registered),
        yes_no(state.is_default),
        health_name(state.health),
        state.associations.len(),
        yes_no(state.starts_with_system),
        yes_no(state.edge_installed),
    )
}

const fn health_name(health: system::Health) -> &'static str {
    use system::Health;
    match health {
        Health::Fine => "all good",
        Health::Stale => "the registration points where tabear no longer is",
        Health::BuildTree => "running from a build folder",
        Health::WrongBinary => "the registration points at the settings window",
        Health::NoResident => "the program that opens links is missing",
        Health::Mounted => "running from the disk image",
        Health::NotRegistered => "not registered",
    }
}

fn channel_name(route: update::Route, system: &impl Diagnostics) -> &'static str {
    match route {
        update::Route::Store => "Microsoft Store",
        update::Route::Brew => "Homebrew",
        update::Route::Download => system.downloaded_as(),
    }
}

/// The whole report, from the one composer the preview, Copy and Save share.
fn report() -> String {
    let store = store();
    let prefs = store.prefs();
    let dir = store.dir().to_path_buf();
    let usual = linkunbound_core::shared_home().is_some_and(|shared| shared == dir);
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
    let runs = linkunbound_core::runs::runs(&dir);
    let facts = ReportFacts {
        version: HERE.to_owned(),
        channel: channel_name(update::route().route, &platform::Current).to_owned(),
        system: format!(
            "{} · {}",
            platform::Current.system_name(),
            std::env::consts::ARCH
        ),
        runtime: format!(
            "Tauri {} · Slint {} · WebView {}",
            tauri::VERSION,
            env!("TABEAR_SLINT"),
            tauri::webview_version().unwrap_or_else(|_| "unknown".to_owned())
        ),
        up: linkunbound_core::up_said(runs.as_ref(), linkunbound_core::runs::now_ms()),
        last_update: linkunbound_core::update_said(runs.as_ref()),
        data: if usual {
            format!("usual folder, {}", dir.display())
        } else {
            "this build's own folder, <data>".to_owned()
        },
        registration: registration_said(&platform::Registration::state(&platform::Current)),
        browsers: catalogue().iter().map(|b| b.name.clone()).collect(),
        now: linkunbound_core::seconds_now().unwrap_or(0),
    };
    let veil = Veil::of_this_account((!usual).then_some(dir.as_path()));
    compose_report(
        &facts,
        &rules,
        &prefs,
        &linkunbound_core::journal::entries(&dir),
        &veil,
    )
}

/// The text the page shows and copies.
#[tauri::command(async)]
pub fn report_text() -> String {
    report()
}

/// Puts the same text on the clipboard natively: the page's own clipboard needs a gesture that
/// an awaited call has already spent. Composed off the main thread, so the window keeps drawing,
/// and handed to the clipboard on it.
#[tauri::command(async)]
pub fn report_copy(app: tauri::AppHandle) -> Result<(), String> {
    let text = report();
    let (said, heard) = std::sync::mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = said.send(platform::Current.copy_text(&text));
    })
    .map_err(|e| e.to_string())?;
    if heard.recv().unwrap_or(false) {
        Ok(())
    } else {
        Err("the clipboard would not take the report".to_owned())
    }
}

/// The desktop the system names, or the temporary folder when it names none that exists.
fn saved_at(desktop: Option<std::path::PathBuf>, named: &str) -> std::path::PathBuf {
    desktop
        .filter(|at| at.is_dir())
        .unwrap_or_else(std::env::temp_dir)
        .join(named)
}

/// Writes the same text as a `.txt` on the desktop, or in the temporary folder without one.
#[tauri::command(async)]
pub fn report_save() -> Result<String, String> {
    let day = linkunbound_core::day_of(linkunbound_core::seconds_now().unwrap_or(0));
    let target = saved_at(
        platform::Current.desktop(),
        &format!("tabear-report-{day}.txt"),
    );
    std::fs::write(&target, report()).map_err(|e| e.to_string())?;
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
    use super::{channel_name, health_name, registration_said, saved_at};
    use crate::system::{Association, Health, SystemState};
    use crate::update::Route;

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
    fn the_registration_reads_as_words_and_never_as_a_debug() {
        let said = registration_said(&state(Health::Fine));
        assert_eq!(
            said,
            "registered yes · default no · health all good · associations 1 of 2 · starts with the system yes · Edge installed no"
        );
        assert!(!said.contains("true") && !said.contains("Fine"));
    }

    #[test]
    fn every_health_has_its_own_sentence() {
        let all = [
            Health::Fine,
            Health::Stale,
            Health::BuildTree,
            Health::WrongBinary,
            Health::NoResident,
            Health::Mounted,
            Health::NotRegistered,
        ];
        let said: std::collections::HashSet<_> = all.iter().map(|h| health_name(*h)).collect();
        assert_eq!(said.len(), all.len());
    }

    #[test]
    fn every_channel_is_named() {
        let system = crate::platform::fake::System::<crate::platform::fake::WindowsLike>::default();
        assert_eq!(channel_name(Route::Store, &system), "Microsoft Store");
        assert_eq!(channel_name(Route::Brew, &system), "Homebrew");
        assert_eq!(channel_name(Route::Download, &system), "download");
    }

    #[test]
    fn the_report_lands_on_the_desktop_the_system_names_or_in_the_temporary_folder() {
        let moved = tempfile::tempdir().expect("a folder standing in for a OneDrive desktop");
        assert_eq!(
            saved_at(Some(moved.path().to_path_buf()), "r.txt"),
            moved.path().join("r.txt")
        );
        let gone = moved.path().join("not-there");
        assert_eq!(
            saved_at(Some(gone), "r.txt"),
            std::env::temp_dir().join("r.txt")
        );
        assert_eq!(saved_at(None, "r.txt"), std::env::temp_dir().join("r.txt"));
    }
}
