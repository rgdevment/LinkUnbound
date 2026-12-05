use serde::{Deserialize, Serialize};

/// `psl` would read the last two octets as label plus suffix: `192.168.1.50`
/// becomes `1.50`, which then matches other machines.
#[must_use]
pub fn is_address(host: &str) -> bool {
    host.starts_with('[') || host.parse::<std::net::IpAddr>().is_ok()
}

/// An ending shared by many owners, like `co.uk` or `github.io`: a site rule for it would cover
/// every site under it. Only listed suffixes count; an intranet name is nobody's suffix.
#[must_use]
pub fn is_public_suffix(host: &str) -> bool {
    let host = host.to_ascii_lowercase();
    !is_address(&host)
        && psl::suffix(host.as_bytes())
            .is_some_and(|suffix| suffix.is_known() && suffix.as_bytes().len() == host.len())
}

/// Registrable domain; an unknown suffix keeps the host, which matches less rather than more.
#[must_use]
pub fn site_of(host: &str) -> String {
    if is_address(host) {
        return host.to_ascii_lowercase();
    }
    psl::domain_str(host).unwrap_or(host).to_ascii_lowercase()
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "snake_case")]
pub enum Scope {
    Any,
    Url(String),
    Host(String),
    Site(String),
    Prefix(String),
    Suffix(String),
    Contains(String),
    /// Every document of one type on this machine, by its extension: `pdf`.
    FileType(String),
}

/// A file type as a person writes it — `PDF`, `.pdf`, `*.pdf` — in the form a rule keeps it.
#[must_use]
pub fn file_type_named(said: &str) -> Option<String> {
    let bare = said.trim().trim_start_matches('*').trim_start_matches('.');
    let fits = (1..=16).contains(&bare.len()) && bare.chars().all(|c| c.is_ascii_alphanumeric());
    fits.then(|| bare.to_ascii_lowercase())
}

const PIECE: u64 = 1_000_000;

impl Scope {
    /// A document arrives with an empty host, which no host or site may claim: a hand-edited
    /// `site: ""` would otherwise answer for every file on the machine.
    #[must_use]
    pub fn matches(&self, url: &str, host: &str) -> bool {
        match self {
            Self::Any => true,
            Self::Url(u) => crate::url::same_address(url, u),
            Self::Prefix(p) => crate::url::starts_with_address(url, p),
            Self::Suffix(e) => crate::url::ends_with_address(url, e),
            Self::Contains(c) => crate::url::contains_address(url, c),
            Self::Host(h) => !host.is_empty() && host == h.trim_end_matches('.'),
            Self::Site(d) => {
                let d = d.trim_end_matches('.');
                !host.is_empty()
                    && (host == d || host.strip_suffix(d).is_some_and(|p| p.ends_with('.')))
            }
            Self::FileType(kind) => crate::url::local_file_type(url)
                .is_some_and(|got| file_type_named(kind).is_some_and(|kind| kind == got)),
        }
    }

