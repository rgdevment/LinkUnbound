//! Each contract's adapter over `linkunbound_win` arrives here with its capability.

mod app_lifecycle;
mod app_names;
mod autostart;
mod diagnostics;
mod legacy;
mod registration;
mod shop;
mod updates;
mod window_chrome;

/// The installed browsers, until the resident's `Browsers` contract takes them.
pub fn browsers() -> Vec<linkunbound_core::Browser> {
    linkunbound_win::installed_browsers()
}

/// Only macOS guards a browser's profiles from other apps.
pub fn ask_to_read_profiles(_exe: &str) -> bool {
    false
}

pub fn open_files_and_folders() -> Result<(), String> {
    Err("notOnThisPlatform".to_owned())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use crate::apps::{choose, marked};
    use linkunbound_shell::opener::Offered;

    #[test]
    fn an_app_chosen_by_an_older_version_of_its_package_is_still_chosen() {
        let arc = "thebrowsercompany.arc_ttt1ap7aakyb4/arc.exe";
        let offered = Offered {
            key: arc.to_owned(),
            name: "Arc".to_owned(),
            icon: String::new(),
            package: None,
        };
        let mut file_apps = BTreeMap::from([(
            "pdf".to_owned(),
            vec!["thebrowsercompany.arc_1.120.0.1_x64__ttt1ap7aakyb4/arc.exe".to_owned()],
        )]);
        assert!(marked(vec![offered], file_apps.get("pdf"))[0].1);

        choose(&mut file_apps, "pdf", arc, true);
        assert_eq!(file_apps["pdf"], [arc], "chosen again, it is kept once");
        choose(&mut file_apps, "pdf", arc, false);
        assert!(!file_apps.contains_key("pdf"));
    }
}
