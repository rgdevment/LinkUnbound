//! The key a rule keeps for an app Windows offers in «Open with».

/// A program is kept by its folder and file name, never the whole path: further up it carries the
/// user's name, and a rule ends up in the diagnostic report. The folder tells apart two that ship
/// the same file, as Chromium's children all ship `chrome.exe`. A packaged app keeps its name.
#[must_use]
pub fn app_key(named: &str) -> String {
    let mut parts = named.rsplit('\\');
    match (parts.next(), parts.next()) {
        (Some(file), Some(folder)) => current_key(&format!("{folder}/{file}").to_lowercase()),
        _ => named.to_owned(),
    }
}

/// A package's folder carries its version, so a key saved by it is read by its family instead.
#[must_use]
pub fn current_key(key: &str) -> String {
    key.rsplit_once('/')
        .and_then(|(folder, file)| {
            let family = crate::packaged::family_of_folder(folder)?;
            Some(format!("{}/{file}", family.to_lowercase()))
        })
        .unwrap_or_else(|| key.to_owned())
}

#[cfg(test)]
mod tests {
    use super::{app_key, current_key};

    #[test]
    fn a_program_is_kept_by_its_folder_and_file_and_a_packaged_app_by_its_id() {
        assert_eq!(
            app_key(r"C:\Program Files\IrfanView\i_view64.exe"),
            "irfanview/i_view64.exe"
        );
        assert_ne!(
            app_key(r"C:\Apps\Helium\chrome.exe"),
            app_key(r"C:\Apps\Chrome\Application\chrome.exe"),
            "two Chromium children both ship chrome.exe"
        );
        assert_eq!(
            app_key("Microsoft.Windows.Photos_8wekyb3d8bbwe!App"),
            "Microsoft.Windows.Photos_8wekyb3d8bbwe!App"
        );
    }

    #[test]
    fn a_program_in_a_folder_of_its_package_keeps_the_key_it_always_had() {
        assert_eq!(
            app_key(
                r"C:\Program Files\WindowsApps\63909DuckDuckGoInc.DuckDuckGoPrivateBrowser_0.182.0.0_x64__qzdjx70tn762j\WindowsBrowser\DuckDuckGo.exe"
            ),
            "windowsbrowser/duckduckgo.exe"
        );
        assert_eq!(
            current_key("windowsbrowser/duckduckgo.exe"),
            "windowsbrowser/duckduckgo.exe"
        );
    }

    const ARC: &str = "thebrowsercompany.arc_ttt1ap7aakyb4/arc.exe";

    #[test]
    fn a_program_at_the_root_of_its_package_is_kept_by_its_family() {
        assert_eq!(
            app_key(
                r"C:\Program Files\WindowsApps\TheBrowserCompany.Arc_1.128.0.436_x64__ttt1ap7aakyb4\Arc.exe"
            ),
            ARC
        );
        assert_eq!(
            app_key(
                r"C:\Program Files\WindowsApps\TheBrowserCompany.Arc_1.130.2.12_arm64__ttt1ap7aakyb4\Arc.exe"
            ),
            ARC,
            "an update keeps the key"
        );
        assert_eq!(
            app_key(
                r"C:\Users\someone\AppData\Local\Microsoft\WindowsApps\TheBrowserCompany.Arc_ttt1ap7aakyb4\Arc.exe"
            ),
            ARC,
            "its alias reads the same"
        );
    }

    #[test]
    fn a_key_saved_by_an_older_version_reads_as_today() {
        assert_eq!(
            current_key("thebrowsercompany.arc_1.120.0.1_x64__ttt1ap7aakyb4/arc.exe"),
            ARC
        );
        assert_eq!(
            current_key("microsoft.photos_1.0_neutral_~_8wekyb3d8bbwe/photos.exe"),
            "microsoft.photos_8wekyb3d8bbwe/photos.exe"
        );
        assert_eq!(current_key(ARC), ARC, "today's key stays as it is");
    }

    #[test]
    fn a_key_that_names_no_package_folder_stays_as_it_is() {
        for key in [
            "irfanview/i_view64.exe",
            "my_tools_v2__beta/tool.exe",
            "name__x64__pub/app.exe",
            "Microsoft.Windows.Photos_8wekyb3d8bbwe!App",
            "Fotos",
            "",
        ] {
            assert_eq!(current_key(key), key, "{key}");
        }
    }

    #[test]
    fn this_app_in_its_own_package_still_ends_in_its_program() {
        assert!(
            app_key(
                r"C:\Program Files\WindowsApps\rgdevment.tabear_2.15.0.0_x64__abcdefghijkm0\linkunbound-shell.exe"
            )
            .ends_with("linkunbound-shell.exe")
        );
    }
}
