use linkunbound_core::update::Vouched;
use std::io::Read;
use std::path::Path;
use std::time::{Duration, Instant};

pub const BASES: [&str; 3] = [
    "https://www.tabear.app/update/",
    "https://rgment.dev/update/tabear/",
    "https://raw.githubusercontent.com/rgment-dev/LinkUnbound/manifest/",
];

const LAST_RESORT: &str = BASES[2];

pub const MANIFEST: &str = "release-manifest.json";
pub const LATEST: &str = "latest.json";
pub const CANDIDATE: &str = "candidate.json";

const READ_AT_MOST: u64 = 32 * 1024;
const SIGNATURE: &str = "minisig2";
/// SLH-DSA alone: an Ed25519 key, even one listed by mistake, never vouches for the feed.
const SLH_DSA: &str = "U0";
const ANNOUNCED_AT_MOST: usize = 8;
const ADDRESS_AT_MOST: usize = 200;
const BUDGET: Duration = Duration::from_secs(20);
/// Past this age the walk goes on asking, so a taken-over domain repeating the last feed cannot hold a copy back.
const RECENT: u64 = 30 * 24 * 60 * 60;

#[must_use]
pub fn keys() -> Vec<&'static str> {
    [
        option_env!("TABEAR_FEED_KEY"),
        option_env!("TABEAR_FEED_SPARE"),
    ]
    .into_iter()
    .flatten()
    .map(str::trim)
    .filter(|key| key.starts_with(SLH_DSA))
    .collect()
}

#[must_use]
pub fn signed() -> bool {
    !keys().is_empty()
}

/// The trusted comment is signed too, so naming the file and the app stops a signature standing in for another.
#[must_use]
pub fn trusted(said: &[u8], signature: &[u8], keys: &[&str], name: &str) -> bool {
    let Ok(signature) = std::str::from_utf8(signature) else {
        return false;
    };
    let Ok(signature) = minisign_verify::Signature::decode(signature) else {
        return false;
    };
    let named = format!("file:{name}");
    let verified = keys
        .iter()
        .filter(|key| key.starts_with(SLH_DSA))
        .filter_map(|key| minisign_verify::PublicKey::from_base64(key).ok())
        .any(|key| key.verify(said, &signature, false).is_ok());
    let words: Vec<&str> = signature.trusted_comment().split_whitespace().collect();
    verified && words.contains(&named.as_str()) && words.contains(&"tabear")
}

#[must_use]
pub fn address(said: &str) -> Option<String> {
    let said = said.trim();
    if said.is_empty() || said.len() > ADDRESS_AT_MOST {
        return None;
    }
    let mut at = said.parse::<url::Url>().ok()?;
    let plain = at.scheme() == "https"
        && at.host_str().is_some_and(|host| !host.is_empty())
        && at.port().is_none()
        && at.username().is_empty()
        && at.password().is_none()
        && at.query().is_none()
        && at.fragment().is_none();
    if !plain {
        return None;
    }
    if !at.path().ends_with('/') {
        let folder = format!("{}/", at.path());
        at.set_path(&folder);
    }
    Some(at.to_string())
}

#[must_use]
pub fn sources(own: Option<&str>, announced: &[String], signed: bool) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    let mut add = |one: String| {
        if !all.contains(&one) {
            all.push(one);
        }
    };
    if signed && let Some(own) = own.and_then(address) {
        add(own);
    }
    for base in BASES {
        add(base.to_owned());
    }
    if signed {
        for one in announced
            .iter()
            .filter_map(|one| address(one))
            .take(ANNOUNCED_AT_MOST)
        {
            add(one);
        }
    }
    all
}

#[must_use]
pub fn stamp(said: &str) -> bool {
    seconds(said).is_some()
}

const fn leap(year: u64) -> bool {
    (year.is_multiple_of(4) && !year.is_multiple_of(100)) || year.is_multiple_of(400)
}

