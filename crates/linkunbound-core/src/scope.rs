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
