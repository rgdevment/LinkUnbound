//! Which app a link came from, told by the program in front when it arrived.

use std::path::Path;

use linkunbound_core::Origin;

use crate::native::{described, foreground_process_path};

/// Rules key off a stable name, not a full path that changes with every update.
#[must_use]
pub fn source_app() -> Option<Origin> {
    let front = foreground_process_path()?;
    let found = origin_of(&front).map(|key| shown_as(key, described(&front)));
    remembered(found, is_the_picker(&front), &LAST_SEEN)
}

fn shown_as(key: String, described: Option<String>) -> Origin {
    let label = described.unwrap_or_else(|| key.clone());
    Origin { key, label }
}

/// Only the picker stands between a queued link and the app it came from. A link clicked in
/// Settings comes from Settings, which is no origin at all, not from whoever came before.
fn is_the_picker(path: &str) -> bool {
    Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .is_some_and(|stem| stem.eq_ignore_ascii_case("linkunbound-shell"))
}

static LAST_SEEN: std::sync::Mutex<Option<Origin>> = std::sync::Mutex::new(None);

/// A link that queues behind the picker finds the picker in front, which is never the origin:
/// the app that was in front before it stands in, as on a Mac.
fn remembered(
    found: Option<Origin>,
    behind_the_picker: bool,
    last: &std::sync::Mutex<Option<Origin>>,
) -> Option<Origin> {
    let Ok(mut last) = last.lock() else {
        return found;
    };
    match found {
        Some(origin) => {
            *last = Some(origin.clone());
            Some(origin)
        }
        None if behind_the_picker => last.clone(),
        None => None,
    }
}

/// The picker or settings in front is not where the link came from, and a rule bound to them
/// would never fire again.
fn origin_of(path: &str) -> Option<String> {
    let stem = Path::new(path).file_stem()?.to_str()?.to_lowercase();
    (!stem.is_empty() && !stem.starts_with("linkunbound")).then_some(stem)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_foreground_process_is_named_by_its_stem() {
        if let Some(app) = source_app() {
            assert!(!app.key.is_empty());
            assert!(!app.key.contains('\\'));
            assert!(!app.key.ends_with(".exe"));
            assert_eq!(app.key, app.key.to_lowercase());
        }
    }

    #[test]
    fn behind_our_own_window_the_app_in_front_before_it_is_the_origin() {
        let last = std::sync::Mutex::new(None);
        assert_eq!(remembered(None, true, &last), None);
        assert_eq!(
            remembered(Some(Origin::named("outlook")), false, &last),
            Some(Origin::named("outlook"))
        );
        assert_eq!(
            remembered(None, true, &last),
            Some(Origin::named("outlook"))
        );
        assert_eq!(
            remembered(None, false, &last),
            None,
            "Settings in front is no origin"
        );
        assert!(is_the_picker(r"C:\Apps\LinkUnbound\linkunbound-shell.exe"));
        assert!(!is_the_picker(
            r"C:\Apps\LinkUnbound\LinkUnbound-Settings.exe"
        ));
    }

    #[test]
    fn a_program_is_read_by_what_it_says_it_is_and_saved_by_its_file() {
        let teams = shown_as("ms-teams".to_owned(), Some("Microsoft Teams".to_owned()));
        assert_eq!(teams.key, "ms-teams");
        assert_eq!(teams.label, "Microsoft Teams");
        assert!(teams.answers_to("ms-teams"), "a rule already saved holds");
        assert_eq!(shown_as("olk".to_owned(), None), Origin::named("olk"));
    }

    #[test]
    fn windows_tells_what_its_own_programs_are_and_nothing_of_what_is_not_there() {
        let system = std::env::var("SystemRoot").expect("a Windows folder");
        let said = described(&format!(r"{system}\explorer.exe")).expect("a description");
        assert!(!said.is_empty() && !said.contains('\0'), "{said:?}");
        assert_ne!(said.to_lowercase(), "explorer.exe");
        assert_eq!(described(&format!(r"{system}\no-such-program.exe")), None);
    }

    #[test]
    fn our_own_windows_are_never_where_a_link_came_from() {
        assert_eq!(
            origin_of(r"C:\Program Files\Slack\Slack.exe").as_deref(),
            Some("slack")
        );
        assert_eq!(
            origin_of(r"C:\Program Files\LinkUnbound\linkunbound-shell.exe"),
            None
        );
        assert_eq!(
            origin_of(r"C:\Program Files\LinkUnbound\LinkUnbound-Settings.exe"),
            None
        );
        assert_eq!(
            origin_of(r"C:\Programme\Übersicht\Übersicht.exe").as_deref(),
            Some("übersicht")
        );
    }
}
