use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Guarded {
    Unasked,
    Refused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Consent {
    Asked,
    Refused,
}

impl Consent {
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Asked => "asked",
            Self::Refused => "refused",
        }
    }

    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "asked" => Some(Self::Asked),
            "refused" => Some(Self::Refused),
            _ => None,
        }
    }
}

const GUARDED_BELOW_APPLICATION_SUPPORT: [&str; 4] = [
    "Google/Chrome",
    "BraveSoftware/Brave-Browser",
    "Microsoft Edge",
    "Firefox",
];

const FIRST_GUARDING_MACOS: u32 = 27;

/// From the Darwin release, which no SDK compatibility shim rewrites: Darwin 25 is macOS 26.
#[must_use]
pub fn macos_major(darwin_release: &str) -> Option<u32> {
    let darwin: u32 = darwin_release.trim().split('.').next()?.parse().ok()?;
    match darwin {
        20..=24 => Some(darwin - 9),
        25.. => Some(darwin + 1),
        _ => None,
    }
}

#[must_use]
pub fn guarded_on_mac(below: &str, major: Option<u32>) -> bool {
    let unknown_counts_as_guarding = major.is_none_or(|major| major >= FIRST_GUARDING_MACOS);
    unknown_counts_as_guarding
        && GUARDED_BELOW_APPLICATION_SUPPORT
            .iter()
            .any(|folder| folder.eq_ignore_ascii_case(below.trim_matches('/')))
}

/// A refusal holds on any folder: the system's list can grow before this one does.
#[must_use]
pub fn left_unread(guarded: bool, consent: Option<Consent>) -> Option<Guarded> {
    match consent {
        Some(Consent::Refused) => Some(Guarded::Refused),
        Some(Consent::Asked) => None,
        None => guarded.then_some(Guarded::Unasked),
    }
}

#[cfg(test)]
mod tests {
    use super::{Consent, Guarded, guarded_on_mac, left_unread, macos_major};

    #[test]
    fn the_macos_major_number_follows_from_the_darwin_release() {
        assert_eq!(macos_major("20.6.0"), Some(11));
        assert_eq!(macos_major("24.5.0"), Some(15));
        assert_eq!(macos_major("25.0.0"), Some(26));
        assert_eq!(macos_major("26.1.0\n"), Some(27));
        assert_eq!(macos_major("27"), Some(28));
        assert_eq!(macos_major("19.6.0"), None);
        assert_eq!(macos_major(""), None);
        assert_eq!(macos_major("beta"), None);
    }

    #[test]
    fn macos_27_guards_the_four_browser_folders_its_rules_name() {
        for folder in [
            "Google/Chrome",
            "BraveSoftware/Brave-Browser",
            "Microsoft Edge",
            "Firefox",
        ] {
            assert!(guarded_on_mac(folder, Some(27)), "{folder}");
            assert!(guarded_on_mac(folder, Some(28)), "{folder}");
        }
    }

    #[test]
    fn earlier_macos_guards_nothing() {
        assert!(!guarded_on_mac("Google/Chrome", Some(26)));
        assert!(!guarded_on_mac("Firefox", Some(15)));
    }

    #[test]
    fn a_version_that_could_not_be_read_is_taken_as_guarding() {
        assert!(guarded_on_mac("Firefox", None));
        assert!(!guarded_on_mac("Vivaldi", None));
    }

    #[test]
    fn other_channels_and_other_browsers_are_not_guarded() {
        for folder in [
            "Google/Chrome Beta",
            "Google/Chrome Canary",
            "BraveSoftware/Brave-Browser-Beta",
            "Microsoft Edge Dev",
            "Vivaldi",
            "Arc/User Data",
            "com.operasoftware.Opera",
            "zen",
            "Google",
        ] {
            assert!(!guarded_on_mac(folder, Some(27)), "{folder}");
        }
    }

    #[test]
    fn a_folder_is_matched_without_case_or_stray_slashes() {
        assert!(guarded_on_mac("google/chrome", Some(27)));
        assert!(guarded_on_mac("/Firefox/", Some(27)));
    }

    #[test]
    fn a_guarded_folder_waits_for_the_person_and_a_refused_one_for_them_again() {
        assert_eq!(left_unread(true, None), Some(Guarded::Unasked));
        assert_eq!(left_unread(true, Some(Consent::Asked)), None);
        assert_eq!(
            left_unread(true, Some(Consent::Refused)),
            Some(Guarded::Refused)
        );
    }

    #[test]
    fn an_unguarded_folder_is_read_until_macos_refuses_it() {
        assert_eq!(left_unread(false, None), None);
        assert_eq!(left_unread(false, Some(Consent::Asked)), None);
        assert_eq!(
            left_unread(false, Some(Consent::Refused)),
            Some(Guarded::Refused)
        );
    }

    #[test]
    fn a_consent_survives_the_store_and_nothing_else_is_taken_for_one() {
        for consent in [Consent::Asked, Consent::Refused] {
            assert_eq!(Consent::parse(consent.as_str()), Some(consent));
        }
        assert_eq!(Consent::parse(""), None);
        assert_eq!(Consent::parse("Asked"), None);
    }

    #[test]
    fn the_screen_gets_each_reason_as_a_plain_word() {
        assert_eq!(
            serde_json::to_string(&Guarded::Unasked).unwrap(),
            "\"unasked\""
        );
        assert_eq!(
            serde_json::to_string(&Guarded::Refused).unwrap(),
            "\"refused\""
        );
    }
}
