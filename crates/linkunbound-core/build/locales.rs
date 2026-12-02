use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

pub const REFERENCE: &str = "en";

pub struct Language {
    pub code: String,
    pub name: String,
    pub shell: BTreeMap<String, String>,
}

pub struct Locales {
    pub languages: Vec<Language>,
    pub keys: Vec<(String, String)>,
    pub read: Vec<PathBuf>,
}

#[must_use]
pub fn normalised(code: &str) -> String {
    code.trim().to_ascii_lowercase().replace('_', "-")
}

struct Own {
    code: String,
    name: String,
    shell: BTreeMap<String, String>,
}

/// # Errors
/// A message a translator can act on: what is wrong, in which file, and what to do.
pub fn load(root: &Path) -> Result<Locales, String> {
    let mut read = vec![root.to_path_buf()];
    let found = codes(root)?;
    let english_files = shell_files(root, REFERENCE, &mut read)?;
    let mut own = Vec::new();
    for code in &found {
        let files = shell_files(root, code, &mut read)?;
        if let Some(missing) = english_files.difference(&files).next() {
            if let Some(spelled) = files.iter().find(|f| f.eq_ignore_ascii_case(missing)) {
                return Err(format!(
                    "locales/{code}/shell/{spelled}.json must be named {missing}.json, as in locales/{REFERENCE}/shell/"
                ));
            }
            return Err(format!(
                "locales/{code} is missing shell/{missing}.json: copy it from locales/{REFERENCE}/shell/"
            ));
        }
        if let Some(extra) = files.difference(&english_files).next() {
            return Err(format!(
                "locales/{code} has shell/{extra}.json, which locales/{REFERENCE}/shell/ does not: remove it or add it to English first"
            ));
        }
        let mut shell = BTreeMap::new();
        let mut from: BTreeMap<String, String> = BTreeMap::new();
        for file in &files {
            for (key, text) in words(root, code, file, &mut read)? {
                if let Some(before) = from.get(&key) {
                    return Err(format!(
                        "locales/{code}: the key {key} is in both shell/{before}.json and shell/{file}.json: keep it in one"
                    ));
                }
                from.insert(key.clone(), file.clone());
                shell.insert(key, text);
            }
        }
        let name = meta_name(root, code, &mut read)?;
        own.push(Own {
            code: code.clone(),
            name,
            shell,
        });
    }

    let keys: Vec<(String, String)> = own
        .iter()
        .find(|o| o.code == REFERENCE)
        .map(|o| o.shell.clone().into_iter().collect())
        .unwrap_or_default();
    let languages = own
        .iter()
        .map(|o| Language {
            code: o.code.clone(),
            name: o.name.clone(),
            shell: resolved(&own, o, &keys),
        })
        .collect();
    Ok(Locales {
        languages,
        keys,
        read,
    })
}

fn codes(root: &Path) -> Result<Vec<String>, String> {
    let mut found = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|e| format!("{}: {e}", root.display()))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if !path.join("meta.json").is_file() {
            continue;
        }
        let code = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_owned();
        let named_well = !code.is_empty()
            && code
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if !named_well {
            return Err(format!(
                "locales/{code}: a language is named by letters, digits, - and _ alone"
            ));
        }
        found.push(code);
    }
    // Sorted as a tag is compared, so "the first pt-*" is the same here and in Settings.
    found.sort_by_key(|c| normalised(c));
    for pair in found.windows(2) {
        if normalised(&pair[0]) == normalised(&pair[1]) {
            return Err(format!(
                "locales/{} and locales/{} name the same language: keep one",
                pair[0], pair[1]
            ));
        }
    }
    if !found.iter().any(|c| c == REFERENCE) {
        return Err(format!(
            "locales/{REFERENCE}/meta.json is missing: English is the reference"
        ));
    }
    Ok(found)
}

fn resolved(all: &[Own], language: &Own, keys: &[(String, String)]) -> BTreeMap<String, String> {
    let primary = normalised(&language.code)
        .split('-')
        .next()
        .unwrap_or_default()
        .to_owned();
    let parent = all
        .iter()
        .find(|o| normalised(&o.code) == primary && o.code != language.code);
    keys.iter()
        .map(|(key, english)| {
            let text = language
                .shell
                .get(key)
                .or_else(|| parent.and_then(|p| p.shell.get(key)))
                .unwrap_or(english);
            (key.clone(), text.clone())
        })
        .collect()
}

fn shell_files(
    root: &Path,
    code: &str,
    read: &mut Vec<PathBuf>,
) -> Result<BTreeSet<String>, String> {
    let folder = root.join(code).join("shell");
    read.push(root.join(code));
    read.push(folder.clone());
    let Ok(entries) = std::fs::read_dir(&folder) else {
        return Err(format!(
            "locales/{code} has no shell folder: copy locales/{REFERENCE}/shell/"
        ));
    };
    let mut names = BTreeSet::new();
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            names.insert(stem.to_owned());
        }
    }
    Ok(names)
}

fn parsed(path: &Path, shown: &str, read: &mut Vec<PathBuf>) -> Result<Value, String> {
    read.push(path.to_path_buf());
    let text = std::fs::read_to_string(path).map_err(|e| format!("{shown}: {e}"))?;
    serde_json::from_str(&text).map_err(|e| format!("{shown} is not valid JSON: {e}"))
}

fn words(
    root: &Path,
    code: &str,
    file: &str,
    read: &mut Vec<PathBuf>,
) -> Result<Vec<(String, String)>, String> {
    let shown = format!("locales/{code}/shell/{file}.json");
    let path = root.join(code).join("shell").join(format!("{file}.json"));
    let Value::Object(map) = parsed(&path, &shown, read)? else {
        return Err(format!("{shown} must be an object of \"key\": \"text\""));
    };
    map.into_iter()
        .map(|(key, value)| match value {
            Value::String(text) => Ok((key, text)),
            _ => Err(format!("{shown}: {key} is not text")),
        })
        .collect()
}

fn meta_name(root: &Path, code: &str, read: &mut Vec<PathBuf>) -> Result<String, String> {
    let shown = format!("locales/{code}/meta.json");
    let meta = parsed(&root.join(code).join("meta.json"), &shown, read)?;
    meta.get("name")
        .and_then(Value::as_str)
        .map(str::to_owned)
        .ok_or_else(|| format!("{shown} has no \"name\": the language's name, in itself"))
}
