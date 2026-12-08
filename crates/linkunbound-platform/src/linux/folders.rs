use crate::{Folders, System};
use std::ffi::OsString;
use std::path::PathBuf;

impl Folders for System {
    fn data_base(&self) -> Option<PathBuf> {
        data_home(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))
    }
}

/// The XDG Base Directory spec holds a relative or empty `XDG_DATA_HOME` invalid.
fn data_home(xdg_data_home: Option<OsString>, home: Option<OsString>) -> Option<PathBuf> {
    let absolute = |value: Option<OsString>| value.map(PathBuf::from).filter(|p| p.is_absolute());
    absolute(xdg_data_home).or_else(|| absolute(home).map(|home| home.join(".local").join("share")))
}

#[cfg(test)]
mod tests {
    use super::data_home;
    use crate::{Folders, System};
    use std::ffi::OsString;
    use std::path::PathBuf;

    fn os(value: &str) -> Option<OsString> {
        Some(OsString::from(value))
    }

    #[test]
    fn an_absolute_xdg_data_home_wins_over_home() {
        assert_eq!(
            data_home(os("/data"), os("/home/user")),
            Some(PathBuf::from("/data"))
        );
    }

    #[test]
    fn an_empty_xdg_data_home_falls_back_to_home_local_share() {
        assert_eq!(
            data_home(os(""), os("/home/user")),
            Some(PathBuf::from("/home/user/.local/share"))
        );
    }

    #[test]
    fn a_relative_xdg_data_home_falls_back_to_home_local_share() {
        assert_eq!(
            data_home(os("data"), os("/home/user")),
            Some(PathBuf::from("/home/user/.local/share"))
        );
    }

    #[test]
    fn a_missing_xdg_data_home_falls_back_to_home_local_share() {
        assert_eq!(
            data_home(None, os("/home/user")),
            Some(PathBuf::from("/home/user/.local/share"))
        );
    }

    #[test]
    fn a_relative_home_without_a_valid_xdg_data_home_gives_nothing() {
        assert_eq!(data_home(None, os("home/user")), None);
        assert_eq!(data_home(os("data"), os("home/user")), None);
    }

    #[test]
    fn an_empty_home_without_a_valid_xdg_data_home_gives_nothing() {
        assert_eq!(data_home(None, os("")), None);
        assert_eq!(data_home(os(""), os("")), None);
    }

    #[test]
    fn no_xdg_data_home_and_no_home_gives_nothing() {
        assert_eq!(data_home(None, None), None);
    }

    #[test]
    fn the_system_data_base_follows_the_environment_and_leaves_the_app_folder_to_the_core() {
        let base = System.data_base();
        assert_eq!(
            base,
            data_home(std::env::var_os("XDG_DATA_HOME"), std::env::var_os("HOME"))
        );
        if let Some(base) = base {
            assert!(base.is_absolute());
            assert!(!base.ends_with("LinkUnbound"));
        }
    }
}
