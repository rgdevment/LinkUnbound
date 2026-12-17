use super::*;
use serde_json::json;

const FEED: &[u8] = include_bytes!("../tests/feed/latest.json");
const SIGNED: &[u8] = include_bytes!("../tests/feed/latest.json.minisig2");
const WRONG_NAME: &[u8] = include_bytes!("../tests/feed/wrongname.minisig2");
const NO_APP: &[u8] = include_bytes!("../tests/feed/notabear.minisig2");
const OTHER_KEY: &[u8] = include_bytes!("../tests/feed/otherkey.minisig2");
const TAMPERED: &[u8] = include_bytes!("../tests/feed/tampered.json");
const KEY_A: &str = include_str!("../tests/feed/a.pub");
const KEY_B: &str = include_str!("../tests/feed/b.pub");
const ED25519_KEY: &str = include_str!("../tests/feed/ed25519.pub");
const ED25519: &[u8] = include_bytes!("../tests/feed/ed25519.minisig");

fn list(count: usize) -> Vec<String> {
    (0..count)
        .map(|n| format!("https://mirror{n}.example.org/update/"))
        .collect()
}

fn epoch(said: &str) -> u64 {
    seconds(said).expect("a valid stamp")
}

#[test]
fn a_feed_signed_with_the_right_key_and_naming_its_file_is_trusted() {
    assert!(trusted(FEED, SIGNED, &[KEY_A], "latest.json"));
}

#[test]
fn a_signature_for_another_file_name_is_not_trusted() {
    assert!(!trusted(FEED, SIGNED, &[KEY_A], "candidate.json"));
    assert!(!trusted(FEED, WRONG_NAME, &[KEY_A], "latest.json"));
    assert!(trusted(FEED, WRONG_NAME, &[KEY_A], "candidate.json"));
}

#[test]
fn an_ed25519_signature_is_not_trusted_even_from_a_listed_key() {
    assert!(!trusted(FEED, ED25519, &[ED25519_KEY], "latest.json"));
    assert!(!trusted(
        FEED,
        ED25519,
        &[ED25519_KEY, KEY_A],
        "latest.json"
    ));
}

#[test]
fn a_signature_that_does_not_name_tabear_is_not_trusted() {
    assert!(!trusted(FEED, NO_APP, &[KEY_A], "latest.json"));
}

#[test]
fn tampered_bytes_are_not_trusted() {
    assert!(!trusted(TAMPERED, SIGNED, &[KEY_A], "latest.json"));
}

#[test]
fn a_signature_from_a_key_that_is_not_listed_is_not_trusted() {
    assert!(!trusted(FEED, OTHER_KEY, &[KEY_A], "latest.json"));
    assert!(!trusted(FEED, SIGNED, &[KEY_B], "latest.json"));
}

#[test]
fn the_spare_key_in_a_two_key_list_trusts_its_own_signatures() {
    assert!(trusted(FEED, OTHER_KEY, &[KEY_A, KEY_B], "latest.json"));
    assert!(trusted(FEED, SIGNED, &[KEY_B, KEY_A], "latest.json"));
}

#[test]
fn garbage_empty_or_binary_signatures_are_not_trusted() {
    assert!(!trusted(FEED, b"not a signature", &[KEY_A], "latest.json"));
    assert!(!trusted(FEED, b"", &[KEY_A], "latest.json"));
    assert!(!trusted(FEED, &[0xff, 0xfe, 0x00], &[KEY_A], "latest.json"));
}

#[test]
fn no_keys_or_unreadable_keys_trust_nothing() {
    assert!(!trusted(FEED, SIGNED, &[], "latest.json"));
    assert!(!trusted(FEED, SIGNED, &["garbage"], "latest.json"));
    assert!(trusted(FEED, SIGNED, &["garbage", KEY_A], "latest.json"));
}

#[test]
fn an_https_base_without_extras_gets_a_closing_slash() {
    assert_eq!(
        address("https://example.org/update"),
        Some("https://example.org/update/".to_owned())
    );
    assert_eq!(
        address("https://example.org/update/"),
        Some("https://example.org/update/".to_owned())
    );
    assert_eq!(
        address("  https://example.org  "),
        Some("https://example.org/".to_owned())
    );
}

#[test]
fn an_address_with_a_port_login_query_or_fragment_is_refused() {
    for bad in [
        "http://example.org/update/",
        "ftp://example.org/update/",
        "https://example.org:8443/update/",
        "https://user@example.org/update/",
        "https://user:pass@example.org/update/",
        "https://example.org/update/?a=1",
        "https://example.org/update/#top",
        "file:///C:/update/",
        "nonsense",
        "",
        "   ",
    ] {
        assert_eq!(address(bad), None, "{bad}");
    }
}

