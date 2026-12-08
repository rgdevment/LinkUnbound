use crate::platform::{Current, LinkSource};
use linkunbound_core::Origin;

impl LinkSource for Current {
    type Watching = ();

    /// Wayland names no front window, so the app the short process found travels with the link.
    const TOLD_BY_THE_SENDER: bool = true;

    fn watch(&self) {}

    /// The resident sees nothing of the click: what arrived with the link is all there is.
    fn clicked_in(&self) -> Option<Origin> {
        None
    }

    fn sent_from(&self) -> Option<Origin> {
        linkunbound_linux::source_app()
    }

    fn program_of(&self, _origin: &Origin) -> Option<String> {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sender_is_believed_and_the_resident_sees_nothing() {
        const { assert!(<Current as LinkSource>::TOLD_BY_THE_SENDER) };
        assert_eq!(Current.clicked_in(), None);
        assert_eq!(Current.program_of(&Origin::named("mail")), None);
    }

    #[test]
    fn the_sender_names_the_app_this_process_was_born_in() {
        assert_eq!(Current.sent_from(), linkunbound_linux::source_app());
    }
}

/// What `xdg-open ~/page.html` hands the short process: `%u` expanded to a bare path, read by the
/// core under the real Linux rules and on real files.
#[cfg(test)]
mod a_document_by_its_path {
    use linkunbound_core::normalise;
    use std::path::{Path, PathBuf};

    fn folder(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "linkunbound-link-source-{tag}-{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir.canonicalize().expect("a real folder")
    }

    fn file_in(dir: &Path, name: &str) -> PathBuf {
        let file = dir.join(name);
        std::fs::write(&file, "<p>hi</p>").expect("a file");
        file
    }

    fn said(path: &Path) -> String {
        path.to_string_lossy().into_owned()
    }

    #[test]
    fn a_bare_path_to_a_web_file_becomes_a_file_link() {
        let page = said(&file_in(&folder("bare"), "prueba.html"));
        assert_eq!(normalise(&page), Some(format!("file://{page}")));
    }

    /// The short process normalises and the resident normalises again what it was handed.
    #[test]
    fn a_second_pass_over_the_file_link_changes_nothing() {
        let page = said(&file_in(&folder("fixed"), "again.html"));
        let once = normalise(&page).expect("a link");
        assert_eq!(normalise(&once), Some(once));
    }

    #[test]
    fn a_space_and_a_hash_in_the_name_are_written_into_the_link() {
        let page = file_in(&folder("spelled"), "my page #1.html");
        let link = normalise(&said(&page)).expect("a link");
        assert!(link.ends_with("/my%20page%20%231.html"), "{link}");
        assert_eq!(linkunbound_core::local_document_path(&link), Some(page));
    }

    #[test]
    fn a_symlink_is_followed_to_the_file_it_names() {
        let dir = folder("link");
        let target = file_in(&dir, "real.html");
        let alias = dir.join("alias.html");
        let _ = std::fs::remove_file(&alias);
        std::os::unix::fs::symlink(&target, &alias).expect("a symlink");
        assert_eq!(
            normalise(&said(&alias)),
            Some(format!("file://{}", said(&target)))
        );
    }

    #[test]
    fn a_bare_path_that_is_not_a_web_file_is_dropped() {
        let dir = folder("dropped");
        assert_eq!(normalise(&said(&file_in(&dir, "notes.txt"))), None);
        let named_like_a_page = dir.join("folder.html");
        std::fs::create_dir_all(&named_like_a_page).expect("a folder");
        assert_eq!(normalise(&said(&named_like_a_page)), None);
        assert_eq!(normalise(&said(&dir.join("missing.html"))), None);
        assert_eq!(normalise("prueba.html"), None, "a relative path");
    }

    #[test]
    fn a_path_on_another_host_is_dropped() {
        assert_eq!(normalise("//host/share/page.html"), None);
        assert_eq!(normalise("file://host/share/page.html"), None);
    }

    /// A wrapper may carry a link to a page, never a document on this machine.
    #[test]
    fn a_wrapped_path_never_becomes_a_file_link() {
        let page = said(&file_in(&folder("wrapped"), "wrapped.html"));
        for wrapped in [
            format!("linkunbound://open?url={page}"),
            format!("https://eur01.safelinks.protection.outlook.com/?url={page}&data=x"),
        ] {
            let got = normalise(&wrapped);
            assert!(
                !got.as_deref().is_some_and(|link| link.starts_with("file:")),
                "{wrapped} -> {got:?}"
            );
        }
    }
}
