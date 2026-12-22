//! Which part of an address the picker lights: the domain a rule would answer for.

use linkunbound_core::{host_of, local_file_parts, site_of};

/// What comes before the domain, the domain, and what comes after it, as the address writes them.
/// Neither a user name nor a port is ever part of the domain: `bank.com@evil.test` is `evil.test`.
#[must_use]
pub fn around_the_domain(url: &str, host: &str) -> (String, String, String) {
    let whole = |from: usize| {
        (
            host[..from].to_owned(),
            host[from..].to_owned(),
            String::new(),
        )
    };
    if local_file_parts(url).is_some() {
        return whole(0);
    }
    let from = host.rfind('@').map_or(0, |at| at + 1);
    let Some(matched) = host_of(url) else {
        return whole(from);
    };
    let site = site_of(&matched);
    if !host[from..].to_ascii_lowercase().starts_with(&matched) || !matched.ends_with(&site) {
        return whole(from);
    }
    let end = from + matched.len();
    let start = end - site.len();
    (
        host[..start].to_owned(),
        host[start..end].to_owned(),
        host[end..].to_owned(),
    )
}

#[cfg(test)]
mod tests {
    use super::around_the_domain;
    use crate::split;

    fn cut(url: &str) -> (String, String, String) {
        around_the_domain(url, &split(url).0)
    }

    fn parts(before: &str, domain: &str, after: &str) -> (String, String, String) {
        (before.to_owned(), domain.to_owned(), after.to_owned())
    }

    #[test]
    fn the_subdomain_stays_out_of_the_domain() {
        assert_eq!(
            cut("https://docs.example.com/guias"),
            parts("docs.", "example.com", "")
        );
        assert_eq!(cut("https://example.com/"), parts("", "example.com", ""));
        assert_eq!(
            cut("https://a.b.example.co.uk/x"),
            parts("a.b.", "example.co.uk", "")
        );
        assert_eq!(
            cut("https://Docs.Example.COM/x"),
            parts("Docs.", "Example.COM", "")
        );
    }

    #[test]
    fn a_user_name_or_a_port_is_never_lit_as_the_domain() {
        assert_eq!(
            cut("https://bank.com@login.evil.test/x"),
            parts("bank.com@login.", "evil.test", "")
        );
        assert_eq!(
            cut("https://docs.example.com:8443/x"),
            parts("docs.", "example.com", ":8443")
        );
        assert_eq!(
            cut("https://me:pw@localhost:3000/"),
            parts("me:pw@", "localhost", ":3000")
        );
    }

    #[test]
    fn an_address_or_a_public_suffix_is_whole() {
        assert_eq!(
            cut("http://192.168.0.1:80/x"),
            parts("", "192.168.0.1", ":80")
        );
        assert_eq!(cut("https://github.io/x"), parts("", "github.io", ""));
        assert_eq!(
            cut("https://someone.github.io/x"),
            parts("", "someone.github.io", "")
        );
    }

    #[test]
    fn a_document_shows_its_whole_name() {
        assert_eq!(
            cut("file:///C:/Users/a/informe.final.pdf"),
            parts("", "informe.final.pdf", "")
        );
    }

    #[test]
    fn what_cannot_be_read_is_lit_whole() {
        assert_eq!(cut("nada"), parts("", "nada", ""));
        let odd = "https://münchen.example.de/x";
        let (before, domain, after) = cut(odd);
        assert_eq!(format!("{before}{domain}{after}"), "münchen.example.de");
    }
}