#[test]
fn an_address_longer_than_two_hundred_characters_is_refused() {
    let at_the_limit = format!("https://example.org/{}/", "a".repeat(200 - 21));
    assert_eq!(at_the_limit.len(), 200);
    assert_eq!(address(&at_the_limit), Some(at_the_limit));
    let over = format!("https://example.org/{}/", "a".repeat(200));
    assert_eq!(address(&over), None);
}

#[test]
fn our_own_bases_are_always_asked_and_the_signed_extras_only_when_signed() {
    let ours: Vec<String> = BASES.iter().map(|one| (*one).to_owned()).collect();
    assert_eq!(sources(None, &[], true), ours);
    assert_eq!(sources(None, &[], false), ours);
    assert_eq!(
        sources(
            Some("https://own.example.org/u"),
            &["https://x.example.org/".to_owned()],
            false
        ),
        ours
    );
}

#[test]
fn the_own_source_goes_first_and_announced_ones_go_last_when_signed() {
    let all = sources(
        Some("https://own.example.org/u"),
        &["https://x.example.org/".to_owned()],
        true,
    );
    assert_eq!(all.len(), 5);
    assert_eq!(all[0], "https://own.example.org/u/");
    assert_eq!(all[1..4], BASES.map(str::to_owned));
    assert_eq!(all[4], "https://x.example.org/");
}

#[test]
fn an_invalid_own_source_and_invalid_announcements_are_dropped() {
    let all = sources(
        Some("http://own.example.org/"),
        &["nonsense".to_owned(), "https://x.example.org:9/".to_owned()],
        true,
    );
    assert_eq!(all.len(), BASES.len());
}

#[test]
fn a_source_repeated_anywhere_is_asked_once() {
    let all = sources(
        Some(BASES[1]),
        &[BASES[0].to_owned(), list(1)[0].clone(), list(1)[0].clone()],
        true,
    );
    assert_eq!(all.len(), 4);
    assert_eq!(all[0], BASES[1]);
    assert_eq!(all.iter().filter(|one| *one == BASES[1]).count(), 1);
}

#[test]
fn at_most_eight_announced_sources_are_followed() {
    let all = sources(None, &list(12), true);
    assert_eq!(all.len(), BASES.len() + 8);
    assert_eq!(all.last().map(String::as_str), Some(list(8)[7].as_str()));
}

#[test]
fn stamps_have_one_strict_shape() {
    assert!(stamp("2026-12-17T10:20:30Z"));
    for bad in [
        "",
        "2026-12-17",
        "2026-12-17T10:20:30",
        "2026-12-17 10:20:30Z",
        "2026-12-17T10:20:30+00:00",
        "2026-12-17T10:20:30.000Z",
        "2026-12-17t10:20:30Z",
        "2026-12-17T10:20:30z",
        " 2026-12-17T10:20:30Z",
        "2026-12-17T10:20:30Z ",
        "26-12-17T10:20:30Z",
        "2026-1x-17T10:20:30Z",
        "２０２６-12-17T10:20:30Z",
    ] {
        assert!(!stamp(bad), "{bad:?}");
    }
}

#[test]
fn out_of_range_fields_are_not_stamps() {
    for bad in [
        "2026-00-10T00:00:00Z",
        "2026-13-10T00:00:00Z",
        "2026-12-00T00:00:00Z",
        "2026-12-32T00:00:00Z",
        "2026-04-31T00:00:00Z",
        "2026-12-10T24:00:00Z",
        "2026-12-10T00:60:00Z",
        "2026-12-10T00:00:60Z",
        "1969-12-31T23:59:59Z",
    ] {
        assert!(!stamp(bad), "{bad}");
    }
    assert!(stamp("2026-12-31T23:59:59Z"));
}

#[test]
fn leap_days_exist_only_in_leap_years() {
    assert!(stamp("2024-02-29T00:00:00Z"));
    assert!(!stamp("2023-02-29T00:00:00Z"));
    assert!(!stamp("1900-02-29T00:00:00Z"));
    assert!(stamp("2000-02-29T00:00:00Z"));
    assert!(!stamp("2100-02-29T00:00:00Z"));
    assert!(!stamp("2024-02-30T00:00:00Z"));
}