#[must_use]
pub fn seconds(said: &str) -> Option<u64> {
    let bytes = said.as_bytes();
    let shape = b"dddd-dd-ddTdd:dd:ddZ";
    let fits = bytes.len() == shape.len()
        && bytes.iter().zip(shape).all(|(one, want)| match want {
            b'd' => one.is_ascii_digit(),
            other => one == other,
        });
    if !fits {
        return None;
    }
    let number = |from: usize, to: usize| -> u64 {
        bytes[from..to]
            .iter()
            .fold(0, |sum, digit| sum * 10 + u64::from(digit - b'0'))
    };
    let (year, month, day) = (number(0, 4), number(5, 7), number(8, 10));
    let (hour, minute, second) = (number(11, 13), number(14, 16), number(17, 19));
    let days_in = [
        31,
        if leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let month_index = usize::try_from(month).ok()?.checked_sub(1)?;
    let fits_month = *days_in.get(month_index)?;
    if year < 1970 || day == 0 || day > fits_month || hour > 23 || minute > 59 || second > 59 {
        return None;
    }
    let before: u64 = (1970..year)
        .map(|one| if leap(one) { 366 } else { 365 })
        .sum();
    let this_year: u64 = days_in[..month_index].iter().sum();
    Some(((before + this_year + day - 1) * 24 + hour) * 3600 + minute * 60 + second)
}

#[must_use]
pub fn announced(read: &serde_json::Value) -> Option<Vec<String>> {
    let listed = read.get("feeds")?.as_array()?;
    Some(
        listed
            .iter()
            .filter_map(serde_json::Value::as_str)
            .filter_map(address)
            .take(ANNOUNCED_AT_MOST)
            .collect(),
    )
}

#[must_use]
pub fn settled(was: &Vouched, published: &str, read: &serde_json::Value) -> Vouched {
    let newest = was
        .published
        .as_deref()
        .filter(|kept| *kept > published)
        .unwrap_or(published);
    Vouched {
        published: Some(newest.to_owned()),
        feeds: announced(read).unwrap_or_else(|| was.feeds.clone()),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Believed {
    pub said: String,
    pub published: String,
    pub read: serde_json::Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Weighed {
    Passed,
    Kept,
    Enough,
}

#[must_use]
pub fn weigh(floor: Option<&str>, published: Option<&str>, now: u64) -> Weighed {
    let Some(published) = published.filter(|one| stamp(one)) else {
        return Weighed::Passed;
    };
    if floor.is_some_and(|floor| published < floor) {
        return Weighed::Passed;
    }
    let newer = floor.is_none_or(|floor| published > floor);
    let recent = seconds(published).is_some_and(|at| now.saturating_sub(at) < RECENT);
    if newer || recent {
        Weighed::Enough
    } else {
        Weighed::Kept
    }
}

pub enum Answer {
    Unreached,
    Unsigned,
    Said(Vec<u8>),
}

fn asked(client: &reqwest::blocking::Client, url: &str) -> Option<Vec<u8>> {
    let answer = client.get(url).send().ok()?;
    if !answer.status().is_success() {
        return None;
    }
    let mut held = Vec::new();
    answer.take(READ_AT_MOST + 1).read_to_end(&mut held).ok()?;
    (held.len() as u64 <= READ_AT_MOST).then_some(held)
}

pub fn read_signed(
    client: &reqwest::blocking::Client,
    base: &str,
    name: &str,
    keys: &[&str],
) -> Answer {
    let url = format!("{base}{name}");
    if keys.is_empty() {
        return asked(client, &url).map_or(Answer::Unreached, Answer::Said);
    }
    let past_the_cache = format!("?at={}", crate::update::now());
    let mut silent = Answer::Unreached;
    for past in ["", past_the_cache.as_str()] {
        let Some(said) = asked(client, &format!("{url}{past}")) else {
            return silent;
        };
        let Some(signature) = asked(client, &format!("{url}.{SIGNATURE}{past}")) else {
            return silent;
        };
        if trusted(&said, &signature, keys, name) {
            return Answer::Said(said);
        }
        silent = Answer::Unsigned;
    }
    Answer::Unsigned
}

#[must_use]
pub fn manifest(dir: &Path, own: Option<&str>, everywhere: bool) -> Option<String> {
    let client = crate::update::client()?;
    let keys = keys();
    let was = linkunbound_core::update::vouched(dir);
    let sources = sources(own, &was.feeds, !keys.is_empty());
    let best = walk(
        &client,
        &sources,
        &keys,
        was.published.as_deref(),
        everywhere,
    )?;
    if !keys.is_empty() {
        let now_kept = linkunbound_core::update::vouched(dir);
        linkunbound_core::update::vouch(dir, &settled(&now_kept, &best.published, &best.read));
    }
    Some(best.said)
}

#[must_use]
pub fn walk(
    client: &reqwest::blocking::Client,
    sources: &[String],
    keys: &[&str],
    floor: Option<&str>,
    everywhere: bool,
) -> Option<Believed> {
    let began = Instant::now();
    let mut best: Option<Believed> = None;
    for base in sources {
        if out_of_time(began, base) {
            continue;
        }
        let Answer::Said(said) = read_signed(client, base, MANIFEST, keys) else {
            continue;
        };
        let Ok(text) = String::from_utf8(said) else {
            continue;
        };
        let Ok(read) = serde_json::from_str::<serde_json::Value>(&text) else {
            continue;
        };
        if keys.is_empty() {
            return Some(Believed {
                said: text,
                published: String::new(),
                read,
            });
        }
        let published = read.get("published").and_then(serde_json::Value::as_str);
        let weighed = weigh(floor, published, crate::update::now());
        if weighed == Weighed::Passed {
            continue;
        }
        let published = published.unwrap_or_default().to_owned();
        if best.as_ref().is_none_or(|kept| published > kept.published) {
            best = Some(Believed {
                said: text,
                published,
                read,
            });
        }
        if weighed == Weighed::Enough && !everywhere {
            break;
        }
    }
    best
}

#[must_use]
pub fn channels(wanted: &[&str], sources: &[String]) -> Vec<(String, &'static str)> {
    wanted
        .iter()
        .filter_map(|channel| [LATEST, CANDIDATE].into_iter().find(|one| one == channel))
        .flat_map(|channel| sources.iter().map(move |base| (base.clone(), channel)))
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Channel {
    Unreached,
    Unsigned,
    Offers(serde_json::Value),
    Elsewhere,
}

#[must_use]
pub fn vouched_channel(base: &str, channel: &str, want: &str) -> Channel {
    let Some(client) = crate::update::client() else {
        return Channel::Unreached;
    };
    match read_signed(&client, base, channel, &keys()) {
        Answer::Unreached => Channel::Unreached,
        Answer::Unsigned => Channel::Unsigned,
        Answer::Said(said) => offering(&said, want),
    }
}

#[must_use]
pub fn offering(said: &[u8], want: &str) -> Channel {
    match serde_json::from_slice::<serde_json::Value>(said) {
        Ok(read) if read.get("version").and_then(serde_json::Value::as_str) == Some(want) => {
            Channel::Offers(read)
        }
        Ok(_) => Channel::Elsewhere,
        Err(_) => Channel::Unsigned,
    }
}

/// Only a signed channel naming another version says the offer moved; silence or a bad signature says nothing.
pub fn gone_or_failed(heard: &[Channel]) -> Result<(), &'static str> {
    if heard.contains(&Channel::Elsewhere) {
        Ok(())
    } else if heard.iter().all(|one| *one == Channel::Unreached) {
        Err("updateOffline")
    } else {
        Err("updateFailed")
    }
}

/// GitHub is asked whatever the time, so a slow source ahead of it can never use up the whole walk.
#[must_use]
pub fn out_of_time(began: Instant, base: &str) -> bool {
    base != LAST_RESORT && began.elapsed() > BUDGET
}

#[cfg(test)]
#[path = "feed_test.rs"]
mod tests;
