use crate::browser::LaunchRefused;
use crate::launch::LaunchError;
use crate::prefs::Locale;

/// One file of `locales/`, read when this was built: its words already hold English's wherever
/// it says nothing, so nothing is parsed or looked up while the app runs.
struct Bundled {
    code: &'static str,
    /// The code as a tag is compared: lower case, `_` as `-`.
    key: &'static str,
    name: &'static str,
    strings: Strings,
}

include!(concat!(env!("OUT_DIR"), "/strings.rs"));

const REFERENCE: &str = "en";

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

/// A language is a file in `locales/`, embedded when this was built; adding one needs no code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Language(&'static str);

impl Language {
    /// The reference: the build refuses to go on without its file. Not public, so no code
    /// branches on a language; what differs between them lives in their files.
    const ENGLISH: Self = Self(REFERENCE);

    #[must_use]
    pub const fn code(self) -> &'static str {
        self.0
    }

    /// What the language calls itself, from its file's `meta.name`.
    #[must_use]
    pub fn name(self) -> &'static str {
        self.bundled().name
    }

    /// Every embedded language, ordered by its code the way a tag is compared.
    pub fn all() -> impl Iterator<Item = Self> {
        BUNDLED.iter().map(|b| Self(b.code))
    }

    /// The embedded language a code names, ignoring case and taking `_` for `-`.
    #[must_use]
    pub fn of_code(code: &str) -> Option<Self> {
        let wanted = normalised(code);
        BUNDLED
            .iter()
            .find(|b| b.key == wanted)
            .map(|b| Self(b.code))
    }

    #[must_use]
    pub fn strings(self) -> Strings {
        self.bundled().strings
    }

    /// A `Language` is only made from the table, so its entry is always there; English, which
    /// the build cannot do without, stands in otherwise.
    fn bundled(self) -> &'static Bundled {
        BUNDLED
            .iter()
            .find(|b| b.code == self.0)
            .unwrap_or(&BUNDLED[REFERENCE_AT])
    }

    /// The system's tag exactly, else its primary subtag, else English.
    #[must_use]
    pub fn of_tag(tag: Option<&str>) -> Self {
        let keys: Vec<&'static str> = BUNDLED.iter().map(|b| b.key).collect();
        tag.and_then(|tag| matching(&keys, tag))
            .and_then(|key| BUNDLED.iter().find(|b| b.key == key))
            .map_or(Self::ENGLISH, |b| Self(b.code))
    }

    /// A code whose file is gone is read as the system's choice.
    #[must_use]
    pub fn chosen(locale: &Locale) -> Self {
        match locale {
            Locale::Code(code) => Self::of_code(code).unwrap_or_else(Self::of_system),
            Locale::System => Self::of_system(),
        }
    }

    fn of_system() -> Self {
        Self::of_tag(sys_locale::get_locale().as_deref())
    }
}

fn normalised(code: &str) -> String {
    code.trim().to_ascii_lowercase().replace('_', "-")
}

/// `pt-PT` finds `pt-PT`, else `pt`, else the first `pt-*` by code. A POSIX tail such as
/// `.UTF-8` or `@euro` is not part of the language.
fn matching<'a>(codes: &[&'a str], tag: &str) -> Option<&'a str> {
    let tag = normalised(tag.split(['.', '@']).next().unwrap_or_default());
    if tag.is_empty() {
        return None;
    }
    if let Some(exact) = codes.iter().find(|c| normalised(c) == tag) {
        return Some(exact);
    }
    let primary = tag.split('-').next().unwrap_or_default();
    if let Some(bare) = codes.iter().find(|c| normalised(c) == primary) {
        return Some(bare);
    }
    let prefix = format!("{primary}-");
    codes
        .iter()
        .filter(|c| normalised(c).starts_with(&prefix))
        .min_by_key(|c| normalised(c))
        .copied()
}

impl Strings {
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
    use super::{Language, Strings, fill};
    use crate::browser::LaunchRefused;
    use crate::launch::LaunchError;
    use crate::prefs::Locale;

    fn spanish() -> Strings {
        Language::of_code("es").expect("es is embedded").strings()
    }

    fn english() -> Strings {
        Language::of_code("en").expect("en is embedded").strings()
    }

    #[test]
    fn an_explicit_choice_is_obeyed() {
        let code = |c: &str| Locale::Code(c.to_owned());
        assert_eq!(
            Language::chosen(&code("es")),
            Language::of_code("es").expect("es is embedded")
        );
        assert_eq!(
            Language::chosen(&code("en")),
            Language::of_code("en").expect("en is embedded")
        );
        assert_eq!(
            Language::chosen(&code("ES")),
            Language::of_code("es").expect("es is embedded")
        );
    }

