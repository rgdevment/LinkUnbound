use crate::platform::{Focus, LinkSource};
use linkunbound_core::Origin;

const TOKEN: &str = "token=";
const ORIGIN: &str = "origin=";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Handed {
    pub url: String,
    pub token: Option<String>,
    pub origin: Option<Origin>,
}

fn plain(text: &str) -> String {
    text.replace(['\n', '\r', '\t'], "")
}

impl Handed {
    #[must_use]
    pub fn link(url: &str) -> Self {
        Self {
            url: url.to_owned(),
            token: None,
            origin: None,
        }
    }

    #[must_use]
    pub fn from_here(system: &(impl Focus + LinkSource), url: &str) -> Self {
        Self {
            url: url.to_owned(),
            token: system.token_we_came_with(),
            origin: system.sent_from(),
        }
    }

    #[must_use]
    pub fn line(&self) -> String {
        let mut line = self.url.replace('\n', "").replace('\t', "%09");
        if let Some(token) = self.token.as_deref().map(plain).filter(|t| !t.is_empty()) {
            line.push('\t');
            line.push_str(TOKEN);
            line.push_str(&token);
        }
        if let Some(origin) = &self.origin {
            let key = plain(&origin.key).replace('|', "");
            if !key.is_empty() {
                line.push('\t');
                line.push_str(ORIGIN);
                line.push_str(&key);
                line.push('|');
                line.push_str(&plain(&origin.label));
            }
        }
        line
    }

    #[must_use]
    pub fn read(line: &str) -> Self {
        let mut fields = line.split('\t');
        let mut handed = Self::link(fields.next().unwrap_or_default());
        for field in fields {
            if let Some(token) = field.strip_prefix(TOKEN) {
                handed.token = Some(token.to_owned()).filter(|t| !t.is_empty());
            } else if let Some(origin) = field.strip_prefix(ORIGIN) {
                let (key, label) = origin.split_once('|').unwrap_or((origin, origin));
                handed.origin = (!key.is_empty()).then(|| Origin {
                    key: key.to_owned(),
                    label: if label.is_empty() { key } else { label }.to_owned(),
                });
            }
        }
        handed
    }

    /// Any process of this user can write to the channel: its word counts only where told so.
    #[must_use]
    pub fn source<S: LinkSource>(&self, system: &S) -> Option<Origin> {
        believed(S::TOLD_BY_THE_SENDER, self.origin.clone(), || {
            system.clicked_in()
        })
    }
}

fn believed(
    told: bool,
    sent: Option<Origin>,
    seen: impl FnOnce() -> Option<Origin>,
) -> Option<Origin> {
    if told { sent.or_else(seen) } else { seen() }
}

#[cfg(test)]
mod tests {
    use super::{Handed, believed};
    use crate::platform::fake::{self, OtherLike, WindowsLike};
    use linkunbound_core::Origin;

    fn terminal() -> Origin {
        Origin {
            key: "org.gnome.Terminal".to_owned(),
            label: "Terminal".to_owned(),
        }
    }

    #[test]
    fn a_link_alone_is_the_same_line_as_before() {
        for url in [
            "https://a.test/x?y=1",
            "https://intranet.corp/informes?filtro=activo|urgente",
            "file:///home/ana/page.html",
        ] {
            assert_eq!(Handed::link(url).line(), url);
            assert_eq!(Handed::read(url), Handed::link(url));
        }
        assert_eq!(
            Handed::link("https://a.test/\nx").line(),
            "https://a.test/x"
        );
    }

    #[test]
    fn the_token_and_the_app_travel_with_the_link_and_come_back_whole() {
        let sent = Handed {
            url: "https://a.test/x".to_owned(),
            token: Some("gnome-shell/Files/1-2-host_TIME3".to_owned()),
            origin: Some(terminal()),
        };
        assert_eq!(
            sent.line(),
            "https://a.test/x\ttoken=gnome-shell/Files/1-2-host_TIME3\torigin=org.gnome.Terminal|Terminal"
        );
        assert_eq!(Handed::read(&sent.line()), sent);
    }

    #[test]
    fn nothing_inside_a_field_can_split_the_line() {
        let sent = Handed {
            url: "https://a.test/a\tb".to_owned(),
            token: Some("kwin\t-4\n".to_owned()),
            origin: Some(Origin {
                key: "a|b\tc".to_owned(),
                label: "La\tbel".to_owned(),
            }),
        };
        let line = sent.line();
        assert!(!line.contains('\n'));
        assert_eq!(line.matches('\t').count(), 2, "{line}");
        let read = Handed::read(&line);
        assert_eq!(read.url, "https://a.test/a%09b");
        assert_eq!(read.token.as_deref(), Some("kwin-4"));
        assert_eq!(
            read.origin,
            Some(Origin {
                key: "abc".to_owned(),
                label: "Label".to_owned(),
            })
        );
    }

    #[test]
    fn empty_and_unknown_fields_are_let_go() {
        let read = Handed::read("https://a.test/\ttoken=\torigin=\tcolour=blue\tsomething");
        assert_eq!(read, Handed::link("https://a.test/"));
        let empty = Handed {
            url: "https://a.test/".to_owned(),
            token: Some(String::new()),
            origin: Some(Origin {
                key: "|".to_owned(),
                label: "x".to_owned(),
            }),
        };
        assert_eq!(empty.line(), "https://a.test/");
    }

    #[test]
    fn an_app_without_a_label_is_named_by_its_key() {
        for line in [
            "https://a.test/\torigin=org.kde.konsole",
            "https://a.test/\torigin=org.kde.konsole|",
        ] {
            assert_eq!(
                Handed::read(line).origin,
                Some(Origin::named("org.kde.konsole"))
            );
        }
    }

    #[test]
    fn the_short_process_sends_what_its_system_found() {
        let found = fake::System::<OtherLike>::new().sent_by(Some(terminal()), Some("kwin-4"));
        let handed = Handed::from_here(&found, "https://a.test/");
        assert_eq!(handed.token.as_deref(), Some("kwin-4"));
        assert_eq!(handed.origin, Some(terminal()));
        let silent = fake::System::<WindowsLike>::new();
        assert_eq!(
            Handed::from_here(&silent, "https://a.test/").line(),
            "https://a.test/"
        );
    }

    #[test]
    fn the_sender_is_believed_only_where_the_system_says_so() {
        let seen = Origin::named("slack");
        assert_eq!(
            believed(false, Some(terminal()), || Some(seen.clone())),
            Some(seen.clone())
        );
        assert_eq!(believed(false, Some(terminal()), || None), None);
        assert_eq!(
            believed(true, Some(terminal()), || Some(seen.clone())),
            Some(terminal())
        );
        assert_eq!(believed(true, None, || Some(seen.clone())), Some(seen));

        let windows = fake::System::<WindowsLike>::new().clicked_in_from(Origin::named("mail"));
        let forged = Handed::read("https://a.test/\torigin=bank|Bank");
        assert_eq!(forged.source(&windows), Some(Origin::named("mail")));
    }
}
