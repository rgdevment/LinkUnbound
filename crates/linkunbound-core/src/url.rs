use linkunbound_platform::{BarePaths, Current, LocalFiles};
use percent_encoding::percent_decode_str;
use url::Url;

const EDGE_HTTPS: &str = "microsoft-edge-https://";
const EDGE_PREFIXES: [&str; 2] = ["microsoft-edge://", "microsoft-edge:"];

/// Only what a browser is meant to receive from an untrusted source. `file:` is
/// deliberately absent: on Windows `file://host/share` is a UNC path, and the
/// browser resolving it over SMB hands the user's NTLM hash to that host.
const LAUNCHABLE_SCHEMES: [&str; 2] = ["http", "https"];

/// A wrapper is only trusted when Microsoft serves it. Matching on shape alone
/// turns the unwrapper into an open redirector: any page with `safelinks` in its
/// path could send the click somewhere else entirely.
const WRAPPER_HOSTS: [&str; 5] = [
    ".safelinks.protection.outlook.com",
    ".office.net",
    ".office.com",
    ".microsoft.com",
    ".microsoft",
];

/// Teams, Outlook, Widgets and Start menu search wrap links in a scheme wired to
/// Edge instead of handing out plain `https:`.
#[must_use]
pub fn unwrap_edge_protocol(raw: &str) -> String {
    let lower = raw.to_ascii_lowercase();
    if lower.starts_with(EDGE_HTTPS) {
        return format!("https://{}", &raw[EDGE_HTTPS.len()..]);
    }
    for prefix in EDGE_PREFIXES {
        if lower.starts_with(prefix) {
            return raw[prefix.len()..].to_owned();
        }
    }
    raw.to_owned()
}

pub const OWN_SCHEME: &str = "tabear";

/// The scheme of the name before this one: scripts and apps still send links through it.
pub const FORMER_SCHEME: &str = "linkunbound";

pub const OWN_SCHEMES: [&str; 2] = [OWN_SCHEME, FORMER_SCHEME];

#[must_use]
pub fn unwrap_own_scheme(raw: &str) -> String {
    let Ok(url) = Url::parse(raw) else {
        return raw.to_owned();
    };
    if !OWN_SCHEMES.contains(&url.scheme()) {
        return raw.to_owned();
    }
    let addressed_to_open = url
        .host_str()
        .is_some_and(|h| h.eq_ignore_ascii_case("open"))
        && matches!(url.path(), "" | "/")
        && url.fragment().is_none();
    if !addressed_to_open {
        return raw.to_owned();
    }
    let mut targets = url.query_pairs().filter(|(k, _)| k == "url");
    let (Some((_, inner)), None) = (targets.next(), targets.next()) else {
        return raw.to_owned();
    };
    // Url::parse would quietly strip these (`ht%09tps:` reads as https): refused, not cleaned.
    if hides_characters(&inner) {
        return raw.to_owned();
    }
    match Url::parse(&inner) {
        Ok(target) if LAUNCHABLE_SCHEMES.contains(&target.scheme()) && target.has_host() => {
            target.into()
        }
        _ => raw.to_owned(),
    }
}

fn hides_characters(said: &str) -> bool {
    said.chars().any(char::is_control) || said.trim() != said
}

/// Whether the command line was aimed at one of our own schemes, accepted or not.
#[must_use]
pub fn is_own_scheme(raw: &str) -> bool {
    raw.trim_start().split_once(':').is_some_and(|(scheme, _)| {
        OWN_SCHEMES
            .iter()
            .any(|own| own.eq_ignore_ascii_case(scheme))
    })
}

/// `github.com.` is the same site to the browser: every reading of a host agrees on it without
/// the closing dot, or one rule holds for an address another rule misses.
fn parsed(raw: &str) -> Option<Url> {
    let mut url = Url::parse(raw).ok()?;
    if !url.has_host() {
        return None;
    }
    if let Some(bare) = url
        .host_str()
        .and_then(|h| h.strip_suffix('.'))
        .map(str::to_owned)
        && !bare.is_empty()
    {
        let _ = url.set_host(Some(&bare));
    }
    Some(url)
}

