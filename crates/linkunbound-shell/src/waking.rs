use crate::platform::Event;
use linkunbound_core::{HUSHED, is_own_scheme};

/// A refused link of our own scheme came from a page or another process, never from a person starting the app.
#[must_use]
pub fn wants_no_window(args: &[String], incoming: Option<&str>) -> bool {
    args.iter().any(|a| a == HUSHED)
        || (incoming.is_none() && args.iter().skip(1).any(|a| is_own_scheme(a)))
}

#[derive(Debug, PartialEq, Eq)]
pub enum Reaction {
    Open(String),
    Settings,
    Nothing,
}

/// A login item says nothing on screen; a plain launch by hand shows the
/// settings unless told to keep quiet; reopening from the Dock always does.
#[must_use]
pub fn reaction_to(event: Event, quiet: bool) -> Reaction {
    match event {
        Event::Link(url) => Reaction::Open(url),
        Event::Document(path) => {
            linkunbound_core::local_web_file(&path).map_or(Reaction::Nothing, Reaction::Open)
        }
        Event::Launched { as_login_item } => {
            if as_login_item || quiet {
                Reaction::Nothing
            } else {
                Reaction::Settings
            }
        }
        Event::Reopened => Reaction::Settings,
    }
}

#[cfg(test)]
mod tests {
    use super::{Event, Reaction, reaction_to};

    #[test]
    fn a_link_and_a_web_document_are_opened_and_anything_else_is_not() {
        assert_eq!(
            reaction_to(Event::Link("https://a.test/x".to_owned()), false),
            Reaction::Open("https://a.test/x".to_owned())
        );
        let dir = std::env::temp_dir().join(format!("linkunbound-react-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        let page = dir.join("page.html");
        std::fs::write(&page, "<p>x</p>").expect("a page");
        let notes = dir.join("notes.txt");
        std::fs::write(&notes, "x").expect("a note");
        let page_opens = reaction_to(Event::Document(page.clone()), true);
        if linkunbound_core::local_web_file_extensions().is_empty() {
            assert_eq!(page_opens, Reaction::Nothing);
        } else {
            assert!(matches!(
                page_opens,
                Reaction::Open(url) if url.starts_with("file://") && url.ends_with("/page.html")
            ));
        }
        assert_eq!(
            reaction_to(Event::Document(notes), false),
            Reaction::Nothing
        );
        assert_eq!(
            reaction_to(Event::Document(dir.join("missing.html")), false),
            Reaction::Nothing
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_login_item_says_nothing_and_a_launch_by_hand_shows_the_settings() {
        let by_hand = Event::Launched {
            as_login_item: false,
        };
        let at_login = Event::Launched {
            as_login_item: true,
        };
        assert_eq!(reaction_to(by_hand, false), Reaction::Settings);
        assert_eq!(
            reaction_to(
                Event::Launched {
                    as_login_item: false
                },
                true
            ),
            Reaction::Nothing,
            "told to keep quiet"
        );
        assert_eq!(reaction_to(at_login, false), Reaction::Nothing);
        assert_eq!(reaction_to(Event::Reopened, true), Reaction::Settings);
    }
}