    #[test]
    fn a_code_whose_file_is_gone_follows_the_system() {
        assert_eq!(
            Language::chosen(&Locale::Code("xx-gone".to_owned())),
            Language::chosen(&Locale::System)
        );
    }

    #[test]
    fn every_file_in_the_folder_is_a_language() {
        let codes: Vec<&str> = Language::all().map(Language::code).collect();
        assert!(codes.contains(&"en") && codes.contains(&"es"), "{codes:?}");
        for code in codes {
            assert_eq!(Language::of_code(code).map(Language::code), Some(code));
        }
        assert_eq!(Language::of_code("xx-gone"), None);
    }

    #[test]
    fn a_system_tag_finds_its_language_exactly_then_by_its_primary_subtag() {
        let codes = [
            "en", "es", "pt", "pt-BR", "pt-PT", "zh-Hant", "zh-Hans", "sr-Latn",
        ];
        for (tag, wanted) in [
            ("pt-BR", Some("pt-BR")),
            ("pt-AO", Some("pt")),
            ("es-CL", Some("es")),
            ("es", Some("es")),
            ("PT-br", Some("pt-BR")),
            ("pt_BR", Some("pt-BR")),
            ("pt_BR.UTF-8", Some("pt-BR")),
            ("en_US@euro", Some("en")),
            ("zh-HK", Some("zh-Hans")),
            ("ZH_hant", Some("zh-Hant")),
            ("sr", Some("sr-Latn")),
            ("fr-FR", None),
            ("", None),
        ] {
            assert_eq!(super::matching(&codes, tag), wanted, "{tag}");
        }
        assert_eq!(
            super::matching(&["en", "pt-PT", "pt-BR"], "pt-AO"),
            Some("pt-BR"),
            "the first pt-* by code, whatever order they come in"
        );
    }

    #[test]
    fn a_system_nobody_translated_for_gets_english() {
        assert_eq!(
            Language::of_tag(Some("es-CL")),
            Language::of_code("es").expect("es is embedded")
        );
        assert_eq!(
            Language::of_tag(Some("en-US")),
            Language::of_code("en").expect("en is embedded")
        );
        assert_eq!(
            Language::of_tag(Some("tlh-KX")),
            Language::of_code("en").expect("en is embedded")
        );
        assert_eq!(
            Language::of_tag(Some("")),
            Language::of_code("en").expect("en is embedded")
        );
        assert_eq!(
            Language::of_tag(None),
            Language::of_code("en").expect("en is embedded")
        );
    }

    #[test]
    fn each_language_reads_its_own_file() {
        assert_eq!(spanish().tray_quit, "Salir");
        assert_eq!(english().tray_quit, "Exit");
    }

    #[test]
    fn each_language_is_named_as_its_file_says() {
        assert_eq!(Language::of_code("es").map(Language::name), Some("Español"));
        assert_eq!(Language::of_code("en").map(Language::name), Some("English"));
    }

    // These name the 1.x line, which was only ever LinkUnbound and still shows under that name in
    // the system's list of installed apps: a tabear 1.x never existed.
    const THE_1X_LINE: [&str; 3] = [
        "installer_legacy_found",
        "installer_legacy_removing",
        "installer_legacy_kept",
    ];

    #[test]
    fn no_text_a_person_reads_says_the_old_name() {
        for language in Language::all() {
            for (key, text) in language.strings().pairs() {
                if THE_1X_LINE.contains(&key) {
                    continue;
                }
                assert!(
                    !text.to_lowercase().contains("linkunbound"),
                    "{} {key} still says the old name",
                    language.code()
                );
            }
        }
    }

    /// Words that are the same in both languages, and would read as an
    /// oversight rather than as a translation.
    const SHARED: [&str; 4] = [
        "picker_private",
        "tray_settings",
        "report_no",
        // The Store accepts only a name reserved in Partner Center, and only the English one is.
        "package_display_name",
    ];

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

    #[test]
    fn every_failure_has_its_own_words_in_both_languages() {
        let unknown = LaunchError::UnknownBrowser("x".to_owned());
        let private = LaunchError::Refused(LaunchRefused::PrivateImpossible);
        let spawn = LaunchError::Spawn(std::io::Error::from(std::io::ErrorKind::NotFound));
        for words in [spanish(), english()] {
            let all = [
                words.on_failure(&unknown),
                words.on_failure(&private),
                words.on_failure(&spawn),
            ];
            assert!(all.iter().all(|line| !line.is_empty()));
            assert_eq!(all[0], words.fail_unknown_browser);
            assert_eq!(all[1], words.fail_private_impossible);
            assert_eq!(all[2], words.fail_spawn);
            assert_ne!(all[0], all[1]);
            assert_ne!(all[1], all[2]);
        }
    }
}