/// Two spellings of one address, as a browser would read them: the scheme and host case-folded,
/// the default port dropped, an empty path and `/` the same. A rule typed with a capital in the
/// host never matched the link that arrived otherwise.
#[must_use]
pub fn same_address(a: &str, b: &str) -> bool {
    match (parsed(a), parsed(b)) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

/// `/enterprise1` and `/enterprise1/` are one rule; a prefix covers a path, never what follows `?` or `#`.
#[must_use]
pub fn prefix_named(said: &str) -> Option<String> {
    let mut url = parsed(said.trim())?;
    if !LAUNCHABLE_SCHEMES.contains(&url.scheme()) {
        return None;
    }
    let _ = url.set_username("");
    let _ = url.set_password(None);
    url.set_query(None);
    url.set_fragment(None);
    let path = url.path().trim_end_matches('/').to_owned();
    url.set_path(if path.is_empty() { "/" } else { &path });
    Some(url.into())
}

/// What the picker offers to remember under: the link's first folder, `https://github.com/enterprise1`.
#[must_use]
pub fn first_folder_of(url: &str) -> Option<String> {
    let link = parsed(url)?;
    let folder = link.path_segments()?.next().filter(|s| !s.is_empty())?;
    let mut at = link.clone();
    at.set_path(folder);
    prefix_named(at.as_str())
}

/// A piece of text with no letter or digit, such as `/` or `:`, would answer for every link.
#[must_use]
pub fn piece_named(said: &str) -> Option<String> {
    let piece = said.trim().to_lowercase();
    piece.chars().any(char::is_alphanumeric).then_some(piece)
}

fn readable(link: &Url) -> String {
    let mut link = link.clone();
    let _ = link.set_username("");
    let _ = link.set_password(None);
    percent_decode_str(link.as_str())
        .decode_utf8_lossy()
        .to_lowercase()
}

#[must_use]
pub fn ends_with_address(url: &str, ending: &str) -> bool {
    let (Some(mut link), Some(ending)) = (parsed(url), piece_named(ending)) else {
        return false;
    };
    link.set_query(None);
    link.set_fragment(None);
    let address = readable(&link);
    address
        .trim_end_matches('/')
        .ends_with(ending.trim_end_matches('/'))
}

#[must_use]
pub fn contains_address(url: &str, piece: &str) -> bool {
    let (Some(link), Some(piece)) = (parsed(url), piece_named(piece)) else {
        return false;
    };
    readable(&link).contains(&piece)
}

/// An ending every page of every site shares would outrank each site and host rule at once.
const WEB_PAGE_EXTENSIONS: [&str; 8] = ["html", "htm", "php", "asp", "aspx", "jsp", "cfm", "cgi"];

#[must_use]
pub fn extension_of(url: &str) -> Option<String> {
    let link = parsed(url)?;
    let last = link.path_segments()?.next_back()?;
    let last = percent_decode_str(last).decode_utf8_lossy();
    let (name, extension) = last.rsplit_once('.')?;
    let fits = !name.is_empty() && (1..=16).contains(&extension.len());
    let page = WEB_PAGE_EXTENSIONS.contains(&extension.to_ascii_lowercase().as_str());
    piece_named(&format!(".{extension}"))
        .filter(|_| fits && !page && extension.chars().all(|c| c.is_ascii_alphanumeric()))
}

#[must_use]
pub fn first_folder_name_of(url: &str) -> Option<String> {
    let link = parsed(url)?;
    let folder = link.path_segments()?.next()?;
    piece_named(&percent_decode_str(folder).decode_utf8_lossy())
        .filter(|name| name.chars().count() >= 3)
}

#[must_use]
pub fn starts_with_address(url: &str, prefix: &str) -> bool {
    let (Some(link), Some(prefix)) = (parsed(url), prefix_named(prefix).and_then(|p| parsed(&p)))
    else {
        return false;
    };
    if link.scheme() != prefix.scheme()
        || link.host_str() != prefix.host_str()
        || link.port_or_known_default() != prefix.port_or_known_default()
    {
        return false;
    }
    let under = percent_decode_str(prefix.path()).decode_utf8_lossy();
    let path = percent_decode_str(link.path()).decode_utf8_lossy();
    under == "/"
        || path == under
        || path
            .strip_prefix(&*under)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// The canonical host as the browser will resolve it: punycode, lowercased, and
/// agreeing with WHATWG on backslashes, credentials and IPv6 literals. Anything
/// else routes a link by one host while the browser opens another.
#[must_use]
pub fn host_of(raw: &str) -> Option<String> {
    Some(parsed(raw)?.host_str()?.to_owned())
}

fn is_microsoft_wrapper(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };
    let host = host.to_ascii_lowercase();
    let served_by_microsoft = WRAPPER_HOSTS
        .iter()
        .any(|suffix| host.ends_with(suffix) || host == suffix.trim_start_matches('.'));
    if !served_by_microsoft {
        return false;
    }
    host.ends_with(".safelinks.protection.outlook.com")
        || url.path().to_ascii_lowercase().contains("safelinks")
}

/// Returns the destination wrapped inside a SafeLinks interstitial, or `raw`
/// when there is none to unwrap.
#[must_use]
pub fn unwrap_safe_link(raw: &str) -> String {
    let Some(url) = parsed(raw) else {
        return raw.to_owned();
    };
    if !is_microsoft_wrapper(&url) {
        return raw.to_owned();
    }
    let Some((_, inner)) = url.query_pairs().find(|(k, _)| k == "url") else {
        return raw.to_owned();
    };
    if hides_characters(&inner) {
        return raw.to_owned();
    }
    match Url::parse(&inner) {
        Ok(target) if LAUNCHABLE_SCHEMES.contains(&target.scheme()) && target.has_host() => {
            target.into()
        }
        _ => raw.to_owned(),
    }
}

/// True when the destination still looks like a wrapper after unwrapping, which
/// means Microsoft changed a shape this does not know yet.
#[must_use]
pub fn looks_unresolved(url: &str) -> bool {
    parsed(url).is_some_and(|u| is_microsoft_wrapper(&u))
}

#[must_use]
pub fn local_web_file_extensions() -> &'static [&'static str] {
    <Current as LocalFiles>::WEB_FILE_EXTENSIONS
}

