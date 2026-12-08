mod launching;
mod local_files;

use crate::{Facts, Folders, System};
use std::ffi::OsString;
use std::path::PathBuf;

impl Facts for System {
    const EXE_SUFFIX: &'static str = ".exe";
    const FALLBACK_FONT: &'static str = "Segoe UI";
    const LOCKS_OPEN_FILES: bool = true;
}

impl Folders for System {
    fn data_base(&self) -> Option<PathBuf> {
        data_base_in(|name| std::env::var_os(name))
    }

    fn shared_base(&self) -> Option<PathBuf> {
        shared_base_in(|name| std::env::var_os(name))
    }
}

fn named(said: Option<OsString>) -> Option<PathBuf> {
    said.filter(|said| !said.is_empty()).map(PathBuf::from)
}

fn data_base_in(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    named(env("LOCALAPPDATA")).or_else(|| named(env("APPDATA")))
}

/// The profile itself: a Store build's writes under `AppData` land in its package, and those
/// outside it land where they say, so a folder here is the one both builds see.
fn shared_base_in(env: impl Fn(&str) -> Option<OsString>) -> Option<PathBuf> {
    named(env("USERPROFILE")).filter(|profile| profile.is_absolute())
}

#[cfg(test)]
mod tests {
    use super::{data_base_in, shared_base_in};
    use crate::fake::{self, WindowsLike};
    use crate::{Facts, System};
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<OsString> + use<> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(k, _)| k == name)
                .map(|(_, v)| OsString::from(v))
        }
    }

    #[test]
    fn the_facts_are_those_of_windows_and_of_its_double() {
        assert_eq!(<System as Facts>::EXE_SUFFIX, ".exe");
        assert_eq!(<System as Facts>::FALLBACK_FONT, "Segoe UI");
        const { assert!(<System as Facts>::LOCKS_OPEN_FILES) };
        assert_eq!(
            <System as Facts>::EXE_SUFFIX,
            <fake::System<WindowsLike> as Facts>::EXE_SUFFIX
        );
        assert_eq!(
            <System as Facts>::FALLBACK_FONT,
            <fake::System<WindowsLike> as Facts>::FALLBACK_FONT
        );
        assert_eq!(
            <System as Facts>::LOCKS_OPEN_FILES,
            <fake::System<WindowsLike> as Facts>::LOCKS_OPEN_FILES
        );
    }

    #[test]
    fn the_data_goes_under_the_local_app_data() {
        let local = r"C:\Users\ana\AppData\Local";
        let both = env(&[
            ("LOCALAPPDATA", local),
            ("APPDATA", r"C:\Users\ana\AppData\Roaming"),
        ]);
        assert_eq!(data_base_in(both), Some(PathBuf::from(local)));
    }

    #[test]
    fn without_the_local_app_data_the_roaming_one_takes_its_place() {
        let roaming = r"C:\Users\ana\AppData\Roaming";
        assert_eq!(
            data_base_in(env(&[("LOCALAPPDATA", ""), ("APPDATA", roaming)])),
            Some(PathBuf::from(roaming))
        );
        assert_eq!(data_base_in(env(&[])), None);
    }

    #[test]
    fn the_shared_folder_goes_in_the_profile_and_nowhere_else() {
        let profile = r"C:\Users\ana";
        assert_eq!(
            shared_base_in(env(&[("USERPROFILE", profile)])),
            Some(PathBuf::from(profile))
        );
        assert_eq!(shared_base_in(env(&[("USERPROFILE", "")])), None);
        assert_eq!(shared_base_in(env(&[("USERPROFILE", "ana")])), None);
        assert_eq!(
            shared_base_in(env(&[("HOME", profile)])),
            None,
            "HOME is not the Windows profile"
        );
    }
}
