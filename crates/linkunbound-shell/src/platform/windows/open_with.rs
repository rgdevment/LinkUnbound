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