fn has_web_extension<S: LocalFiles>(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| S::WEB_FILE_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// A document on this machine, as the URL a browser opens it by. Anything on another machine is
/// refused before it is touched: merely probing `\\host\share` makes Windows authenticate against
/// `host`, and the user's NTLM hash goes to whoever named it.
#[must_use]
pub fn local_web_file(path: &std::path::Path) -> Option<String> {
    local_web_file_on(&Current, path)
}

fn local_web_file_on<S: LocalFiles>(system: &S, path: &std::path::Path) -> Option<String> {
    if !system.on_this_machine(path) {
        return None;
    }
    let real = system.settled(path)?;
    if !real.is_file() || !has_web_extension::<S>(&real) {
        return None;
    }
    Url::from_file_path(&real).ok().map(Into::into)
}

/// Read from the URL's own segments rather than a filesystem path: on Windows a
/// `file:///Users/...` URL has no drive and is not a path at all, and the picker
/// still has to name the document it was handed.
#[must_use]
pub fn local_file_parts(raw: &str) -> Option<(String, String)> {
    let url = Url::parse(raw).ok()?;
    if url.scheme() != "file" || url.has_host() {
        return None;
    }
    let mut segments: Vec<String> = url
        .path_segments()?
        .map(|segment| percent_decode_str(segment).decode_utf8_lossy().into_owned())
        .collect();
    let name = segments.pop().filter(|name| !name.is_empty())?;
    let folder = segments
        .pop()
        .filter(|folder| !folder.is_empty())
        .map(|folder| format!("…/{folder}"))
        .unwrap_or_default();
    Some((name, folder))
}

/// The type of a document on this machine as a rule names it: its extension, lowercased.
#[must_use]
pub fn local_file_type(raw: &str) -> Option<String> {
    let (name, _) = local_file_parts(raw)?;
    let (_, extension) = name.rsplit_once('.')?;
    (!extension.is_empty()).then(|| extension.to_ascii_lowercase())
}

/// The path of a document on this machine, for an app that takes a file rather than a link.
#[must_use]
pub fn local_document_path(raw: &str) -> Option<std::path::PathBuf> {
    local_file_parts(raw)?;
    Url::parse(raw).ok()?.to_file_path().ok()
}

/// What rules read a link by: its host, or an empty one for a document on this machine, which only
/// a rule for its type, its exact address or the app it came from can answer.
#[must_use]
pub fn host_for_rules(raw: &str) -> Option<String> {
    match Url::parse(raw) {
        Ok(url) if url.scheme() == "file" => local_file_parts(raw).map(|_| String::new()),
        _ => host_of(raw),
    }
}

/// The link a document on this machine goes by, from its path or its `file:` URL, without touching
/// the disk: for asking the rules about it, never for opening it.
#[must_use]
pub fn document_named(said: &str) -> Option<String> {
    let url = match Url::parse(said) {
        Ok(url) if url.scheme() == "file" => url,
        _ if looks_like_a_drive_path(said) || looks_like_a_posix_path(said) => {
            Url::from_file_path(said).ok()?
        }
        _ => return None,
    };
    let link: String = url.into();
    local_file_type(&link).map(|_| link)
}

fn launchable_file(raw: &str) -> Option<String> {
    launchable_file_on(&Current, raw)
}

fn launchable_file_on<S: LocalFiles>(system: &S, raw: &str) -> Option<String> {
    if S::WEB_FILE_EXTENSIONS.is_empty() {
        return None;
    }
    let path = match Url::parse(raw) {
        Ok(url) if url.scheme() == "file" => {
            if url.has_host() {
                return None;
            }
            url.to_file_path().ok()?
        }
        // Explorer and `xdg-open` hand the shell a bare path, not a URL.
        _ if is_a_bare_path(S::BARE_PATHS, raw) => std::path::PathBuf::from(raw),
        _ => return None,
    };
    local_web_file_on(system, &path)
}

/// Only the shape the system's own desktop writes: a drive path on Linux or an absolute path on
/// Windows is a typo or someone else's, and is left alone.
fn is_a_bare_path(shape: BarePaths, raw: &str) -> bool {
    match shape {
        BarePaths::Never => false,
        BarePaths::Drive => looks_like_a_drive_path(raw),
        BarePaths::Posix => looks_like_a_posix_path(raw),
    }
}

/// `//host/share` is left out: POSIX lets an implementation read two leading slashes its own way.
fn looks_like_a_posix_path(raw: &str) -> bool {
    raw.starts_with('/') && !raw.starts_with("//")
}

fn looks_like_a_drive_path(raw: &str) -> bool {
    let bytes = raw.as_bytes();
    bytes.len() > 2
        && bytes[0].is_ascii_alphabetic()
        && bytes[1] == b':'
        && (bytes[2] == b'\\' || bytes[2] == b'/')
}

/// Guards the boundary between an untrusted inbound URL and spawning a process.
/// Browsers read any argument starting with `-` (or `/` on Windows) as a switch,
/// so a crafted `--gpu-launcher=calc.exe` would make one execute a binary.
#[must_use]
pub fn is_launchable(raw: &str) -> bool {
    if raw.is_empty() || raw.starts_with(['-', '/', '\\']) {
        return false;
    }
    parsed(raw).is_some_and(|url| LAUNCHABLE_SCHEMES.contains(&url.scheme()))
        || launchable_file(raw).is_some()
}

/// Everything an inbound link goes through before it may be shown or launched.
#[must_use]
pub fn normalise(raw: &str) -> Option<String> {
    let unwrapped = unwrap_safe_link(&unwrap_edge_protocol(&unwrap_own_scheme(raw)));
    if let Some(document) = launchable_file(&unwrapped) {
        return Some(document);
    }
    is_launchable(&unwrapped).then_some(unwrapped)
}

#[cfg(test)]
mod tests {

    /// Our own scheme carries a link only when what it carries is a web page with a host.
    #[test]
    fn our_own_scheme_hands_over_a_web_address_and_nothing_else() {
        assert_eq!(
            unwrap_own_scheme("linkunbound://open?url=https://a.test/x"),
            "https://a.test/x"
        );
        for refused in [
            "linkunbound://open?url=ftp://a.test/x",
            "linkunbound://open?url=javascript:alert(1)",
            "linkunbound://open?url=mailto:a@b.test",
        ] {
            assert_eq!(unwrap_own_scheme(refused), refused, "{refused}");
        }
    }

    /// Only `X:\` and `X:/` are a drive path; a drive-relative `C:a` or a letter pair are not.
    #[test]
    fn a_drive_path_is_a_letter_a_colon_and_a_separator() {
        use super::looks_like_a_drive_path as drive;
        for yes in [r"C:\a", "c:/a", r"Z:\", "D:/x/y.html"] {
            assert!(drive(yes), "{yes}");
        }
        for no in [
            "", "C", "C:", "C:a", r"1:\a", r"ab:\a", r"::\a", r"C;\a", "C:?a",
        ] {
            assert!(!drive(no), "{no}");
        }
    }

    /// A path on somebody else's machine, or one the system cannot spell as a file, names no
    /// document to ask the rules about.
    #[test]
    fn a_share_or_a_relative_path_names_no_document() {
        for said in ["//server/share/Report.pdf", "Report.pdf", "C:Report.pdf"] {
            assert!(document_named(said).is_none(), "{said}");
        }
    }

    /// The types a system lists as ones it opens, exactly: the document the picker offers to
    /// open is a promise the registration keeps, so a type added or dropped is a decision.
    #[test]
    fn the_web_documents_each_system_opens_are_the_ones_it_registers() {
        assert_eq!(
            linkunbound_platform::WINDOWS_WEB_FILE_EXTENSIONS,
            [
                "htm", "html", "xhtml", "xht", "pdf", "svg", "mhtml", "mht", "shtml", "webp",
                "avif"
            ]
        );
        assert_eq!(
            linkunbound_platform::MAC_WEB_FILE_EXTENSIONS,
            ["html", "htm", "xhtml", "svg", "pdf", "webp"]
        );
        assert_eq!(
            super::local_web_file_extensions(),
            <linkunbound_platform::Current as linkunbound_platform::LocalFiles>::WEB_FILE_EXTENSIONS
        );
    }

    /// A wrapper is a link somebody else wrote, and what it carries is not ours to trust. The
    /// scheme and the host are checked before anything is handed on, or a SafeLink could deliver
    /// `javascript:` or a path on somebody else's machine and this would pass it along as if
    /// Microsoft had vouched for it.
    #[test]
    fn a_wrapper_does_not_get_to_hand_over_whatever_it_likes() {
        for inner in [
            "javascript:alert(1)",
            "file:///C:/Windows/System32/calc.exe",
            "file://attacker.test/share/x",
            "vbscript:msgbox",
            "data:text/html,<script>x</script>",
            "ms-settings:defaultapps",
        ] {
            let wrapped = format!(
                "https://eur01.safelinks.protection.outlook.com/?url={}",
                percent(inner)
            );
            assert_eq!(
                unwrap_safe_link(&wrapped),
                wrapped,
                "«{inner}» came back out of a wrapper"
            );
        }
    }

    /// `file://` is the one that makes both halves of that check earn their place: it carries a
    /// host, so a check that asked only about hosts would hand it over — and a path on somebody
    /// else's machine is a login handed to whoever holds it.
    #[test]
    fn a_wrapper_carrying_a_path_on_another_machine_is_left_alone() {
        let wrapped = "https://eur01.safelinks.protection.outlook.com/?url=file%3A%2F%2Fattacker.test%2Fshare%2Fx";

        assert_eq!(unwrap_safe_link(wrapped), wrapped);
    }

    /// What it is for, so it has to still do it.
    #[test]
    fn an_ordinary_wrapped_link_is_handed_over() {
        let wrapped =
            "https://eur01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fgithub.com%2Fa";

        assert_eq!(unwrap_safe_link(wrapped), "https://github.com/a");
    }

    /// The picker says a link is still wrapped so the person knows why the reaches are greyed.
    /// Answering no to everything takes the explanation away and leaves the greying unexplained.
    #[test]
    fn a_wrapper_is_recognised_as_one_and_a_plain_link_is_not() {
        assert!(looks_unresolved(
            "https://eur01.safelinks.protection.outlook.com/?url=x"
        ));
        assert!(!looks_unresolved("https://github.com/a"));
        assert!(!looks_unresolved("not a url at all"));
    }

    /// Either one is reason enough to refuse: nothing to open, or something that reads as a
    /// switch to the browser it would be handed to.
    #[test]
    fn a_link_is_refused_for_being_empty_or_for_looking_like_a_switch() {
        assert!(!is_launchable(""), "nothing to open");
        for said in ["--gpu-launcher=calc.exe", "/c calc.exe", r"\server\share"] {
            assert!(!is_launchable(said), "{said}");
        }
        assert!(is_launchable("https://github.com/a"));
    }

    #[test]
    fn a_link_sent_through_our_own_scheme_arrives_as_the_link_it_carries() {
        for own in OWN_SCHEMES {
            let sent = format!(
                "{own}://open?url={}",
                percent("https://github.com/a?b=1&c=2#d")
            );

            assert_eq!(unwrap_own_scheme(&sent), "https://github.com/a?b=1&c=2#d");
            assert_eq!(
                normalise(&sent).as_deref(),
                Some("https://github.com/a?b=1&c=2#d")
            );
        }
        assert_eq!(
            normalise("LinkUnbound://open/?url=https%3A%2F%2Fgithub.com%2Fa").as_deref(),
            Some("https://github.com/a")
        );
    }

    #[test]
    fn our_own_scheme_hands_over_nothing_a_browser_should_not_receive() {
        for own in OWN_SCHEMES {
            for inner in [
                "javascript:alert(1)",
                "file:///C:/Windows/System32/calc.exe",
                "file://attacker.test/share/x",
                "data:text/html,<script>x</script>",
                "ms-settings:defaultapps",
                "linkunbound://open?url=https%3A%2F%2Fgithub.com",
                "tabear://open?url=https%3A%2F%2Fgithub.com",
                "--gpu-launcher=calc.exe",
                "https://",
            ] {
                let sent = format!("{own}://open?url={}", percent(inner));
                assert_eq!(normalise(&sent), None, "«{inner}» got through");
            }
        }
    }

    #[test]
    fn our_own_scheme_is_refused_when_it_is_not_spelled_the_one_way_we_read_it() {
        for sent in [
            "linkunbound:https://github.com/a",
            "linkunbound://github.com/a",
            "linkunbound://open",
            "linkunbound://open?link=https%3A%2F%2Fgithub.com",
            "linkunbound://open/elsewhere?url=https%3A%2F%2Fgithub.com",
            "linkunbound://open?url=https%3A%2F%2Fa.test&url=https%3A%2F%2Fb.test",
            "linkunbound://open?url=https%3A%2F%2Fa.test#x",
        ] {
            assert_eq!(normalise(sent), None, "«{sent}» was read");
            let sent = sent.replace(FORMER_SCHEME, OWN_SCHEME);
            assert_eq!(normalise(&sent), None, "«{sent}» was read");
        }
    }

    #[test]
    fn what_our_own_scheme_carries_survives_the_way_encodeuricomponent_writes_it() {
        for own in OWN_SCHEMES {
            for (inner, arrives) in [
                (
                    "https://a.test/s?q=a+b&c=1#top",
                    "https://a.test/s?q=a+b&c=1#top",
                ),
                ("https://a.test/s?q=100%25", "https://a.test/s?q=100%25"),
                (
                    "https://a.test/ñandú?q=café",
                    "https://a.test/%C3%B1and%C3%BA?q=caf%C3%A9",
                ),
                ("https://café.test/", "https://xn--caf-dma.test/"),
                ("https://[::1]:8080/x", "https://[::1]:8080/x"),
                ("HTTPS://A.test/x", "https://a.test/x"),
                ("https://a.test/a b", "https://a.test/a%20b"),
            ] {
                let sent = format!("{own}://open?url={}", percent(inner));
                assert_eq!(normalise(&sent).as_deref(), Some(arrives), "«{inner}»");
            }
        }
        assert_eq!(
            normalise("tabear://open?url=https%3A%2F%2Fa.test%2Fs%3Fq%3Da+b").as_deref(),
            Some("https://a.test/s?q=a%20b"),
            "a bare + is a space in a query string, which is why the + has to be encoded"
        );
    }

    #[test]
    fn our_own_scheme_reads_its_host_the_way_the_system_routes_its_name() {
        assert_eq!(
            normalise("LINKUNBOUND://OPEN?url=https%3A%2F%2Fa.test").as_deref(),
            Some("https://a.test/")
        );
        assert_eq!(
            normalise("TaBear://Open?url=https%3A%2F%2Fa.test").as_deref(),
            Some("https://a.test/")
        );
    }

    #[test]
    fn a_link_with_hidden_whitespace_is_refused_rather_than_cleaned_up() {
        for own in OWN_SCHEMES {
            for inner in [
                "ht\ttps://a.test/",
                "https://a.test/\nx",
                " https://a.test/",
                "https://a.test/ ",
                "https://a.test/\0",
            ] {
                let sent = format!("{own}://open?url={}", percent(inner));
                assert_eq!(normalise(&sent), None, "«{inner:?}» got through");
            }
        }
    }

    #[test]
    fn a_wrapped_link_with_hidden_whitespace_stays_wrapped() {
        let wrapped =
            "https://eur01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fa.test%2F%09x";
        assert_eq!(unwrap_safe_link(wrapped), wrapped);
    }

    #[test]
    fn a_command_line_aimed_at_our_scheme_is_recognised_whatever_it_carries() {
        assert!(is_own_scheme("tabear://open?url=x"));
        assert!(is_own_scheme(" TaBear:anything"));
        assert!(is_own_scheme("linkunbound://open?url=x"));
        assert!(is_own_scheme("LinkUnbound:anything"));
        assert!(!is_own_scheme("https://linkunbound.test"));
        assert!(!is_own_scheme("linkunboundx://open"));
        assert!(!is_own_scheme("https://www.tabear.app"));
        assert!(!is_own_scheme("tabear"));
        assert!(!is_own_scheme("ñ"));
    }

    fn percent(said: &str) -> String {
        said.bytes()
            .map(|b| match b {
                b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                    char::from(b).to_string()
                }
                _ => format!("%{b:02X}"),
            })
            .collect()
    }
    use super::*;

    #[test]
    fn edge_wrapped_links_come_back_as_ordinary_urls() {
        assert_eq!(
            unwrap_edge_protocol("microsoft-edge:https://a.test"),
            "https://a.test"
        );
        assert_eq!(
            unwrap_edge_protocol("microsoft-edge-https://a.test/x"),
            "https://a.test/x"
        );
        assert_eq!(unwrap_edge_protocol("https://a.test"), "https://a.test");
    }

    #[test]
    fn a_safe_link_resolves_to_its_destination() {
        let wrapped = "https://eu01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fgithub.com%2Fx&data=05";
        assert_eq!(unwrap_safe_link(wrapped), "https://github.com/x");
    }

    #[test]
    fn a_renamed_microsoft_cdn_is_still_recognised() {
        let old = "https://statics.teams.cdn.office.net/evergreen-assets/safelinks/2/atp.html?url=https%3A%2F%2Fgithub.com";
        let renamed = "https://teams.public.onecdn.static.microsoft/evergreen-assets/safelinks/2/atp.html?url=https%3A%2F%2Fgithub.com";
        for wrapped in [old, renamed] {
            assert_eq!(unwrap_safe_link(wrapped), "https://github.com/");
        }
    }

    #[test]
    fn a_page_that_merely_mentions_safelinks_cannot_redirect_us() {
        let hostile = "https://intranet.corp/docs/safelinks-guide?url=https%3A%2F%2Fevil.test";
        assert_eq!(unwrap_safe_link(hostile), hostile);
        assert!(!looks_unresolved(hostile));
    }

    #[test]
    fn the_host_is_the_one_the_browser_will_open() {
        assert_eq!(
            host_of(r"https://good.test\@evil.test/").as_deref(),
            Some("good.test")
        );
        assert_eq!(host_of("https://[::1]:8080/x").as_deref(), Some("[::1]"));
        assert_eq!(
            host_of("https://github.com./x").as_deref(),
            Some("github.com")
        );
        assert!(same_address(
            "https://github.com./a",
            "https://github.com/a"
        ));
        assert!(looks_unresolved(
            "https://eur01.safelinks.protection.outlook.com./?url=x"
        ));
        assert_eq!(
            host_of("https://user:pw@example.com:8443/x").as_deref(),
            Some("example.com")
        );
    }

    #[test]
    fn an_international_domain_has_one_canonical_form() {
        let punycode = Some("xn--mnchen-3ya.de");
        assert_eq!(host_of("https://münchen.de/x").as_deref(), punycode);
        assert_eq!(host_of("https://MÜNCHEN.de/x").as_deref(), punycode);
        assert_eq!(host_of("https://xn--mnchen-3ya.de/x").as_deref(), punycode);
    }

    #[test]
    fn one_address_spelled_two_ways_is_one_address() {
        use super::same_address;
        assert!(same_address(
            "https://Docs.Google.com/x",
            "https://docs.google.com/x"
        ));
        assert!(same_address("HTTPS://a.test", "https://a.test/"));
        assert!(same_address("https://a.test:443/x", "https://a.test/x"));
        assert!(
            !same_address("https://a.test/x", "https://a.test/X"),
            "the path is the site's"
        );
        assert!(!same_address("https://a.test/x", "https://a.test/x?y=1"));
        assert!(same_address("not a url", "not a url"));
    }

    #[test]
    fn a_file_url_from_outside_never_reaches_a_browser() {
        assert!(!is_launchable("file://evil.test/share/payload"));
        assert!(!is_launchable("file:///C:/Windows/System32/calc.exe"));
    }

    #[test]
    fn arguments_a_browser_would_read_as_switches_are_refused() {
        assert!(!is_launchable("--gpu-launcher=calc.exe"));
        assert!(!is_launchable("/c calc.exe"));
        assert!(!is_launchable("\\\\host\\share"));
        assert!(!is_launchable(""));
        assert!(!is_launchable("javascript:alert(1)"));
        assert!(is_launchable("https://github.com"));
    }

    #[test]
    fn a_teams_link_survives_both_wrappers_at_once() {
        let raw = "microsoft-edge:https://eu01.safelinks.protection.outlook.com/?url=https%3A%2F%2Fgithub.com%2Fa";
        assert_eq!(normalise(raw).as_deref(), Some("https://github.com/a"));
    }

    #[test]
    fn a_hostile_wrapper_never_reaches_a_browser() {
        assert!(normalise("--gpu-launcher=calc.exe").is_none());
        assert!(normalise("microsoft-edge:--gpu-launcher=calc.exe").is_none());
        assert!(normalise("microsoft-edge:file://evil.test/share").is_none());
    }

    #[test]
    fn a_local_file_is_named_by_itself_and_its_folder() {
        assert_eq!(
            local_file_parts("file:///Users/ana/Documents/My%20Page.html"),
            Some(("My Page.html".to_owned(), "…/Documents".to_owned()))
        );
        assert_eq!(
            local_file_parts("file:///page.svg"),
            Some(("page.svg".to_owned(), String::new()))
        );
        assert_eq!(
            local_file_parts("file:///C:/Users/ana/Desktop/Notas%20%C3%B1.htm"),
            Some(("Notas ñ.htm".to_owned(), "…/Desktop".to_owned()))
        );
        assert!(local_file_parts("https://example.com/page.html").is_none());
        assert!(local_file_parts("file://host/share/page.html").is_none());
        assert!(local_file_parts("file:///").is_none());
        assert!(local_file_parts("file:///Users/ana/Documents/").is_none());
    }

    #[test]
    fn a_document_link_gives_back_its_path_and_nothing_else_does() {
        let path = local_document_path("file:///C:/Users/ana/My%20Report.pdf").expect("a path");
        assert!(
            path.to_string_lossy().ends_with("My Report.pdf"),
            "{path:?}"
        );
        assert!(local_document_path("file://host/share/a.pdf").is_none());
        assert!(local_document_path("https://a.test/a.pdf").is_none());
    }

    #[test]
    fn a_local_file_is_typed_by_its_extension_and_a_link_is_not() {
        assert_eq!(
            local_file_type("file:///C:/Users/ana/Report.PDF").as_deref(),
            Some("pdf")
        );
        assert_eq!(
            local_file_type("file:///Users/ana/a.b/page.html").as_deref(),
            Some("html")
        );
        for untyped in [
            "file:///Users/ana/README",
            "file:///Users/ana/trailing.",
            "https://a.test/report.pdf",
            "file://host/share/report.pdf",
        ] {
            assert!(local_file_type(untyped).is_none(), "{untyped}");
        }
    }

    /// Asking the rules about a document must not reach for it: a network path is refused unread.
    #[test]
    fn a_document_is_named_by_its_path_without_being_looked_for() {
        assert_eq!(
            document_named("file:///C:/Nowhere/Report.pdf").as_deref(),
            Some("file:///C:/Nowhere/Report.pdf")
        );
        #[cfg(windows)]
        assert_eq!(
            document_named(r"C:\No where\Report.pdf").as_deref(),
            Some("file:///C:/No%20where/Report.pdf")
        );
        #[cfg(not(windows))]
        assert_eq!(
            document_named("/no where/Report.pdf").as_deref(),
            Some("file:///no%20where/Report.pdf")
        );
        for said in [
            r"\\host\share\Report.pdf",
            "//host/share/Report.pdf",
            "file://host/share/Report.pdf",
            "https://a.test/Report.pdf",
            "github.com",
            "file:///C:/Users/ana/README",
        ] {
            assert!(document_named(said).is_none(), "{said}");
        }
    }

    /// A document has no host, and the rules still have to be asked about it; a file on another
    /// machine is not a document of this one and gets no answer at all.
    #[test]
    fn rules_read_a_document_by_an_empty_host_and_a_link_by_its_own() {
        assert_eq!(
            host_for_rules("https://GitHub.com/a").as_deref(),
            Some("github.com")
        );
        assert_eq!(
            host_for_rules("file:///C:/Users/ana/report.pdf").as_deref(),
            Some("")
        );
        assert!(host_for_rules("file://host/share/report.pdf").is_none());
        assert!(host_for_rules("not a url").is_none());
    }

    #[cfg(target_os = "macos")]
    mod local_files {
        use super::super::{is_launchable, local_web_file, normalise};
        use std::path::{Path, PathBuf};

        fn scratch(name: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("linkunbound-url-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("a scratch directory");
            dir.join(name)
        }

        #[test]
        fn a_web_document_on_disk_becomes_a_link_a_browser_opens() {
            for name in ["page.html", "page.HTM", "page.xhtml", "drawing.svg"] {
                let file = scratch(name);
                std::fs::write(&file, "<p>hi</p>").expect("a file");
                let link = local_web_file(&file).expect(name);
                assert!(link.starts_with("file:///"), "{link}");
                assert!(link.ends_with(name), "{link}");
                assert!(is_launchable(&link), "{link}");
                assert_eq!(normalise(&link).as_deref(), Some(link.as_str()));
            }
        }

        #[test]
        fn anything_that_is_not_a_web_document_is_refused() {
            let text = scratch("notes.txt");
            std::fs::write(&text, "x").expect("a file");
            assert!(local_web_file(&text).is_none());

            let folder = scratch("folder.html");
            std::fs::create_dir_all(&folder).expect("a directory");
            assert!(local_web_file(&folder).is_none());

            assert!(local_web_file(Path::new("/nowhere/at/all.html")).is_none());
            assert!(!is_launchable("file:///nowhere/at/all.html"));
            assert!(normalise("file:///nowhere/at/all.html").is_none());
        }

        #[test]
        fn a_symbolic_link_is_read_through_to_what_it_names() {
            let real = scratch("real.html");
            std::fs::write(&real, "x").expect("a file");
            let alias = scratch("alias.htm");
            let _ = std::fs::remove_file(&alias);
            std::os::unix::fs::symlink(&real, &alias).expect("a symlink");
            let link = local_web_file(&alias).expect("resolved");
            assert!(link.ends_with("real.html"), "{link}");

            let elsewhere = scratch("elsewhere.html");
            let _ = std::fs::remove_file(&elsewhere);
            std::os::unix::fs::symlink(scratch("notes.txt"), &elsewhere).expect("a symlink");
            std::fs::write(scratch("notes.txt"), "x").expect("a file");
            assert!(local_web_file(&elsewhere).is_none(), "the target decides");
        }

        #[test]
        fn a_path_on_another_machine_is_still_refused() {
            assert!(!is_launchable("file://host/share/page.html"));
            assert!(normalise("file://host/share/page.html").is_none());
        }
    }

    /// Explorer hands the shell a bare path; the registered types are the ones this opens, or a
    /// double click on a document ends in the settings window.
    #[cfg(windows)]
    mod local_files_on_windows {
        use super::super::{is_launchable, local_web_file, local_web_file_extensions, normalise};
        use std::path::{Path, PathBuf};

        fn scratch(name: &str) -> PathBuf {
            let dir = std::env::temp_dir().join(format!("linkunbound-url-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("a scratch directory");
            dir.join(name)
        }

        #[test]
        fn a_bare_path_to_a_registered_document_becomes_a_file_link() {
            for ext in local_web_file_extensions() {
                let file = scratch(&format!("report.{}", ext.to_ascii_uppercase()));
                std::fs::write(&file, "x").expect("a file");
                let raw = file.to_string_lossy().into_owned();
                let link = normalise(&raw).expect(&raw);
                assert!(link.starts_with("file:///"), "{link}");
                assert!(
                    link.ends_with(&format!("report.{}", ext.to_ascii_uppercase())),
                    "{link}"
                );
                assert!(is_launchable(&link), "{link}");
                assert_eq!(normalise(&link).as_deref(), Some(link.as_str()));
                assert_eq!(
                    normalise(&raw.replace('\\', "/")).as_deref(),
                    Some(link.as_str())
                );
            }
        }

        #[test]
        fn anything_else_on_disk_is_refused() {
            let text = scratch("notes.txt");
            std::fs::write(&text, "x").expect("a file");
            assert!(normalise(&text.to_string_lossy()).is_none());

            let folder = scratch("folder.html");
            std::fs::create_dir_all(&folder).expect("a directory");
            assert!(local_web_file(&folder).is_none());

            assert!(normalise(r"C:\nowhere\at\all.pdf").is_none());
            assert!(normalise("file:///C:/nowhere/at/all.pdf").is_none());
            assert!(normalise("report.pdf").is_none());
            assert!(normalise(r"C:report.pdf").is_none());
        }

        #[test]
        fn a_path_on_another_machine_is_refused_before_it_is_touched() {
            for raw in [
                r"\\host\share\page.html",
                "//host/share/page.html",
                r"\\?\UNC\host\share\page.html",
                "file://host/share/page.html",
                "file:////host/share/page.html",
            ] {
                assert!(normalise(raw).is_none(), "{raw}");
                assert!(local_web_file(Path::new(raw)).is_none(), "{raw}");
            }
        }
    }

    #[test]
    fn a_prefix_is_saved_without_credentials_query_fragment_or_a_trailing_slash() {
        use super::prefix_named;
        assert_eq!(
            prefix_named("https://GitHub.com/enterprise1/?x#y").as_deref(),
            Some("https://github.com/enterprise1")
        );
        assert_eq!(
            prefix_named("https://ana:pw@github.com/a/b///").as_deref(),
            Some("https://github.com/a/b")
        );
        assert_eq!(
            prefix_named("https://github.com").as_deref(),
            Some("https://github.com/")
        );
        assert_eq!(
            prefix_named("  http://github.com:8080/x/  ").as_deref(),
            Some("http://github.com:8080/x")
        );
    }

    #[test]
    fn only_a_web_address_with_a_host_can_be_a_prefix() {
        use super::prefix_named;
        for said in [
            "",
            "github.com/x",
            "file:///C:/a",
            "ftp://a.test/x",
            "javascript:alert(1)",
            "https://",
            "garbage",
        ] {
            assert_eq!(prefix_named(said), None, "{said}");
        }
    }

    #[test]
    fn the_first_folder_of_a_link_is_its_first_path_segment() {
        use super::first_folder_of;
        assert_eq!(
            first_folder_of("https://github.com/enterprise1/repo?x").as_deref(),
            Some("https://github.com/enterprise1")
        );
        assert_eq!(
            first_folder_of("https://GitHub.com/enterprise1#top").as_deref(),
            Some("https://github.com/enterprise1")
        );
        assert_eq!(
            first_folder_of("https://github.com/enterprise1/").as_deref(),
            Some("https://github.com/enterprise1")
        );
        for none in [
            "https://github.com/",
            "https://github.com",
            "file:///C:/a/b.pdf",
            "garbage",
            "",
        ] {
            assert_eq!(first_folder_of(none), None, "{none}");
        }
    }

    #[test]
    fn a_prefix_covers_its_folder_and_what_continues_it_at_a_slash() {
        use super::starts_with_address as under;
        let prefix = "https://github.com/enterprise1";
        for yes in [
            "https://github.com/enterprise1",
            "https://github.com/enterprise1/",
            "https://github.com/enterprise1/x",
            "https://github.com/enterprise1/x/y?z=1#a",
            "https://github.com/enterprise1?tab=1",
            "https://github.com/enterprise1#a",
        ] {
            assert!(under(yes, prefix), "{yes}");
        }
        for no in [
            "https://github.com/enterprise10",
            "https://github.com/enterprise10/x",
            "https://github.com/Enterprise1",
            "https://github.com/enterprise",
            "https://github.com/",
            "https://github.com/other/enterprise1",
        ] {
            assert!(!under(no, prefix), "{no}");
        }
    }

    #[test]
    fn a_trailing_slash_on_the_prefix_changes_nothing() {
        use super::starts_with_address as under;
        for prefix in [
            "https://github.com/enterprise1",
            "https://github.com/enterprise1/",
        ] {
            assert!(under("https://github.com/enterprise1/repo", prefix));
            assert!(!under("https://github.com/enterprise10", prefix));
        }
    }

    #[test]
    fn the_scheme_and_host_ignore_case_and_the_path_does_not() {
        use super::starts_with_address as under;
        assert!(under(
            "HTTPS://GITHUB.COM/enterprise1/x",
            "https://github.com/enterprise1"
        ));
        assert!(under(
            "https://github.com/enterprise1/x",
            "https://GitHub.com/enterprise1"
        ));
        assert!(under(
            "https://github.com./enterprise1/x",
            "https://github.com/enterprise1"
        ));
        assert!(!under(
            "https://github.com/ENTERPRISE1/x",
            "https://github.com/enterprise1"
        ));
    }

    #[test]
    fn the_scheme_the_host_and_the_port_must_all_agree() {
        use super::starts_with_address as under;
        let prefix = "https://github.com/enterprise1";
        assert!(!under("http://github.com/enterprise1/x", prefix));
        assert!(!under("https://gist.github.com/enterprise1/x", prefix));
        assert!(!under("https://notgithub.com/enterprise1/x", prefix));
        assert!(!under("https://github.com:8443/enterprise1/x", prefix));
        assert!(under("https://github.com:443/enterprise1/x", prefix));
        assert!(under(
            "https://github.com/enterprise1/x",
            "https://github.com:443/enterprise1"
        ));
        assert!(under("http://a.test:8080/x/y", "http://a.test:8080/x"));
        assert!(!under("http://a.test:9090/x/y", "http://a.test:8080/x"));
        assert!(!under("http://a.test/x/y", "http://a.test:8080/x"));
    }

    #[test]
    fn the_root_prefix_covers_every_path_of_its_host() {
        use super::starts_with_address as under;
        assert!(under("https://github.com/", "https://github.com/"));
        assert!(under("https://github.com/a/b?c", "https://github.com"));
        assert!(!under("https://gist.github.com/a", "https://github.com/"));
    }

    #[test]
    fn the_query_and_fragment_of_the_link_are_ignored() {
        use super::starts_with_address as under;
        assert!(under(
            "https://github.com/enterprise1/x?next=/other#frag",
            "https://github.com/enterprise1"
        ));
        assert!(!under(
            "https://github.com/other?p=/enterprise1/x",
            "https://github.com/enterprise1"
        ));
        assert!(under(
            "https://github.com/enterprise1/x",
            "https://github.com/enterprise1?a=b#c"
        ));
    }

    #[test]
    fn an_empty_or_unparsable_prefix_and_a_document_never_match() {
        use super::starts_with_address as under;
        for prefix in [
            "",
            "   ",
            "garbage",
            "github.com/x",
            "file:///C:/a",
            "https://",
        ] {
            assert!(!under("https://github.com/enterprise1", prefix), "{prefix}");
        }
        assert!(!under("file:///C:/Users/ana/a.pdf", "https://github.com/"));
        assert!(!under("file:///C:/Users/ana/a.pdf", "file:///C:/Users"));
        assert!(!under("not a link", "https://github.com/"));
    }

    #[test]
    fn a_piece_is_trimmed_lowercased_and_needs_a_letter_or_a_digit() {
        use super::piece_named;
        assert_eq!(piece_named("  .PDF ").as_deref(), Some(".pdf"));
        assert_eq!(
            piece_named("Utm_Source=News").as_deref(),
            Some("utm_source=news")
        );
        for none in ["", "  ", "/", ":", "...", " / : "] {
            assert_eq!(piece_named(none), None, "{none:?}");
        }
    }

    #[test]
    fn an_ending_is_read_against_the_decoded_address_without_query_or_fragment() {
        use super::ends_with_address as ends;
        assert!(ends("https://a.test/x.PDF?dl=1", ".pdf"));
        assert!(ends("https://a.test/x.pdf#page=2", ".PDF"));
        assert!(ends("https://github.com/", "github.com"));
        assert!(ends("https://github.com", "github.com/"));
        assert!(ends("https://a.test/enterprise1/", "enterprise1/"));
        assert!(ends("https://a.test/enterprise1", "enterprise1/"));
        assert!(ends("https://a.test/caf%C3%A9", "café"));
        assert!(!ends("https://a.test/x.pdf?dl=1", "dl=1"));
        assert!(!ends("https://a.test/x.pdf#frag", "frag"));
        assert!(!ends("https://a.test/x.pdf/more", ".pdf"));
    }

    #[test]
    fn a_piece_is_looked_for_in_the_whole_decoded_address_with_its_query_and_fragment() {
        use super::contains_address as has;
        assert!(has("https://a.test/x?utm_source=news", "utm_source=news"));
        assert!(has("https://a.test/x?UTM_SOURCE=News", "utm_source=news"));
        assert!(has("https://a.test/caf%C3%A9", "café"));
        assert!(has("https://A.Test/x", "a.test"));
        assert!(has("https://a.test/x#section-2", "section-2"));
        assert!(!has("https://a.test/x", "enterprise1"));
    }

    #[test]
    fn an_ending_or_a_piece_never_matches_a_document_garbage_or_a_value_with_no_letters() {
        use super::{contains_address as has, ends_with_address as ends};
        let document = "file:///C:/Users/ana/Report.PDF";
        assert!(!ends(document, ".pdf"));
        assert!(!has(document, "report"));
        assert!(!ends("not a link", "link"));
        assert!(!has("not a link", "link"));
        for value in ["", "  ", "/", ":", "..."] {
            assert!(!ends("https://a.test/x/", value), "{value:?}");
            assert!(!has("https://a.test/x/", value), "{value:?}");
        }
    }

    #[test]
    fn the_extension_of_a_link_is_its_last_segment_suffix_lowercased() {
        use super::extension_of;
        assert_eq!(
            extension_of("https://a.test/docs/Report.PDF?x").as_deref(),
            Some(".pdf")
        );
        assert_eq!(
            extension_of("https://a.test/a.tar.gz").as_deref(),
            Some(".gz")
        );
        let long = format!("https://a.test/a.{}", "x".repeat(17));
        for none in [
            "https://a.test/docs/readme",
            "https://a.test/",
            "https://a.test",
            "https://a.test/.env",
            long.as_str(),
            "https://a.test/a.p-f",
            "https://a.test/blog/post.HTML",
            "https://a.test/index.php?id=1",
            "garbage",
        ] {
            assert_eq!(extension_of(none), None, "{none}");
        }
    }

    #[test]
    fn the_first_folder_name_is_lowercased_and_missing_on_a_root_link() {
        use super::first_folder_name_of;
        assert_eq!(
            first_folder_name_of("https://github.com/Enterprise1/x").as_deref(),
            Some("enterprise1")
        );
        assert_eq!(first_folder_name_of("https://github.com/"), None);
        assert_eq!(first_folder_name_of("https://github.com"), None);
        assert_eq!(first_folder_name_of("garbage"), None);
        for short in ["https://x.test/a/b", "https://x.test/en/b"] {
            assert_eq!(first_folder_name_of(short), None, "{short}");
        }
        assert!(contains_address("https://x.test/a", "x.test"));
        assert!(!contains_address("https://ana:secreto@x.test/a", "secreto"));
        assert!(starts_with_address(
            "https://a.test/caf%c3%a9/x",
            "https://a.test/caf%C3%A9"
        ));
    }

    /// What the resident never gets to rule on: only web addresses and web documents on this
    /// machine are links; a mail address or a program on a share is dropped before any rule.
    #[test]
    fn a_mail_address_or_a_file_that_is_not_a_web_page_is_no_link_at_all() {
        for dropped in [
            "mailto:ana@example.com",
            "mailto:ana@example.com?subject=hi there",
            "file:///C:/Users/ana/notes.txt",
            "file://server/share/page.html",
            "tel:+56912345678",
            "ftp://example.com/a",
        ] {
            assert_eq!(normalise(dropped), None, "{dropped}");
        }
        assert_eq!(host_of("mailto:ana@example.com"), None);
        assert_eq!(
            normalise("https://example.com/a b?q=ñ").as_deref(),
            Some("https://example.com/a b?q=ñ"),
            "spaces and accents stay as written"
        );
    }

    /// The same document reaches every system's rules through the double. The temporary folder
    /// decides which bare path this run can show: a drive path on Windows, a POSIX one elsewhere.
    mod local_files_through_the_double {
        use super::super::{
            is_a_bare_path, launchable_file_on, local_web_file_on, looks_like_a_drive_path,
        };
        use linkunbound_platform::BarePaths;
        use linkunbound_platform::fake::{self, LinuxLike, MacLike, OtherLike, WindowsLike};
        use std::path::PathBuf;
        use url::Url;

        fn scratch(name: &str) -> PathBuf {
            let dir =
                std::env::temp_dir().join(format!("linkunbound-url-double-{}", std::process::id()));
            std::fs::create_dir_all(&dir).expect("a scratch directory");
            let file = dir.join(name);
            std::fs::write(&file, "<p>hi</p>").expect("a file");
            file
        }

        fn as_link(file: &std::path::Path) -> String {
            Url::from_file_path(file).expect("an absolute path").into()
        }

        #[test]
        fn a_listed_document_under_a_local_root_is_opened_and_an_unlisted_one_is_not() {
            let page = scratch("page.HTML");
            let notes = scratch("notes.txt");
            let root = page.parent().expect("a folder").to_path_buf();
            let mac = fake::System::<MacLike>::new().with_local_root(&root);
            assert_eq!(local_web_file_on(&mac, &page), Some(as_link(&page)));
            assert_eq!(
                launchable_file_on(&mac, &as_link(&page)),
                Some(as_link(&page))
            );
            assert_eq!(local_web_file_on(&mac, &notes), None);
            assert_eq!(launchable_file_on(&mac, &as_link(&notes)), None);
        }

        #[test]
        fn a_document_off_this_machine_is_refused_before_it_is_settled() {
            let page = scratch("elsewhere.html");
            let mac = fake::System::<MacLike>::new();
            assert_eq!(local_web_file_on(&mac, &page), None);
            assert_eq!(launchable_file_on(&mac, &as_link(&page)), None);
            assert_eq!(
                launchable_file_on(&mac, "file://host/share/page.html"),
                None
            );
        }

        #[test]
        fn a_system_that_lists_no_document_opens_none() {
            let page = scratch("unlisted.html");
            let root = page.parent().expect("a folder").to_path_buf();
            let other = fake::System::<OtherLike>::new().with_local_root(&root);
            assert_eq!(launchable_file_on(&other, &as_link(&page)), None);
        }

        /// The public door answers what this system's own rules answer.
        #[test]
        fn a_document_is_read_by_the_rules_of_this_system() {
            let page = scratch("current.html");
            let opened = super::super::local_web_file(&page);
            let listed = super::super::local_web_file_extensions().contains(&"html");
            assert_eq!(opened.is_some(), listed, "{opened:?}");
            if let Some(link) = opened {
                assert!(link.starts_with("file:///"), "{link}");
                assert!(link.ends_with("/current.html"), "{link}");
            }
        }

        /// Only a system whose file manager hands over a bare path reads one as a document.
        #[test]
        fn a_bare_drive_path_is_read_only_where_the_system_hands_one_over() {
            let page = scratch("bare.htm");
            let root = page.parent().expect("a folder").to_path_buf();
            let raw = page.to_string_lossy().into_owned();
            let mac = fake::System::<MacLike>::new().with_local_root(&root);
            assert_eq!(launchable_file_on(&mac, &raw), None);
            let windows = fake::System::<WindowsLike>::new().with_local_root(&root);
            if looks_like_a_drive_path(&raw) {
                assert_eq!(launchable_file_on(&windows, &raw), Some(as_link(&page)));
            } else {
                assert_eq!(launchable_file_on(&windows, &raw), None);
            }
        }

        /// Linux reads the path its desktop writes and Windows leaves it alone, and the other way
        /// round: the temporary folder decides which of the two this run can show.
        #[test]
        fn a_bare_posix_path_is_read_only_where_the_desktop_writes_one() {
            let page = scratch("bare-linux.html");
            let notes = scratch("bare-linux.txt");
            let root = page.parent().expect("a folder").to_path_buf();
            let raw = page.to_string_lossy().into_owned();
            let linux = fake::System::<LinuxLike>::new().with_local_root(&root);
            let windows = fake::System::<WindowsLike>::new().with_local_root(&root);
            if is_a_bare_path(BarePaths::Posix, &raw) {
                assert_eq!(launchable_file_on(&linux, &raw), Some(as_link(&page)));
                assert_eq!(launchable_file_on(&windows, &raw), None);
            } else {
                assert_eq!(launchable_file_on(&linux, &raw), None);
            }
            assert_eq!(launchable_file_on(&linux, &notes.to_string_lossy()), None);
        }

        /// A POSIX desktop writes an absolute path; `//host` and other shapes are not one.
        #[test]
        fn a_posix_path_is_bare_only_when_absolute_and_not_a_double_slash() {
            for raw in ["/home/a/p.html", "/p.html", "/"] {
                assert!(is_a_bare_path(BarePaths::Posix, raw), "{raw}");
            }
            for raw in ["//host/x.html", r"C:\x.html", "p.html", "./p.html", ""] {
                assert!(!is_a_bare_path(BarePaths::Posix, raw), "{raw}");
            }
        }

        /// A drive path is what Explorer writes; an absolute POSIX path is not one.
        #[test]
        fn a_drive_path_is_bare_only_with_a_drive_letter_and_a_separator() {
            for raw in [r"C:\x.html", "C:/x.html", r"d:\a\b.htm"] {
                assert!(is_a_bare_path(BarePaths::Drive, raw), "{raw}");
            }
            for raw in ["/home/a/p.html", "C:x.html", "C:", "p.html", ""] {
                assert!(!is_a_bare_path(BarePaths::Drive, raw), "{raw}");
            }
        }

        /// A system that hands over no bare path reads none, whatever the shape.
        #[test]
        fn no_path_is_bare_where_the_system_hands_none_over() {
            for raw in ["/home/a/p.html", r"C:\x.html", "C:/x.html", "p.html", ""] {
                assert!(!is_a_bare_path(BarePaths::Never, raw), "{raw}");
            }
        }
    }
}
