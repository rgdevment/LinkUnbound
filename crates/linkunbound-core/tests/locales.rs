use linkunbound_core::Language;
use serde_json::Value;

const SPANISH: &str = include_str!("../../../locales/es.json");
const ENGLISH: &str = include_str!("../../../locales/en.json");

fn positional(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        match rest[start..].find("}}") {
            Some(end) => {
                out.push_str("{}");
                rest = &rest[start + end + 2..];
            }
            None => {
                rest = &rest[start..];
                break;
            }
        }
    }
    out.push_str(rest);
    out
}

fn check(language: Language, json: &str) {
    let file: Value = serde_json::from_str(json).expect("the locale file is valid JSON");
    let shell = file["shell"]
        .as_object()
        .expect("the file has a shell section");
    let pairs = language.strings().pairs();

    for (key, text) in &pairs {
        let written = shell
            .get(*key)
            .and_then(Value::as_str)
            .unwrap_or_else(|| panic!("shell.{key} is missing or not a string"));
        assert_eq!(
            positional(written),
            *text,
            "shell.{key} differs from the catalogue"
        );
    }

    let known: Vec<&str> = pairs.iter().map(|(key, _)| *key).collect();
    let extra: Vec<&String> = shell
        .keys()
        .filter(|key| !known.contains(&key.as_str()))
        .collect();
    assert!(
        extra.is_empty(),
        "shell has keys the catalogue lacks: {extra:?}"
    );
}

#[test]
fn the_spanish_shell_section_matches_the_catalogue() {
    check(Language::Spanish, SPANISH);
}

#[test]
fn the_english_shell_section_matches_the_catalogue() {
    check(Language::English, ENGLISH);
}
