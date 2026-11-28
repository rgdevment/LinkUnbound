//! The apps Windows offers for the documents this app is sent, as the browsers screen lists them:
//! each once, with the types it opens, and a switch that keeps it out of the picker.

use std::collections::BTreeSet;

use linkunbound_core::{Browser, local_web_file_extensions};
use linkunbound_shell::opener;
use serde::Serialize;

use crate::{app_icon_data, catalogue, store};

#[derive(Serialize)]
pub struct AppView {
    key: String,
    name: String,
    icon: Option<String>,
    /// The types it is offered for, without the dot, in the order the system lists them.
    kinds: Vec<String>,
    hidden: bool,
}

/// One row per app, however many types offer it: the first name and icon seen stand for it.
fn gathered(
    offered: impl IntoIterator<Item = (String, opener::Offered)>,
    hidden: &BTreeSet<String>,
) -> Vec<(opener::Offered, Vec<String>, bool)> {
    let mut rows: Vec<(opener::Offered, Vec<String>, bool)> = Vec::new();
    for (kind, app) in offered {
        match rows.iter_mut().find(|(seen, _, _)| seen.key == app.key) {
            Some((_, kinds, _)) if !kinds.contains(&kind) => kinds.push(kind),
            Some(_) => {}
            None => {
                let off = hidden.contains(&app.key);
                rows.push((app, vec![kind], off));
            }
        }
    }
    rows
}

fn listed(browsers: &[Browser], hidden: &BTreeSet<String>) -> Vec<AppView> {
    let offered = local_web_file_extensions().iter().flat_map(|kind| {
        opener::apps_of_type(kind, browsers)
            .into_iter()
            .map(|app| ((*kind).to_owned(), app))
    });
    gathered(offered, hidden)
        .into_iter()
        .map(|(app, kinds, hidden)| AppView {
            icon: app_icon_data(&app.icon, &app.key),
            key: app.key,
            name: app.name,
            kinds,
            hidden,
        })
        .collect()
}

/// Async: it asks the shell once per type, which is not something to hold the window for.
#[tauri::command(async)]
pub fn apps_list() -> Result<Vec<AppView>, String> {
    let hidden = store().browsers().map_err(|e| e.to_string())?.hidden_apps;
    Ok(listed(&catalogue(), &hidden))
}

#[tauri::command(async)]
pub fn apps_set_hidden(key: String, hidden: bool) -> Result<Vec<AppView>, String> {
    let store = store();
    let mut config = store.browsers().map_err(|e| e.to_string())?;
    if hidden {
        config.hidden_apps.insert(key);
    } else {
        config.hidden_apps.remove(&key);
    }
    store.save_browsers(&config).map_err(|e| e.to_string())?;
    Ok(listed(&catalogue(), &config.hidden_apps))
}

#[cfg(test)]
mod tests {
    use super::gathered;
    use linkunbound_shell::opener::Offered;

    fn app(key: &str) -> Offered {
        Offered {
            key: key.to_owned(),
            name: key.to_owned(),
            icon: String::new(),
        }
    }

    #[test]
    fn an_app_offered_for_several_types_is_one_row_that_names_them() {
        let hidden = ["gimp".to_owned()].into();
        let rows = gathered(
            [
                ("svg".to_owned(), app("photos")),
                ("svg".to_owned(), app("gimp")),
                ("webp".to_owned(), app("photos")),
                ("webp".to_owned(), app("photos")),
            ],
            &hidden,
        );
        let seen: Vec<(&str, Vec<&str>, bool)> = rows
            .iter()
            .map(|(app, kinds, off)| {
                (
                    app.key.as_str(),
                    kinds.iter().map(String::as_str).collect(),
                    *off,
                )
            })
            .collect();
        assert_eq!(
            seen,
            [
                ("photos", vec!["svg", "webp"], false),
                ("gimp", vec!["svg"], true)
            ]
        );
    }
}
