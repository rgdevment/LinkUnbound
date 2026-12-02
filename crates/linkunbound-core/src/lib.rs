mod args;
mod binaries;
mod browser;
mod config;
mod detect;
pub mod fonts;
mod hostile;
mod i18n;
mod icons;
mod journal;
mod launch;
mod news;
mod prefs;
mod private;
mod report;
mod rule;
mod seen;
mod star;
mod store;
pub mod update;
mod url;

pub use args::{join as join_args, split as split_args};
pub use binaries::{
    BROWSERS, HUSHED, PREVIEW, RESIDENT, Registered, SETTINGS, link_handler, settings_binary,
    what_is_registered,
};
pub use browser::{
    Browser, KEYS, LaunchRefused, Profile, assigned_keys, merge, picker_keys, usable_key,
};
pub use config::{
    BrowserConfig, ConfigError, SCHEMA_VERSION, read_browsers, read_rules, write_browsers,
    write_rules,
};
pub use detect::{chromium_home_on_mac, chromium_home_on_windows, id_for, profiles_in};
pub use hostile::{as_file_name, disarm, is_remote};
pub use i18n::{Language, Strings};
pub use icons::{cached_icon, prune as prune_icons};
pub use journal::{JOURNAL, journal, note, scrubbed};
pub use launch::{Destination, LaunchError, open as launch, spawn_and_forget, where_ours_opens};
pub use news::{behind as news_behind, untold as untold_news};
pub use prefs::{Density, Locale, PickerPosition, PickerStyle, Preferences, TextSize, Theme};
pub use private::private_flag_for;
pub use report::{diagnostics, redact, yes_or_no};
pub use rule::{
    Origin, Replaced, Rule, RuleSet, Scope, Target, Why, file_type_named, is_public_suffix,
    same_name, site_of, visible, why_first,
};
pub use seen::{APPS_SEEN, SeenApp};
pub use star::{Asking, asking};
pub use store::{Store, StoreError, data_dir, seconds_now, unmarked};
pub use url::{
    OWN_SCHEME, document_named, host_for_rules, host_of, is_launchable, is_own_scheme,
    local_document_path, local_file_parts, local_file_type, local_web_file,
    local_web_file_extensions, looks_unresolved, normalise, unwrap_edge_protocol,
    unwrap_own_scheme, unwrap_safe_link,
};

#[cfg(test)]
mod tests {
    use super::host_of;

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