#[test]
fn stamps_become_the_seconds_since_the_epoch() {
    assert_eq!(seconds("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(seconds("1970-01-01T00:00:01Z"), Some(1));
    assert_eq!(seconds("1970-01-02T00:00:00Z"), Some(86_400));
    assert_eq!(seconds("2000-02-29T00:00:00Z"), Some(951_782_400));
    assert_eq!(seconds("2024-02-29T00:00:00Z"), Some(1_709_164_800));
    assert_eq!(seconds("2026-12-08T00:00:00Z"), Some(1_796_688_000));
    assert_eq!(seconds("2026-12-08T01:02:03Z"), Some(1_796_688_000 + 3723));
    assert_eq!(
        seconds("2024-03-01T00:00:00Z"),
        Some(1_709_164_800 + 86_400)
    );
}

#[test]
fn a_feed_older_than_the_floor_or_undated_is_passed() {
    let now = epoch("2026-12-17T00:00:00Z");
    assert_eq!(weigh(None, None, now), Weighed::Passed);
    assert_eq!(
        weigh(Some("2026-01-01T00:00:00Z"), None, now),
        Weighed::Passed
    );
    assert_eq!(weigh(None, Some("yesterday"), now), Weighed::Passed);
    assert_eq!(weigh(None, Some("2026-12-10"), now), Weighed::Passed);
    assert_eq!(
        weigh(
            Some("2026-12-01T00:00:00Z"),
            Some("2026-11-30T23:59:59Z"),
            now
        ),
        Weighed::Passed
    );
}

#[test]
fn a_feed_newer_than_the_floor_is_enough_however_old() {
    let now = epoch("2026-12-17T00:00:00Z");
    assert_eq!(
        weigh(
            Some("2025-01-01T00:00:00Z"),
            Some("2025-01-01T00:00:01Z"),
            now
        ),
        Weighed::Enough
    );
    assert_eq!(
        weigh(None, Some("2020-01-01T00:00:00Z"), now),
        Weighed::Enough
    );
}

#[test]
fn a_feed_as_old_as_the_floor_is_kept_unless_it_is_recent() {
    let now = epoch("2026-12-17T00:00:00Z");
    assert_eq!(
        weigh(
            Some("2026-06-01T00:00:00Z"),
            Some("2026-06-01T00:00:00Z"),
            now
        ),
        Weighed::Kept
    );
    assert_eq!(
        weigh(
            Some("2026-12-10T00:00:00Z"),
            Some("2026-12-10T00:00:00Z"),
            now
        ),
        Weighed::Enough
    );
}

#[test]
fn the_recent_window_is_thirty_days_exclusive() {
    let floor = "2026-11-17T00:00:00Z";
    let now = epoch("2026-12-17T00:00:00Z");
    assert_eq!(weigh(Some(floor), Some(floor), now), Weighed::Kept);
    assert_eq!(weigh(Some(floor), Some(floor), now - 1), Weighed::Enough);
}

#[test]
fn a_feed_dated_after_now_counts_as_recent() {
    let now = epoch("2026-12-17T00:00:00Z");
    let future = "2027-01-01T00:00:00Z";
    assert_eq!(weigh(Some(future), Some(future), now), Weighed::Enough);
}

#[test]
fn announced_is_absent_when_the_feed_does_not_say() {
    assert_eq!(announced(&json!({})), None);
    assert_eq!(
        announced(&json!({ "feeds": "https://x.example.org/" })),
        None
    );
    assert_eq!(announced(&json!({ "feeds": null })), None);
    assert_eq!(announced(&json!([])), None);
}

#[test]
fn announced_keeps_only_valid_addresses_and_may_be_empty() {
    assert_eq!(announced(&json!({ "feeds": [] })), Some(vec![]));
    assert_eq!(
        announced(&json!({
            "feeds": [
                "https://a.example.org/u",
                7,
                null,
                "http://b.example.org/",
                "https://c.example.org:81/",
                "https://d.example.org/"
            ]
        })),
        Some(vec![
            "https://a.example.org/u/".to_owned(),
            "https://d.example.org/".to_owned()
        ])
    );
}

#[test]
fn announced_is_capped_at_eight() {
    let many: Vec<String> = list(12);
    let said = announced(&json!({ "feeds": many })).expect("announced");
    assert_eq!(said, list(8));
}

#[test]
fn the_published_date_never_goes_back() {
    let was = Vouched {
        published: Some("2026-12-10T00:00:00Z".to_owned()),
        feeds: vec![],
    };
    let older = settled(&was, "2026-11-01T00:00:00Z", &json!({}));
    assert_eq!(older.published.as_deref(), Some("2026-12-10T00:00:00Z"));
    let newer = settled(&was, "2026-12-12T00:00:00Z", &json!({}));
    assert_eq!(newer.published.as_deref(), Some("2026-12-12T00:00:00Z"));
    let same = settled(&was, "2026-12-10T00:00:00Z", &json!({}));
    assert_eq!(same.published.as_deref(), Some("2026-12-10T00:00:00Z"));
}

#[test]
fn a_first_vouched_feed_sets_the_date() {
    let first = settled(&Vouched::default(), "2026-12-12T00:00:00Z", &json!({}));
    assert_eq!(first.published.as_deref(), Some("2026-12-12T00:00:00Z"));
}

#[test]
fn the_feeds_change_only_when_the_feed_announces_them() {
    let was = Vouched {
        published: None,
        feeds: vec!["https://old.example.org/".to_owned()],
    };
    let silent = settled(&was, "2026-12-12T00:00:00Z", &json!({ "version": "1" }));
    assert_eq!(silent.feeds, was.feeds);
    let replaced = settled(
        &was,
        "2026-12-12T00:00:00Z",
        &json!({ "feeds": ["https://new.example.org/"] }),
    );
    assert_eq!(replaced.feeds, vec!["https://new.example.org/".to_owned()]);
    let emptied = settled(&was, "2026-12-12T00:00:00Z", &json!({ "feeds": [] }));
    assert!(emptied.feeds.is_empty());
}

#[test]
fn channels_go_channel_by_channel_over_every_source() {
    let sources = vec!["https://a/".to_owned(), "https://b/".to_owned()];
    assert_eq!(
        channels(&[CANDIDATE, LATEST], &sources),
        vec![
            ("https://a/".to_owned(), CANDIDATE),
            ("https://b/".to_owned(), CANDIDATE),
            ("https://a/".to_owned(), LATEST),
            ("https://b/".to_owned(), LATEST),
        ]
    );
}

#[test]
fn unknown_channels_are_dropped_and_no_sources_means_no_asks() {
    let sources = vec!["https://a/".to_owned()];
    assert_eq!(
        channels(&["nightly.json", LATEST, "../latest.json"], &sources),
        vec![("https://a/".to_owned(), LATEST)]
    );
    assert!(channels(&[LATEST], &[]).is_empty());
    assert!(channels(&[], &sources).is_empty());
}

#[test]
fn a_channel_naming_the_wanted_version_offers_it() {
    assert_eq!(
        offering(br#"{"version":"2.0.0","x":1}"#, "2.0.0"),
        Channel::Offers(json!({ "version": "2.0.0", "x": 1 }))
    );
}

#[test]
fn a_channel_naming_another_version_or_none_is_elsewhere() {
    assert_eq!(
        offering(br#"{"version":"2.1.0"}"#, "2.0.0"),
        Channel::Elsewhere
    );
    assert_eq!(offering(br#"{}"#, "2.0.0"), Channel::Elsewhere);
    assert_eq!(offering(br#"{"version":2}"#, "2.0.0"), Channel::Elsewhere);
    assert_eq!(offering(b"[]", "2.0.0"), Channel::Elsewhere);
}

#[test]
fn a_channel_that_is_not_json_is_unsigned() {
    assert_eq!(offering(b"nonsense", "2.0.0"), Channel::Unsigned);
    assert_eq!(offering(b"", "2.0.0"), Channel::Unsigned);
    assert_eq!(offering(&[0xff, 0xfe], "2.0.0"), Channel::Unsigned);
}

#[test]
fn any_channel_that_moved_on_settles_it_whatever_else_was_heard() {
    assert_eq!(gone_or_failed(&[Channel::Elsewhere]), Ok(()));
    assert_eq!(
        gone_or_failed(&[Channel::Unreached, Channel::Unsigned, Channel::Elsewhere]),
        Ok(())
    );
}

#[test]
fn hearing_nothing_at_all_is_offline() {
    assert_eq!(gone_or_failed(&[]), Err("updateOffline"));
    assert_eq!(
        gone_or_failed(&[Channel::Unreached, Channel::Unreached]),
        Err("updateOffline")
    );
}

#[test]
fn hearing_something_that_does_not_settle_it_is_a_failure() {
    assert_eq!(gone_or_failed(&[Channel::Unsigned]), Err("updateFailed"));
    assert_eq!(
        gone_or_failed(&[Channel::Unreached, Channel::Unsigned]),
        Err("updateFailed")
    );
    assert_eq!(
        gone_or_failed(&[Channel::Offers(json!({}))]),
        Err("updateFailed")
    );
}

#[test]
fn github_is_asked_even_after_the_walk_has_run_out_of_time() {
    let long_ago = Instant::now()
        .checked_sub(Duration::from_secs(60))
        .expect("a minute ago");
    assert!(!out_of_time(long_ago, BASES[2]));
    assert!(out_of_time(long_ago, BASES[0]));
    assert!(out_of_time(long_ago, "https://mirror.example.org/update/"));
}

#[test]
fn no_source_is_out_of_time_while_the_walk_is_young() {
    assert!(!out_of_time(Instant::now(), BASES[0]));
    assert!(!out_of_time(
        Instant::now(),
        "https://mirror.example.org/update/"
    ));
}

const MANIFEST_KEY: &str = include_str!("../tests/feed/manifest.pub");
const NEW: &[u8] = include_bytes!("../tests/feed/new/release-manifest.json");
const NEW_SIGNED: &[u8] = include_bytes!("../tests/feed/new/release-manifest.json.minisig2");
const OLD: &[u8] = include_bytes!("../tests/feed/old/release-manifest.json");
const OLD_SIGNED: &[u8] = include_bytes!("../tests/feed/old/release-manifest.json.minisig2");

fn serve(files: Vec<(&'static str, &'static [u8])>) -> String {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind("127.0.0.1:0").expect("a local port");
    let at = listener.local_addr().expect("an address");
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            let _ = BufReader::new(&stream).read_line(&mut line);
            let path = line.split_whitespace().nth(1).unwrap_or("/");
            let path = path.split('?').next().unwrap_or(path);
            let found = files.iter().find(|(name, _)| *name == path);
            let mut out = &stream;
            let _ = match found {
                Some((_, body)) => out
                    .write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            body.len()
                        )
                        .as_bytes(),
                    )
                    .and_then(|()| out.write_all(body)),
                None => out.write_all(
                    b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
                ),
            };
        }
    });
    format!("http://{at}/")
}

fn local_feed() -> String {
    serve(vec![
        ("/new/release-manifest.json", NEW),
        ("/new/release-manifest.json.minisig2", NEW_SIGNED),
        ("/old/release-manifest.json", OLD),
        ("/old/release-manifest.json.minisig2", OLD_SIGNED),
        ("/forged/release-manifest.json", NEW),
        ("/forged/release-manifest.json.minisig2", OLD_SIGNED),
        ("/unsigned/release-manifest.json", NEW),
    ])
}

fn client() -> reqwest::blocking::Client {
    crate::update::client().expect("a client")
}

#[test]
fn a_local_feed_signed_with_slh_dsa_reads_through_and_a_forged_one_does_not() {
    let root = local_feed();
    let keys = [MANIFEST_KEY];
    let read = |base: &str| read_signed(&client(), &format!("{root}{base}"), MANIFEST, &keys);

    assert!(matches!(read("new/"), Answer::Said(said) if said == NEW));
    assert!(matches!(read("forged/"), Answer::Unsigned));
    assert!(matches!(read("unsigned/"), Answer::Unreached));
    assert!(matches!(read("missing/"), Answer::Unreached));
    assert!(matches!(
        read_signed(&client(), &format!("{root}new/"), MANIFEST, &[KEY_A]),
        Answer::Unsigned
    ));
}

#[test]
fn the_walk_skips_what_does_not_verify_and_takes_the_first_newer_than_the_floor() {
    let root = local_feed();
    let sources: Vec<String> = ["missing/", "forged/", "unsigned/", "old/", "new/"]
        .iter()
        .map(|one| format!("{root}{one}"))
        .collect();

    let first = walk(&client(), &sources, &[MANIFEST_KEY], None, false).expect("a feed");
    assert_eq!(
        first.published, "2026-11-01T12:00:00Z",
        "no floor: the first that verifies"
    );

    let floored = walk(
        &client(),
        &sources,
        &[MANIFEST_KEY],
        Some("2026-12-01T00:00:00Z"),
        false,
    )
    .expect("a feed");
    assert_eq!(
        floored.published, "2026-12-17T12:00:00Z",
        "older than the floor is passed"
    );
    assert_eq!(
        announced(&floored.read),
        Some(vec!["https://mirror.example.org/update/".to_owned()])
    );

    let everywhere = walk(&client(), &sources, &[MANIFEST_KEY], None, true).expect("a feed");
    assert_eq!(
        everywhere.published, "2026-12-17T12:00:00Z",
        "asked everywhere, the newest"
    );

    assert!(
        walk(
            &client(),
            &sources,
            &[MANIFEST_KEY],
            Some("2026-12-18T00:00:00Z"),
            true
        )
        .is_none(),
        "nothing at or past the floor is nothing believed"
    );
    assert!(walk(&client(), &sources, &[KEY_A], None, true).is_none());
}
