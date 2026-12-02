//! English's `shell` keys become the fields of `Strings`, so a key English lacks does not compile.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

#[path = "build/locales.rs"]
mod locales;

use locales::{Locales, REFERENCE, normalised};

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
    let found = locales::load(&folder).unwrap_or_else(|why| panic!("{why}"));
    for path in &found.read {
        println!("cargo:rerun-if-changed={}", path.display());
    }
    let out = std::env::var("OUT_DIR").expect("cargo sets OUT_DIR");
    std::fs::write(Path::new(&out).join("strings.rs"), generate(&found))
        .expect("the generated strings are written");
}

/// `Debug` escapes a string the way the compiler reads a literal.
fn literal(text: &str) -> String {
    format!("{text:?}")
}

fn generate(found: &Locales) -> String {
    let keys: Vec<(&str, &str)> = found
        .keys
        .iter()
        .map(|(key, text)| {
            assert!(
                is_field(key),
                "shell key {key} must be snake_case to name a field of Strings"
            );
            (key.as_str(), text.as_str())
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

    let _ = writeln!(
        code,
        "static BUNDLED: [Bundled; {}] = [",
        found.languages.len()
    );
    for language in &found.languages {
        let mut strings = String::from("Strings {\n");
        for (key, text) in &language.shell {
            let _ = writeln!(strings, "            {key}: {},", literal(text));
        }
        strings.push_str("        }");
        let _ = writeln!(
            code,
            "    Bundled {{\n        code: {},\n        key: {},\n        name: {},\n        strings: {strings},\n    }},",
            literal(&language.code),
            literal(&normalised(&language.code)),
            literal(&language.name),
        );
    }
    code.push_str("];\n\n");
    let english_at = found
        .languages
        .iter()
        .position(|l| l.code == REFERENCE)
        .expect("load refuses a folder without English");
    let _ = writeln!(code, "const REFERENCE_AT: usize = {english_at};");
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