    /// A longer piece of text wins whatever its kind; on a tie, starts with › ends with › contains.
    /// The origin bonus in `Rule` sits above every value this returns. A type never competes with
    /// a site or a host: those need a host, and a document has none.
    pub(crate) fn specificity(&self) -> u64 {
        match self {
            Self::Any => 0,
            Self::Site(d) | Self::FileType(d) => 1_000 + d.len() as u64,
            Self::Host(h) => 100_000 + h.len() as u64,
            Self::Prefix(p) => PIECE + 3 * p.len() as u64 + 2,
            Self::Suffix(e) => PIECE + 3 * e.len() as u64 + 1,
            Self::Contains(c) => PIECE + 3 * c.len() as u64,
            Self::Url(u) => 10_000_000 + u.len() as u64,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Scope, file_type_named, is_address, is_public_suffix, site_of};

    fn hit(scope: &Scope, url: &str, host: &str) -> bool {
        scope.matches(url, host)
    }

    #[test]
    fn any_matches_everything_even_a_document_without_a_host() {
        assert!(hit(&Scope::Any, "https://a.com/", "a.com"));
        assert!(hit(&Scope::Any, "file:///C:/docs/a.pdf", ""));
    }

    #[test]
    fn a_host_is_matched_whole_and_a_trailing_dot_is_ignored_on_the_rule() {
        let host = Scope::Host("example.com".to_owned());
        assert!(hit(&host, "https://example.com/", "example.com"));
        assert!(!hit(&host, "https://www.example.com/", "www.example.com"));
        assert!(!hit(&host, "https://badexample.com/", "badexample.com"));
        let dotted = Scope::Host("example.com.".to_owned());
        assert!(hit(&dotted, "https://example.com/", "example.com"));
    }

    #[test]
    fn a_site_takes_its_subdomains_but_not_a_name_that_merely_ends_alike() {
        let site = Scope::Site("example.com".to_owned());
        assert!(hit(&site, "https://example.com/", "example.com"));
        assert!(hit(&site, "https://a.b.example.com/", "a.b.example.com"));
        assert!(!hit(&site, "https://badexample.com/", "badexample.com"));
        assert!(!hit(
            &site,
            "https://example.com.evil.io/",
            "example.com.evil.io"
        ));
    }

    #[test]
    fn an_empty_host_is_claimed_by_no_host_and_no_site_even_when_the_rule_is_empty() {
        for scope in [Scope::Host(String::new()), Scope::Site(String::new())] {
            assert!(!hit(&scope, "file:///C:/a.pdf", ""));
            assert!(!hit(&scope, "https://a.com/", "a.com"));
        }
        assert!(!hit(&Scope::Site(".".to_owned()), "file:///a.pdf", ""));
    }

    #[test]
    fn a_file_type_matches_a_document_by_extension_whatever_its_case_and_never_a_site() {
        let pdf = Scope::FileType(".PDF".to_owned());
        assert!(hit(&pdf, "file:///C:/docs/a.pdf", ""));
        assert!(hit(&pdf, "file:///C:/docs/B.PDF", ""));
        assert!(!hit(&pdf, "file:///C:/docs/a.html", ""));
        assert!(!hit(&pdf, "https://example.com/a.pdf", "example.com"));
        assert!(!hit(
            &Scope::FileType("not a type".to_owned()),
            "file:///a.pdf",
            ""
        ));
    }

    #[test]
    fn a_file_type_is_what_a_person_wrote_in_the_form_a_rule_keeps() {
        assert_eq!(file_type_named("  *.Pdf ").as_deref(), Some("pdf"));
        assert_eq!(file_type_named("7z").as_deref(), Some("7z"));
        assert_eq!(
            file_type_named(&"a".repeat(16)).as_deref(),
            Some("a".repeat(16).as_str())
        );
        assert!(file_type_named(&"a".repeat(17)).is_none());
        assert!(file_type_named("").is_none());
        assert!(file_type_named("*.").is_none());
        assert!(file_type_named("tar.gz").is_none());
        assert!(file_type_named("pd f").is_none());
    }

    #[test]
    fn an_address_is_an_ip_or_a_bracketed_one_and_a_name_is_not() {
        assert!(is_address("192.168.1.50"));
        assert!(is_address("::1"));
        assert!(is_address("[::1]"));
        assert!(!is_address("example.com"));
        assert!(!is_address("localhost"));
        assert!(!is_address("1.2.3"));
        assert!(!is_address(""));
    }

    #[test]
    fn a_public_suffix_is_only_a_listed_one_in_any_case_and_never_an_address_or_an_intranet_name() {
        assert!(is_public_suffix("co.uk"));
        assert!(is_public_suffix("CO.UK"));
        assert!(is_public_suffix("github.io"));
        assert!(!is_public_suffix("example.co.uk"));
        assert!(!is_public_suffix("intranet"));
        assert!(!is_public_suffix("192.168.1.50"));
    }

    #[test]
    fn the_site_of_a_host_is_its_registrable_domain_and_an_address_stays_whole() {
        assert_eq!(site_of("Docs.Google.COM"), "google.com");
        assert_eq!(site_of("a.b.example.co.uk"), "example.co.uk");
        assert_eq!(site_of("192.168.1.50"), "192.168.1.50");
        assert_eq!(site_of("[::1]"), "[::1]");
        assert_eq!(site_of("intranet"), "intranet");
        assert_eq!(site_of("localhost"), "localhost");
    }

    #[test]
    fn a_longer_piece_beats_a_shorter_one_and_a_tie_goes_to_starts_with_then_ends_with_then_contains()
     {
        let prefix = Scope::Prefix("a.com/x".to_owned()).specificity();
        let suffix = Scope::Suffix("a.com/x".to_owned()).specificity();
        let contains = Scope::Contains("a.com/x".to_owned()).specificity();
        assert!(prefix > suffix && suffix > contains);
        assert!(Scope::Contains("a.com/xy".to_owned()).specificity() > prefix);
    }

    #[test]
    fn the_kinds_rank_any_then_type_or_site_then_host_then_pieces_then_the_whole_link() {
        let any = Scope::Any.specificity();
        let site = Scope::Site("a.com".to_owned()).specificity();
        let host = Scope::Host("a.com".to_owned()).specificity();
        let piece = Scope::Contains("a".to_owned()).specificity();
        let url = Scope::Url("https://a.com/".to_owned()).specificity();
        assert!(any < site && site < host && host < piece && piece < url);
        assert_eq!(
            Scope::FileType("pdf".to_owned()).specificity(),
            Scope::Site("pdf".to_owned()).specificity()
        );
        assert!(
            Scope::Site("longer-name.com".to_owned()).specificity()
                > Scope::Site("a.com".to_owned()).specificity()
        );
    }

    #[test]
    fn a_scope_is_written_with_its_kind_and_value_and_read_back() {
        let scope = Scope::Site("example.com".to_owned());
        let text = serde_json::to_string(&scope).expect("written");
        assert_eq!(text, r#"{"kind":"site","value":"example.com"}"#);
        assert_eq!(serde_json::from_str::<Scope>(&text).expect("read"), scope);
        assert_eq!(
            serde_json::to_string(&Scope::Any).expect("written"),
            r#"{"kind":"any"}"#
        );
        let file_type = serde_json::to_string(&Scope::FileType("pdf".to_owned())).expect("written");
        assert_eq!(file_type, r#"{"kind":"file_type","value":"pdf"}"#);
    }
}
