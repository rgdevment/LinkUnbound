use std::collections::BTreeSet;
use std::path::PathBuf;

use linkunbound_core::Language;
use serde_json::{Map, Value};

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../locales")
}

fn read(code: &str) -> Value {
    let text = std::fs::read_to_string(folder().join(format!("{code}.json")))
        .unwrap_or_else(|e| panic!("locales/{code}.json is unreadable: {e}"));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("locales/{code}.json is not JSON: {e}"))
}

fn shell(file: &Value) -> &Map<String, Value> {
    file["shell"]
        .as_object()
        .expect("the file has a shell section")
}

fn variables(text: &str) -> BTreeSet<&str> {
    let mut names = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else { break };
        names.insert(after[..end].trim());
        rest = &after[end + 2..];
    }
    names
}

fn codes() -> Vec<String> {
    let mut codes: Vec<String> = std::fs::read_dir(folder())
        .expect("the locales folder is readable")
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            (path.extension()? == "json").then(|| path.file_stem()?.to_str().map(str::to_owned))?
        })
        .collect();
    codes.sort();
    codes
}

#[test]
fn every_language_speaks_with_the_keys_and_variables_english_has() {
    let english = read("en");
    let reference = shell(&english);
    for code in codes() {
        let file = read(&code);
        assert!(
            file["meta"]["name"]
                .as_str()
                .is_some_and(|n| !n.trim().is_empty()),
            "locales/{code}.json names its language in meta.name"
        );
        for (key, value) in shell(&file) {
            let text = value.as_str().unwrap_or_default();
            assert!(!text.trim().is_empty(), "{code}: shell.{key} is blank");
            let Some(wanted) = reference.get(key).and_then(Value::as_str) else {
                panic!("{code}: shell.{key} is not a key English has");
            };
            assert_eq!(
                variables(text),
                variables(wanted),
                "{code}: shell.{key} names other variables than English"
            );
        }
    }
}

#[test]
fn the_picker_reads_what_each_file_says() {
    let english = read("en");
    for (language, code) in [(Language::Spanish, "es"), (Language::English, "en")] {
        let file = read(code);
        let written = shell(&file);
        for (key, text) in language.strings().pairs() {
            let expected = written.get(key).unwrap_or(&english["shell"][key]);
            assert_eq!(
                expected.as_str(),
                Some(text),
                "{code}: shell.{key} is not what the picker shows"
            );
        }
    }
}
