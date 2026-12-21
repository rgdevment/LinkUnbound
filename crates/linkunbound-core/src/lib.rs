mod args;
mod binaries;
mod browser;
pub mod capture;
mod config;
mod detect;
pub mod fonts;
mod gecko;
mod guarded;
pub mod home;
mod hostile;
mod i18n;
mod icons;
pub mod journal;
mod launch;
pub mod manager;
mod news;
mod picture;
mod prefs;
mod private;
mod report;
mod rule;
pub mod runs;
mod scope;
mod seen;
mod shortcut;
mod star;
mod store;
pub mod update;
mod url;

/// What the person reads; what the system keeps (keys, folder, scheme, binaries) is named elsewhere.
pub const APP_NAME: &str = "tabear";

/// The name where it opens a title, such as a window's title bar; running text keeps [`APP_NAME`].
pub const APP_TITLE: &str = "Tabear";

/// `TABEAR_<name>` wins when set; `LINKUNBOUND_<name>`, its old name, still works when it is not.
#[must_use]
pub fn debug_switch(name: &str) -> bool {
    cfg!(debug_assertions) && switched(name, |var| std::env::var_os(var))
}

fn switched<V: AsRef<std::ffi::OsStr>>(name: &str, var: impl Fn(&str) -> Option<V>) -> bool {
    match var(&format!("TABEAR_{name}")) {
        Some(value) => {
            let value = value.as_ref().to_string_lossy();
            let value = value.trim();
            !matches!(value, "" | "0") && !value.eq_ignore_ascii_case("false")
        }
        None => var(&format!("LINKUNBOUND_{name}")).is_some(),
    }
}

pub use args::{join as join_args, split as split_args};
pub use binaries::{
    ACTIVATION_TOKEN, BROWSERS, HUSHED, PREVIEW, QUIT, RESIDENT, Registered, SETTINGS,
    activation_token_arg, activation_token_in, link_handler, settings_binary, what_is_registered,
};
pub use browser::{
    Browser, KEYS, LaunchRefused, Profile, assigned_keys, merge, picker_keys, usable_key,
};
pub use config::{
    BrowserConfig, ConfigError, SCHEMA_VERSION, read_browsers, read_rules, write_browsers,
    write_rules,
};
pub use detect::{
    ChromiumProfiles, chromium_exception_on_windows, chromium_home_for_bundle_id,
    chromium_home_on_linux, chromium_home_on_mac, chromium_home_on_windows, chromium_profiles_at,
    hand_added_chromium_profiles, id_for, profiles_in,
};
pub use gecko::{GeckoProfile, GeckoProfiles, gecko_profiles};
pub use guarded::{Consent, Guarded, guarded_on_mac, left_unread, macos_major};
pub use hostile::{as_file_name, disarm, is_remote};
pub use i18n::{Language, Strings};
pub use icons::{cached_icon, prune as prune_icons};
pub use journal::{JOURNAL, journal, note, routine, scrubbed, warn};
pub use launch::{Destination, LaunchError, open as launch, spawn_and_forget, where_ours_opens};
pub use news::{behind as news_behind, untold as untold_news};
pub use picture::readable_png;
pub use prefs::{Density, Locale, PickerPosition, PickerStyle, Preferences, TextSize, Theme};
pub use private::private_flag_for;
pub use report::{
    FORMAT as REPORT_FORMAT, Facts as ReportFacts, ISSUE_LIMIT, Veil, compose as compose_report,
    day_of, redact, up_said, update_said,
};
pub use rule::{
    Origin, Replaced, Rule, RuleSet, Scope, Target, Why, file_type_named, is_public_suffix,
    same_name, site_of, visible, why_first,
};
pub use seen::{APPS_SEEN, SeenApp};
pub use shortcut::{Claim, ShortcutWaits};
pub use star::{Asking, asking};
pub use store::{
    Store, StoreError, data_dir, own_dir, seconds_now, shared_home, store_dir, unmarked,
};
pub use url::{
    FORMER_SCHEME, OWN_SCHEME, OWN_SCHEMES, contains_address, document_named, ends_with_address,
    extension_of, first_folder_name_of, first_folder_of, host_for_rules, host_of, is_launchable,
    is_own_scheme, local_document_path, local_file_parts, local_file_type, local_web_file,
    local_web_file_extensions, looks_unresolved, normalise, piece_named, prefix_named,
    starts_with_address, unwrap_edge_protocol, unwrap_own_scheme, unwrap_safe_link,
};

#[cfg(test)]
mod tests {
    use super::{host_of, switched};

    fn env<'a>(set: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        move |var| {
            set.iter()
                .find(|(name, _)| *name == var)
                .map(|(_, value)| (*value).to_owned())
        }
    }

    #[test]
    fn a_debug_switch_answers_to_its_new_name_and_still_to_its_old_one() {
        assert!(!switched("NO_ACRYLIC", env(&[])));
        assert!(switched("NO_ACRYLIC", env(&[("TABEAR_NO_ACRYLIC", "1")])));
        assert!(switched(
            "NO_ACRYLIC",
            env(&[("LINKUNBOUND_NO_ACRYLIC", "1")])
        ));
        assert!(switched(
            "NO_ACRYLIC",
            env(&[("LINKUNBOUND_NO_ACRYLIC", "")])
        ));
    }

    #[test]
    fn the_new_name_wins_when_both_are_set() {
        for (new, on) in [("1", true), ("0", false), ("false", false), ("", false)] {
            let both = [("TABEAR_NO_ACRYLIC", new), ("LINKUNBOUND_NO_ACRYLIC", "1")];
            assert_eq!(
                switched("NO_ACRYLIC", env(&both)),
                on,
                "TABEAR_NO_ACRYLIC={new:?}"
            );
        }
    }

    #[test]
    fn a_host_is_lowercased_and_stripped_of_everything_around_it() {
        assert_eq!(
            host_of("https://GitHub.com/rgdevment").as_deref(),
            Some("github.com")
        );
        assert_eq!(
            host_of("https://example.com?q=1").as_deref(),
            Some("example.com")
        );
    }

    #[test]
    fn nothing_usable_yields_nothing() {
        assert!(host_of("not a url").is_none());
        assert!(host_of("https://").is_none());
    }

    /// WHATWG collapses the extra slash, so this is a host and the browser would
    /// treat it as one too. Agreeing with the browser is the whole point.
    #[test]
    fn an_extra_slash_is_read_the_way_a_browser_reads_it() {
        assert_eq!(host_of("https:///path").as_deref(), Some("path"));
    }
}
