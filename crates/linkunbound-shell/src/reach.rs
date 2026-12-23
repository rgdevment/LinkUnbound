use linkunbound_core::{
    Scope, Strings, extension_of, first_folder_name_of, first_folder_of, is_public_suffix,
    local_file_parts, local_file_type, looks_unresolved, site_of,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reaches {
    Once,
    Url,
    Host,
    /// For a document on this machine, which has no site, every document of its type.
    Site,
    Prefix,
    Suffix,
    Contains,
    /// Every link from the app the click came from, whatever the address. What
    /// the user means by ticking it on a link that arrived from Slack.
    FromApp,
}

impl Reaches {
    #[must_use]
    pub fn scope(self, url: &str, host: &str) -> Option<Scope> {
        match self {
            Self::Once => None,
            Self::Url => Some(Scope::Url(url.to_owned())),
            Self::Host => Some(Scope::Host(host.to_owned())),
            Self::Site => Some(
                local_file_type(url).map_or_else(|| Scope::Site(site_of(host)), Scope::FileType),
            ),
            Self::Prefix => first_folder_of(url).map(Scope::Prefix),
            Self::Suffix => extension_of(url).map(Scope::Suffix),
            Self::Contains => first_folder_name_of(url).map(Scope::Contains),
            Self::FromApp => Some(Scope::Any),
        }
    }

    /// Only this reach binds the rule to where the click came from; the others
    /// answer the same whatever app produced the link.
    #[must_use]
    pub const fn binds_to_the_source(self) -> bool {
        matches!(self, Self::FromApp)
    }

    #[must_use]
    pub fn at(index: i32) -> Self {
        match index {
            1 => Self::Url,
            2 => Self::Host,
            3 => Self::Site,
            4 => Self::Prefix,
            5 => Self::Suffix,
            6 => Self::Contains,
            7 => Self::FromApp,
            _ => Self::Once,
        }
    }
}

/// A wrapper left unwrapped must not be remembered: the rule would key off
/// Microsoft's redirector and answer for every link it ever carries.
///
/// Each reach comes with the short word the menu lists and the whole sentence the pill says
/// once it is chosen: «Todo el sitio» in a list reads as an option, «Recordar todo el sitio» on
/// its own says what the click is about to do.
#[must_use]
pub fn reaches(
    words: &Strings,
    url: &str,
    host: &str,
    site: &str,
    source: Option<&str>,
) -> Vec<Said> {
    let wrapped = looks_unresolved(url) || local_file_parts(url).is_some();
    let mut offered = vec![
        Said::new(words.reach_once, words.reach_once, false, false),
        Said::new(words.reach_url, words.remember_url, true, wrapped),
        Said::new(
            words.reach_subdomain,
            words.remember_subdomain,
            true,
            wrapped || host.is_empty() || (host == site && !is_public_suffix(site)),
        ),
        match local_file_type(url) {
            Some(kind) => Said {
                label: words.reach_file_type(&kind),
                full: words.remember_file_type(&kind),
                keeps: true,
                dead: false,
            },
            None => Said::new(
                words.reach_site,
                words.remember_site,
                true,
                wrapped || is_public_suffix(site),
            ),
        },
        prefix_said(words, url, wrapped),
        piece_said(
            extension_of(url).filter(|_| !wrapped),
            |e| words.reach_suffix(e),
            |e| words.remember_suffix(e),
        ),
        piece_said(
            first_folder_name_of(url).filter(|_| !wrapped),
            |p| words.reach_contains(p),
            |p| words.remember_contains(p),
        ),
    ];
    // Left out rather than greyed when there is no origin: a dead label would cost the live
    // ones their space.
    if let Some(source) = source {
        offered.push(Said {
            label: words.reach_from_app(source),
            full: words.remember_from_app(source),
            keeps: true,
            dead: false,
        });
    }
    offered
}

fn prefix_said(words: &Strings, url: &str, wrapped: bool) -> Said {
    let folder = first_folder_of(url).filter(|_| !wrapped);
    let shown = folder
        .as_deref()
        .map_or("", |f| f.split_once("://").map_or(f, |(_, rest)| rest));
    Said {
        label: words.reach_prefix(shown),
        full: words.remember_prefix(shown),
        keeps: true,
        dead: folder.is_none(),
    }
}

fn piece_said(
    piece: Option<String>,
    label: impl Fn(&str) -> String,
    full: impl Fn(&str) -> String,
) -> Said {
    let shown = piece.as_deref().unwrap_or_default();
    Said {
        label: label(shown),
        full: full(shown),
        keeps: true,
        dead: piece.is_none(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Said {
    pub label: String,
    pub full: String,
    pub keeps: bool,
    pub dead: bool,
}

impl Said {
    fn new(label: &str, full: &str, keeps: bool, dead: bool) -> Self {
        Self {
            label: label.to_owned(),
            full: full.to_owned(),
            keeps,
            dead,
        }
    }
}

/// The four the track shows, in its order; the text reaches and the app's go behind «More».
pub const IN_THE_ROW: [i32; 4] = [0, 3, 1, 2];

#[must_use]
pub fn in_the_row(index: i32) -> bool {
    IN_THE_ROW.contains(&index)
}

/// Where the keys land next, in the order the track and then its menu draw the reaches, stepping
/// over the ones that are dead for this link: only the pointer was kept off them, and a rule
/// written on one covered every site the wrapper serves. Stays put when nothing live lies that way.
#[must_use]
pub fn next_live(dead: &[bool], from: i32, delta: i32) -> i32 {
    let behind = (0..).take(dead.len()).filter(|&at| !in_the_row(at));
    let live: Vec<i32> = IN_THE_ROW
        .into_iter()
        .chain(behind)
        .filter(|&at| at == from || is_live(dead, at))
        .collect();
    live.iter()
        .position(|&at| at == from)
        .and_then(|at| i32::try_from(at).ok())
        .and_then(|at| usize::try_from(at + delta).ok())
        .and_then(|at| live.get(at))
        .copied()
        .unwrap_or(from)
}

fn is_live(dead: &[bool], at: i32) -> bool {
    usize::try_from(at)
        .ok()
        .and_then(|at| dead.get(at))
        .is_some_and(|dead| !dead)
}
