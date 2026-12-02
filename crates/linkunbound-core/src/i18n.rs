use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::Deserialize;

use crate::browser::LaunchRefused;
use crate::launch::LaunchError;
use crate::prefs::Locale;

include!(concat!(env!("OUT_DIR"), "/strings.rs"));

const REFERENCE: &str = "en";

type Table = BTreeMap<String, String>;

#[derive(Deserialize)]
struct File {
    shell: Table,
}

static TABLES: LazyLock<BTreeMap<&'static str, Table>> = LazyLock::new(|| {
    BUNDLED
        .iter()
        .map(|(code, json)| {
            let shell =
                serde_json::from_str::<File>(json).map_or_else(|_| Table::new(), |f| f.shell);
            (*code, shell)
        })
        .collect()
});

static CATALOGUES: LazyLock<BTreeMap<&'static str, Strings>> = LazyLock::new(|| {
    let english = TABLES.get(REFERENCE);
    TABLES
        .iter()
        .map(|(code, table)| (*code, Strings::from_tables(table, english)))
        .collect()
});

/// One pass, so a value that itself holds `{{name}}` is never filled again.
fn fill(template: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        let after = &rest[start + 2..];
        let Some(end) = after.find("}}") else { break };
        out.push_str(&rest[..start]);
        let name = after[..end].trim();
        match values.iter().find(|(n, _)| *n == name) {
            Some((_, value)) => out.push_str(value),
            None => out.push_str(&rest[start..start + 2 + end + 2]),
        }
        rest = &after[end + 2..];
    }
    out.push_str(rest);
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
}

impl Language {
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Spanish => "es",
            Self::English => "en",
        }
    }

    #[must_use]
    pub fn strings(self) -> Strings {
        CATALOGUES
            .get(self.code())
            .or_else(|| CATALOGUES.get(REFERENCE))
            .copied()
            .unwrap_or_else(|| Strings::looked_up(|key| key))
    }

    #[must_use]
    pub fn of_tag(tag: Option<&str>) -> Self {
        match tag {
            Some(tag) if tag.to_ascii_lowercase().starts_with("es") => Self::Spanish,
            _ => Self::English,
        }
    }

    #[must_use]
    pub fn chosen(locale: Locale) -> Self {
        match locale {
            Locale::Spanish => Self::Spanish,
            Locale::English => Self::English,
            Locale::System => Self::of_tag(sys_locale::get_locale().as_deref()),
        }
    }
}

impl Strings {
    /// English holds every key, so a missing one only shows its name if English lost it too.
    fn from_tables(table: &'static Table, english: Option<&'static Table>) -> Self {
        Self::looked_up(|key| {
            table
                .get(key)
                .or_else(|| english?.get(key))
                .map_or(key, String::as_str)
        })
    }

