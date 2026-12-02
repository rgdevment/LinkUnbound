//! English's `shell` keys become the fields of `Strings`, so a key English lacks does not compile.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use serde_json::{Map, Value};

const REFERENCE: &str = "en";
const KEYWORDS: [&str; 39] = [
    "as", "async", "await", "box", "break", "const", "continue", "crate", "dyn", "else", "enum",
    "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let", "loop", "match", "mod",
    "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true",
    "type", "unsafe", "use", "where", "while",
];

fn main() {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").expect("cargo sets CARGO_MANIFEST_DIR");
    let folder = Path::new(&manifest).join("../../locales");
    println!("cargo:rerun-if-changed={}", folder.display());

    let mut files: Vec<(String, Value)> = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the locales folder is readable") {
        let path = entry.expect("a locales entry is readable").path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        let code = path
            .file_stem()
            .and_then(|s| s.to_str())
            .expect("a locale file is named by its code")
            .to_owned();
        assert!(
            !code.is_empty()
                && code
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'),
            "locales/{code}.json: a locale is named by letters, digits, - and _ alone"
        );
        let file = read(&path, &code);
        shell_of(&file, &code);
        files.push((code, file));
    }
    // Ordered the way a tag is compared, so "the first pt-*" is the same here and in Settings.
    files.sort_by_key(|(c, _)| normalised(c));
    for pair in files.windows(2) {
        assert!(
            normalised(&pair[0].0) != normalised(&pair[1].0),
            "locales/{}.json and locales/{}.json name the same language",
            pair[0].0,
            pair[1].0
        );
    }
    let english = files
        .iter()
        .find(|(c, _)| c == REFERENCE)
        .map(|(_, f)| shell_of(f, REFERENCE))
        .unwrap_or_else(|| panic!("locales/{REFERENCE}.json is the reference and must exist"));

    // A language only the tests read, so it is never built into the app.
    let sample = Path::new(&manifest).join("tests/fixtures/sample-locale.json");
    let sample = read(&sample, "sample");

    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(
        Path::new(&out).join("strings.rs"),
        generate(english, &files, &sample),
    )
    .expect("the generated strings are written");
}

fn read(path: &Path, code: &str) -> Value {
    println!("cargo:rerun-if-changed={}", path.display());
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("{} is not readable: {e}", path.display()));
    serde_json::from_str(&text).unwrap_or_else(|e| panic!("{code}: not valid JSON: {e}"))
}

fn normalised(code: &str) -> String {
    code.to_ascii_lowercase().replace('_', "-")
}

fn shell_of<'a>(file: &'a Value, code: &str) -> &'a Map<String, Value> {
    let shell = file
        .get("shell")
        .and_then(Value::as_object)
        .unwrap_or_else(|| panic!("locales/{code}.json has no shell section"));
    for (key, value) in shell {
        assert!(
            value.is_string(),
            "locales/{code}.json: shell.{key} is not a string"
        );
    }
    shell
}

/// A Rust string literal holding `text`; `Debug` escapes it the way the compiler reads it.
fn literal(text: &str) -> String {
    format!("{text:?}")
}

/// Every key English has, each from this language when it says it and from English when not.
fn resolved(english: &Map<String, Value>, file: &Value, code: &str) -> String {
    let own = shell_of(file, code);
    let mut out = String::from("Strings {\n");
    for (key, fallback) in english {
        let text = own
            .get(key)
            .and_then(Value::as_str)
            .or_else(|| fallback.as_str())
            .expect("checked in shell_of");
        let _ = writeln!(out, "        {key}: {},", literal(text));
    }
    out.push_str("    }");
    out
}

fn generate(english: &Map<String, Value>, files: &[(String, Value)], sample: &Value) -> String {
    let keys: Vec<(&str, &str)> = english
        .iter()
        .map(|(key, value)| {
            assert!(
                is_field(key),
                "shell.{key} must be snake_case to name a field of Strings"
            );
            (key.as_str(), value.as_str().expect("checked in shell_of"))
        })
        .collect();

    let mut code = String::new();
    code.push_str("#[derive(Debug, Clone, Copy, PartialEq, Eq)]\npub struct Strings {\n");
    for (key, _) in &keys {
        let _ = writeln!(code, "    pub {key}: &'static str,");
    }
    code.push_str("}\n\nimpl Strings {\n");

    code.push_str(
        "    #[must_use]\n    pub fn pairs(&self) -> Vec<(&'static str, &'static str)> {\n        vec![\n",
    );
    for (key, _) in &keys {
        let _ = writeln!(code, "            (\"{key}\", self.{key}),");
    }
    code.push_str("        ]\n    }\n");

    for (key, text) in &keys {
        let names = variables(text);
        if names.is_empty() {
            continue;
        }
        let params: Vec<String> = names
            .iter()
            .map(|n| format!("{}: &str", snake(n)))
            .collect();
        let values: Vec<String> = names
            .iter()
            .map(|n| format!("(\"{n}\", {})", snake(n)))
            .collect();
        let _ = write!(
            code,
            "\n    #[must_use]\n    pub fn {key}(&self, {}) -> String {{\n        fill(self.{key}, &[{}])\n    }}\n",
            params.join(", "),
            values.join(", ")
        );
    }
    code.push_str("}\n\n");

    let _ = writeln!(code, "static BUNDLED: [Bundled; {}] = [", files.len());
    for (c, file) in files {
        let name = file
            .get("meta")
            .and_then(|m| m.get("name"))
            .and_then(Value::as_str)
            .unwrap_or(c);
        let _ = writeln!(
            code,
            "    Bundled {{\n        code: {},\n        key: {},\n        name: {},\n        strings: {},\n    }},",
            literal(c),
            literal(&normalised(c)),
            literal(name),
            resolved(english, file, c)
        );
    }
    code.push_str("];\n\n");
    let english_at = files
        .iter()
        .position(|(c, _)| c == REFERENCE)
        .expect("checked in main");
    let _ = writeln!(code, "const REFERENCE_AT: usize = {english_at};\n");
    let _ = writeln!(
        code,
        "#[cfg(test)]\nconst SAMPLE: Strings = {};",
        resolved(english, sample, "sample")
    );
    code
}

fn is_field(key: &str) -> bool {
    key.starts_with(|c: char| c.is_ascii_lowercase())
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

fn variables(text: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut names = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else { break };
        let name = after[..end].trim();
        assert!(
            name.starts_with(|c: char| c.is_ascii_alphabetic())
                && name.chars().all(|c| c.is_ascii_alphanumeric()),
            "{{{{{name}}}}} must be a camelCase name in {text:?}"
        );
        assert!(
            !KEYWORDS.contains(&snake(name).as_str()),
            "{{{{{name}}}}} is a Rust keyword and cannot name a parameter"
        );
        if seen.insert(name.to_owned()) {
            names.push(name.to_owned());
        }
        rest = &after[end + 2..];
    }
    names
}

fn snake(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_uppercase() {
            out.push('_');
            out.push(c.to_ascii_lowercase());
        } else {
            out.push(c);
        }
    }
    out
}
