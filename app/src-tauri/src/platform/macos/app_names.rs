use crate::platform::{AppNames, Current};
use std::path::Path;

/// A Mac app is a bundle with an id no language changes, and the person reads its name.
impl AppNames for Current {
    fn key_named(&self, said: &str) -> Option<String> {
        linkunbound_mac::bundle_id_named(said)
    }

    fn name_of(&self, saved: &str) -> Option<String> {
        linkunbound_mac::app_named(saved)
    }

    fn path_of(&self, key: &str) -> Option<String> {
        linkunbound_mac::app_path(key)
    }

    fn is_bundle(&self, path: &Path) -> bool {
        path.extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("app"))
            && path.join("Contents").join("Info.plist").is_file()
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::{AppNames, Current};

    #[test]
    fn a_folder_with_an_info_plist_is_a_bundle_and_no_other_is() {
        let root = std::env::temp_dir().join(format!("tabear-bundle-{}", std::process::id()));
        let app = root.join("Some.APP");
        std::fs::create_dir_all(app.join("Contents")).unwrap();
        assert!(!Current.is_bundle(&app));
        std::fs::write(app.join("Contents").join("Info.plist"), "").unwrap();
        assert!(Current.is_bundle(&app));
        let plain = root.join("Plain");
        std::fs::create_dir_all(plain.join("Contents")).unwrap();
        std::fs::write(plain.join("Contents").join("Info.plist"), "").unwrap();
        assert!(!Current.is_bundle(&plain));
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_app_nobody_installed_has_no_key_name_or_path() {
        assert_eq!(Current.name_of("invalid.tabear.nobody"), None);
        assert_eq!(Current.path_of("invalid.tabear.nobody"), None);
        assert_eq!(Current.key_named("Tabear Not An App 9f3"), None);
    }
}
