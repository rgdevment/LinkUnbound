use crate::opener::Offered;
use crate::platform::OpenWith;
use linkunbound_platform::System;
use std::path::Path;

impl OpenWith for System {
    fn offered(&self, kind: &str) -> Vec<Offered> {
        linkunbound_win::apps_for(&format!(".{kind}"))
            .into_iter()
            .map(|app| Offered {
                key: app.key,
                name: app.name,
                icon: app.icon,
                package: app.package,
            })
            .collect()
    }

    fn open(&self, key: &str, kind: &str, path: &Path) -> bool {
        linkunbound_win::open_with(key, &format!(".{kind}"), path)
    }

    fn key_of(&self, exe: &str) -> String {
        linkunbound_win::app_key(exe)
    }

    fn current_key(&self, saved: &str) -> String {
        linkunbound_win::current_key(saved)
    }

    fn package_of(&self, exe: &str) -> Option<String> {
        linkunbound_win::package_of(exe)
    }

    fn is_this_package(&self, key: &str) -> bool {
        linkunbound_win::is_this_package(key)
    }

    fn app_icon(&self, source: &str, id: &str, side: u32) -> Option<String> {
        let dir = linkunbound_core::data_dir().join("icons");
        linkunbound_win::icon_for(source, id, &dir, side).map(|p| p.to_string_lossy().into_owned())
    }
}

#[cfg(test)]
mod tests {
    use crate::platform::OpenWith;
    use linkunbound_platform::System;

    const ARC: &str = "thebrowsercompany.arc_ttt1ap7aakyb4/arc.exe";

    #[test]
    fn a_key_saved_by_an_older_version_of_a_package_reads_as_today() {
        assert_eq!(
            System.current_key("thebrowsercompany.arc_1.120.0.1_x64__ttt1ap7aakyb4/arc.exe"),
            ARC
        );
        assert_eq!(
            crate::opener::current_id(
                "app:thebrowsercompany.arc_1.120.0.1_x64__ttt1ap7aakyb4/arc.exe"
            ),
            format!("app:{ARC}")
        );
    }

    #[test]
    fn a_store_browser_and_its_alias_share_one_key() {
        assert_eq!(
            System.key_of(
                r"C:\Program Files\WindowsApps\TheBrowserCompany.Arc_1.128.0.436_x64__ttt1ap7aakyb4\Arc.exe"
            ),
            System.key_of(
                r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\TheBrowserCompany.Arc_ttt1ap7aakyb4\Arc.exe"
            )
        );
    }

    #[test]
    fn an_app_chosen_before_and_after_an_update_of_its_package_is_listed_once() {
        let arc = crate::opener::Offered {
            key: ARC.to_owned(),
            name: "Arc".to_owned(),
            icon: String::new(),
            package: None,
        };
        let chosen = [
            "thebrowsercompany.arc_1.120.0.1_x64__ttt1ap7aakyb4/arc.exe",
            "thebrowsercompany.arc_1.128.0.436_x64__ttt1ap7aakyb4/arc.exe",
        ]
        .map(str::to_owned);
        assert_eq!(
            crate::opener::chosen_of(std::slice::from_ref(&arc), &chosen),
            [arc]
        );
    }
}
