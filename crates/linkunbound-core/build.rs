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

    let mut codes = Vec::new();
    for entry in std::fs::read_dir(&folder).expect("the locales folder is readable") {
        let path = entry.expect("a locales entry is readable").path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        println!("cargo:rerun-if-changed={}", path.display());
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
        let text = std::fs::read_to_string(&path).expect("a locale file is readable");
        let file: Value = serde_json::from_str(&text)
            .unwrap_or_else(|e| panic!("locales/{code}.json is not valid JSON: {e}"));
        shell_of(&file, &code);
        codes.push(code);
    }
    // Ordered the way a tag is compared, so "the first pt-*" is the same here and in Settings.
    codes.sort_by_key(|c| normalised(c));
    for pair in codes.windows(2) {
        assert!(
            normalised(&pair[0]) != normalised(&pair[1]),
            "locales/{}.json and locales/{}.json name the same language",
            pair[0],
            pair[1]
        );
    }
    assert!(
        codes.iter().any(|c| c == REFERENCE),
        "locales/{REFERENCE}.json is the reference and must exist"
    );

    let english = std::fs::read_to_string(folder.join(format!("{REFERENCE}.json")))
        .expect("the reference locale is readable");
    let english: Value = serde_json::from_str(&english).expect("checked above");
    let shell = shell_of(&english, REFERENCE);

    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(Path::new(&out).join("strings.rs"), generate(shell, &codes))
        .expect("the generated strings are written");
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

fn generate(shell: &Map<String, Value>, codes: &[String]) -> String {
    let keys: Vec<(&str, &str)> = shell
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
        "    fn looked_up(get: impl Fn(&'static str) -> &'static str) -> Self {\n        Self {\n",
    );
    for (key, _) in &keys {
        let _ = writeln!(code, "            {key}: get(\"{key}\"),");
    }
    code.push_str("        }\n    }\n\n");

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

    let _ = writeln!(code, "const BUNDLED: [(&str, &str); {}] = [", codes.len());
    for c in codes {
        let _ = writeln!(
            code,
            "    (\"{c}\", include_str!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/../../locales/{c}.json\"))),"
        );
    }
    code.push_str("];\n");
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
