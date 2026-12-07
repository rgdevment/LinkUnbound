//! For each type of document this app is sent, the apps Windows offers for it, as the browsers
//! screen lists them: none is in the picker until the person chooses it for that type.

use std::collections::{BTreeMap, HashMap};

use linkunbound_core::{Browser, local_web_file_extensions};
use linkunbound_shell::opener;
use serde::Serialize;

use crate::{app_icon_data, catalogue, store};

#[derive(Serialize)]
pub struct AppChoice {
    key: String,
    name: String,
    icon: Option<String>,
    chosen: bool,
}

#[derive(Serialize)]
pub struct KindView {
    /// The extension, without the dot.
    kind: String,
    apps: Vec<AppChoice>,
}

/// One type's apps, each marked by whether the person chose it for that type.
pub(crate) fn marked(
    offered: Vec<opener::Offered>,
    chosen: Option<&Vec<String>>,
) -> Vec<(opener::Offered, bool)> {
    offered
        .into_iter()
        .map(|app| {
            let on = chosen
                .is_some_and(|keys| keys.iter().any(|key| opener::current_key(key) == app.key));
            (app, on)
        })
        .collect()
}

/// The choice for one type, with the app last in its order when it is chosen; a type left with
/// no app is forgotten. A key saved by an older version goes as the app's key does today.
pub(crate) fn choose(
    file_apps: &mut BTreeMap<String, Vec<String>>,
    kind: &str,
    key: &str,
    on: bool,
) {
    let keys = file_apps.entry(kind.to_owned()).or_default();
    keys.retain(|one| opener::current_key(one) != key);
    if on {
        keys.push(key.to_owned());
    }
    if keys.is_empty() {
        file_apps.remove(kind);
    }
}

fn listed(browsers: &[Browser], file_apps: &BTreeMap<String, Vec<String>>) -> Vec<KindView> {
    let mut icons: HashMap<String, Option<String>> = HashMap::new();
    local_web_file_extensions()
        .iter()
        .filter_map(|kind| {
            let apps: Vec<AppChoice> =
                marked(opener::apps_of_type(kind, browsers), file_apps.get(*kind))
                    .into_iter()
                    .map(|(app, chosen)| AppChoice {
                        icon: icons
                            .entry(app.key.clone())
                            .or_insert_with(|| app_icon_data(&app.icon, &app.key))
                            .clone(),
                        key: app.key,
                        name: app.name,
                        chosen,
                    })
                    .collect();
            (!apps.is_empty()).then(|| KindView {
                kind: (*kind).to_owned(),
                apps,
            })
        })
        .collect()
}

/// Async: it asks the shell once per type, which is not something to hold the window for.
#[tauri::command(async)]
pub fn apps_list() -> Result<Vec<KindView>, String> {
    let file_apps = store().browsers().map_err(|e| e.to_string())?.file_apps;
    Ok(listed(&catalogue(), &file_apps))
}

/// Only a type this app is sent, and to turn an app on only one Windows offers for it.
#[tauri::command(async)]
pub fn apps_set_chosen(kind: String, key: String, chosen: bool) -> Result<Vec<KindView>, String> {
    if !local_web_file_extensions().contains(&kind.as_str()) {
        return Err("ruleValueNotFileType".into());
    }
    let browsers = catalogue();
    if chosen
        && !opener::apps_of_type(&kind, &browsers)
            .iter()
            .any(|app| app.key == key)
    {
        return Err("browserGone".into());
    }
    let store = store();
    let mut config = store.browsers().map_err(|e| e.to_string())?;
    choose(&mut config.file_apps, &kind, &key, chosen);
    store.save_browsers(&config).map_err(|e| e.to_string())?;
    Ok(listed(&browsers, &config.file_apps))
}

#[cfg(test)]
impl KindView {
    /// A filled-in value for the IPC contract test, which pins what the page receives.
    pub(crate) fn sample() -> Self {
        Self {
            kind: "pdf".to_owned(),
            apps: vec![AppChoice {
                key: "reader".to_owned(),
                name: "Reader".to_owned(),
                icon: Some("data:image/png;base64,AAAA".to_owned()),
                chosen: true,
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{choose, marked};
    use linkunbound_shell::opener::Offered;

    fn app(key: &str) -> Offered {
        Offered {
            key: key.to_owned(),
            name: key.to_owned(),
            icon: String::new(),
            package: None,
        }
    }

    #[test]
    fn an_app_is_chosen_for_one_type_and_not_the_others() {
        let mut file_apps = BTreeMap::new();
        choose(&mut file_apps, "webp", "photos", true);
        choose(&mut file_apps, "webp", "gimp", true);
        choose(&mut file_apps, "svg", "gimp", true);
        let webp = marked(vec![app("photos"), app("gimp")], file_apps.get("webp"));
        let pdf = marked(vec![app("photos")], file_apps.get("pdf"));
        assert!(webp.iter().all(|(_, on)| *on));
        assert!(pdf.iter().all(|(_, on)| !*on));
        assert_eq!(file_apps["webp"], ["photos", "gimp"]);

        choose(&mut file_apps, "svg", "gimp", false);
        assert!(!file_apps.contains_key("svg"));
        assert_eq!(file_apps["webp"], ["photos", "gimp"]);
    }
}