    /// The `Display` of these stays English for the log; the picker cannot.
    #[must_use]
    pub fn on_failure(&self, failure: &LaunchError) -> String {
        match failure {
            LaunchError::UnknownBrowser(_) => self.fail_unknown_browser.to_owned(),
            LaunchError::Refused(LaunchRefused::ProfileGone(profile)) => {
                self.fail_profile_gone(profile)
            }
            LaunchError::Refused(LaunchRefused::PrivateImpossible) => {
                self.fail_private_impossible.to_owned()
            }
            LaunchError::Spawn(_) => self.fail_spawn.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Language, Strings, Table, fill};
    use crate::browser::LaunchRefused;
    use crate::launch::LaunchError;
    use crate::prefs::Locale;

    fn spanish() -> Strings {
        Language::Spanish.strings()
    }

    fn english() -> Strings {
        Language::English.strings()
    }

    #[test]
    fn an_explicit_choice_is_obeyed_and_the_rest_is_asked_of_the_system() {
        assert_eq!(Language::chosen(Locale::Spanish), Language::Spanish);
        assert_eq!(Language::chosen(Locale::English), Language::English);
    }

    #[test]
    fn only_a_spanish_system_gets_spanish() {
        assert_eq!(Language::of_tag(Some("es-CL")), Language::Spanish);
        assert_eq!(Language::of_tag(Some("es")), Language::Spanish);
        assert_eq!(Language::of_tag(Some("en-US")), Language::English);
        assert_eq!(Language::of_tag(Some("pt-BR")), Language::English);
        assert_eq!(Language::of_tag(None), Language::English);
    }

    #[test]
    fn each_language_reads_its_own_file() {
        assert_eq!(spanish().tray_quit, "Salir");
        assert_eq!(english().tray_quit, "Exit");
    }

    #[test]
    fn a_key_missing_in_a_language_falls_back_to_english_alone() {
        let english: &'static Table = Box::leak(Box::new(
            english()
                .pairs()
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
        ));
        let partial: &'static Table = Box::leak(Box::new(Table::from([(
            "tray_quit".to_owned(),
            "Sair".to_owned(),
        )])));
        let words = Strings::from_tables(partial, Some(english));
        assert_eq!(words.tray_quit, "Sair");
        assert_eq!(words.tray_settings, "Settings");
    }

    /// Words that are the same in both languages, and would read as an
    /// oversight rather than as a translation.
    const SHARED: [&str; 2] = ["picker_private", "tray_settings"];

    /// A string left as the Spanish one ships green otherwise: it is not blank,
    /// it keeps its placeholders, and no test compares the two languages.
    #[test]
    fn an_english_string_is_not_just_the_spanish_one() {
        for ((key, spanish), (_, english)) in spanish().pairs().into_iter().zip(english().pairs()) {
            if SHARED.contains(&key) {
                continue;
            }
            assert_ne!(
                spanish, english,
                "{key} reads the same in both languages: untranslated, or a shared word to list"
            );
        }
    }

    /// The reaches sit side by side in one row, so a pair swapped in one
    /// language alone points the user at the wrong scope without looking odd.
    #[test]
    fn each_reach_says_the_same_thing_in_both_languages() {
        let (es, en) = (spanish(), english());
        for (spanish, english, widening) in [
            (es.reach_url, en.reach_url, "url"),
            (es.reach_subdomain, en.reach_subdomain, "subdomain"),
            (es.reach_site, en.reach_site, "site"),
        ] {
            let es = spanish.to_lowercase();
            let en = english.to_lowercase();
            let agreed = match widening {
                "url" => es.contains("url") && en.contains("url"),
                "subdomain" => es.contains("subdominio") && en.contains("subdomain"),
                _ => es.contains("sitio") && en.contains("site"),
            };
            assert!(
                agreed,
                "the {widening} reach disagrees: {spanish} / {english}"
            );
        }
    }

    #[test]
    fn a_failure_is_reported_in_the_users_language_and_keeps_the_detail() {
        let gone = LaunchError::Refused(LaunchRefused::ProfileGone("Trabajo".to_owned()));
        assert_eq!(
            spanish().on_failure(&gone),
            "El perfil Trabajo ya no existe"
        );
        assert_eq!(
            english().on_failure(&gone),
            "The profile Trabajo is no longer there"
        );
    }

    #[test]
    fn filling_a_template_puts_each_value_where_its_name_was() {
        assert_eq!(spanish().notice_opened("Chrome"), "Abierto en Chrome");
        assert_eq!(
            english().notice_by_rule("github.com"),
            "A rule decided for github.com"
        );
        assert_eq!(
            fill("{{b}} then {{ a }}", &[("a", "1"), ("b", "2")]),
            "2 then 1"
        );
    }

    #[test]
    fn a_value_is_never_filled_twice_and_an_unknown_name_stays() {
        assert_eq!(
            fill("the link {{url}} {{other}}", &[("url", "x?q={{url}}")]),
            "the link x?q={{url}} {{other}}"
        );
        assert_eq!(fill("open {{url", &[("url", "x")]), "open {{url");
    }
}
