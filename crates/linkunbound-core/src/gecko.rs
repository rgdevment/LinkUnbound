use std::fs::File;
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};
use std::time::SystemTime;

use rusqlite::{Connection, OpenFlags};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GeckoProfile {
    pub id: String,
    pub name: String,
    pub args: Vec<String>,
    pub color: Option<String>,
    pub picture: Option<PathBuf>,
    pub is_default: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GeckoProfiles {
    pub profiles: Vec<GeckoProfile>,
    pub sources: Vec<PathBuf>,
    pub unreadable: Vec<PathBuf>,
}

#[must_use]
pub fn gecko_profiles(root: &Path, install_hash: Option<&str>) -> GeckoProfiles {
    let mut found = GeckoProfiles::default();
    if is_tor(root) {
        return found;
    }

    let ini_path = root.join("profiles.ini");
    found.sources.push(ini_path.clone());
    let Some(ini) = read_text(&ini_path) else {
        return found;
    };
    let ini = parse_profiles_ini(&ini);

    let mut profiles: Vec<GeckoProfile> = Vec::new();
    let mut groups_read: Vec<&str> = Vec::new();
    for entry in &ini.profiles {
        let Some(store_id) = entry.store_id.as_deref() else {
            let repeated = ini.profiles.iter().filter(|p| p.name == entry.name).count() > 1;
            add_unless_known(&mut profiles, classic(root, entry, repeated));
            continue;
        };
        if groups_read.contains(&store_id) {
            continue;
        }
        groups_read.push(store_id);
        let Some(store) = is_plain_file_name(store_id)
            .then(|| root.join(GROUPS).join(format!("{store_id}.sqlite")))
        else {
            add_unless_known(&mut profiles, standing_in(root, entry));
            continue;
        };
        found.sources.push(store.clone());
        match read_group(root, &store) {
            Some(group) => {
                found.sources.extend(group.wal);
                for profile in group.profiles {
                    profiles.retain(|p| p.id != profile.id);
                    profiles.push(profile);
                }
            }
            None => {
                found.unreadable.push(store);
                add_unless_known(&mut profiles, standing_in(root, entry));
            }
        }
    }

    let default = default_id(root, install_hash, &ini, &profiles, &mut found.sources);
    for profile in &mut profiles {
        profile.is_default = default.as_deref() == Some(profile.id.as_str());
    }
    profiles.sort_by_key(|p| p.name.to_lowercase());
    found.profiles = profiles;
    found
}

fn add_unless_known(profiles: &mut Vec<GeckoProfile>, profile: Option<GeckoProfile>) {
    if let Some(profile) = profile.filter(|new| profiles.iter().all(|p| p.id != new.id)) {
        profiles.push(profile);
    }
}

fn default_id(
    root: &Path,
    install_hash: Option<&str>,
    ini: &ProfilesIni,
    profiles: &[GeckoProfile],
    sources: &mut Vec<PathBuf>,
) -> Option<String> {
    let offered = |id: &String| profiles.iter().any(|p| &p.id == id);
    let by_install = match install_hash {
        Some(hash) => install_default(&ini.installs, hash).or_else(|| {
            let installs_path = root.join("installs.ini");
            let text = read_text(&installs_path)?;
            sources.push(installs_path);
            install_default(&parse_installs_ini(&text), hash)
        }),
        None => match ini.installs.as_slice() {
            [(_, only)] => Some(id_of(only)),
            _ => None,
        },
    };
    by_install
        .filter(offered)
        .or_else(|| {
            ini.profiles
                .iter()
                .find(|p| p.legacy_default)
                .map(|p| id_of(&p.path))
                .filter(offered)
        })
        .or_else(|| match profiles {
            [only] => Some(only.id.clone()),
            _ => None,
        })
}

fn is_tor(root: &Path) -> bool {
    root.components().any(|part| {
        let part = part.as_os_str().to_string_lossy();
        part.eq_ignore_ascii_case("TorBrowser") || part.eq_ignore_ascii_case("TorBrowser-Data")
    })
}

const GROUPS: &str = "Profile Groups";
const INI_LIMIT: u64 = 1024 * 1024;
const STORE_LIMIT: u64 = 64 * 1024 * 1024;
const ROW_LIMIT: usize = 512;

fn read_text(path: &Path) -> Option<String> {
    let bytes = read_capped(path, INI_LIMIT)?;
    Some(String::from_utf8_lossy(&bytes).into_owned())
}

pub(crate) fn read_capped(path: &Path, limit: u64) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)
        .ok()?
        .take(limit + 1)
        .read_to_end(&mut bytes)
        .ok()?;
    (bytes.len() as u64 <= limit).then_some(bytes)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct IniProfile {
    name: String,
    path: String,
    relative: bool,
    legacy_default: bool,
    store_id: Option<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ProfilesIni {
    profiles: Vec<IniProfile>,
    installs: Vec<(String, String)>,
}

type Section<'a> = (&'a str, Vec<(&'a str, &'a str)>);

fn ini_sections(text: &str) -> Vec<Section<'_>> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut sections: Vec<Section<'_>> = Vec::new();
    for line in text.lines().map(str::trim) {
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some(rest) = line.strip_prefix('[') {
            if let Some(end) = rest.find(']') {
                sections.push((rest[..end].trim(), Vec::new()));
            }
            continue;
        }
        if let (Some((key, value)), Some(section)) = (line.split_once('='), sections.last_mut()) {
            section.1.push((key.trim(), value.trim()));
        }
    }
    sections
}

fn value<'a>(keys: &[(&str, &'a str)], key: &str) -> Option<&'a str> {
    keys.iter().rev().find(|(k, _)| *k == key).map(|(_, v)| *v)
}

fn parse_profiles_ini(text: &str) -> ProfilesIni {
    let mut ini = ProfilesIni::default();
    for (section, keys) in ini_sections(text) {
        if let Some(number) = section.strip_prefix("Profile") {
            if number.is_empty() || !number.bytes().all(|b| b.is_ascii_digit()) {
                continue;
            }
            let Some(path) = value(&keys, "Path").filter(|p| !p.is_empty()) else {
                continue;
            };
            ini.profiles.push(IniProfile {
                name: value(&keys, "Name").unwrap_or_default().to_owned(),
                path: path.to_owned(),
                relative: value(&keys, "IsRelative") == Some("1"),
                legacy_default: value(&keys, "Default") == Some("1"),
                store_id: value(&keys, "StoreID")
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned),
            });
        } else if let Some(hash) = section.strip_prefix("Install") {
            ini.installs.extend(install_section(hash, &keys));
        }
    }
    ini
}

fn parse_installs_ini(text: &str) -> Vec<(String, String)> {
    ini_sections(text)
        .into_iter()
        .filter_map(|(hash, keys)| install_section(hash, &keys))
        .collect()
}

fn install_section(hash: &str, keys: &[(&str, &str)]) -> Option<(String, String)> {
    if hash.is_empty() || !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let default = value(keys, "Default").filter(|d| !d.is_empty())?;
    Some((hash.to_owned(), default.to_owned()))
}

fn install_default(installs: &[(String, String)], hash: &str) -> Option<String> {
    installs
        .iter()
        .find(|(h, _)| h.eq_ignore_ascii_case(hash))
        .map(|(_, path)| id_of(path))
}

/// `profiles.ini` separates with `/`, the profile store with `\` on Windows.
fn id_of(path: &str) -> String {
    path.replace('\\', "/")
}

fn folder_of(root: &Path, path: &str, relative: bool) -> Option<PathBuf> {
    if !relative {
        return Some(PathBuf::from(path));
    }
    let mut folder = root.to_path_buf();
    for part in path.split(['/', '\\']).filter(|p| !p.is_empty()) {
        if !is_plain_file_name(part) {
            return None;
        }
        folder.push(part);
    }
    (folder != root).then_some(folder)
}

fn existing_folder(root: &Path, path: &str, relative: bool) -> Option<PathBuf> {
    folder_of(root, path, relative).filter(|folder| folder.is_dir())
}

fn name_or_folder(name: &str, folder: &Path) -> String {
    if name.trim().is_empty() {
        folder
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        name.to_owned()
    }
}

fn by_folder(folder: &Path) -> Vec<String> {
    vec![
        "--profile".to_owned(),
        folder.to_string_lossy().into_owned(),
    ]
}

/// `-P` opens the first profile with that name, so a repeated name opens by folder.
fn classic(root: &Path, entry: &IniProfile, repeated: bool) -> Option<GeckoProfile> {
    let folder = existing_folder(root, &entry.path, entry.relative)?;
    let args = if entry.name.is_empty() || repeated {
        by_folder(&folder)
    } else {
        vec!["-P".to_owned(), entry.name.clone()]
    };
    Some(GeckoProfile {
        id: id_of(&entry.path),
        name: name_or_folder(&entry.name, &folder),
        args,
        color: None,
        picture: None,
        is_default: false,
    })
}

fn standing_in(root: &Path, entry: &IniProfile) -> Option<GeckoProfile> {
    let folder = existing_folder(root, &entry.path, entry.relative)?;
    Some(GeckoProfile {
        id: id_of(&entry.path),
        name: name_or_folder(&entry.name, &folder),
        args: by_folder(&folder),
        color: None,
        picture: None,
        is_default: false,
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct StoreRow {
    path: String,
    name: String,
    avatar: String,
    theme_bg: String,
}

struct GroupRead {
    profiles: Vec<GeckoProfile>,
    wal: Option<PathBuf>,
}

fn read_group(root: &Path, store: &Path) -> Option<GroupRead> {
    let (rows, wal) = read_store(store)?;
    let avatars = root.join(GROUPS).join("avatars");
    let profiles = rows
        .into_iter()
        .filter_map(|row| {
            let relative = !Path::new(&row.path).is_absolute();
            let folder = existing_folder(root, &row.path, relative)?;
            let picture = is_plain_file_name(&row.avatar)
                .then(|| avatars.join(&row.avatar))
                .filter(|file| file.is_file());
            Some(GeckoProfile {
                id: id_of(&row.path),
                name: name_or_folder(&row.name, &folder),
                args: by_folder(&folder),
                color: hex_of(&row.theme_bg),
                picture,
                is_default: false,
            })
        })
        .collect();
    Some(GroupRead { profiles, wal })
}

pub(crate) fn is_plain_file_name(name: &str) -> bool {
    !name.contains(['/', '\\', ':', '\0'])
        && matches!(
            Path::new(name).components().collect::<Vec<_>>().as_slice(),
            [Component::Normal(_)]
        )
}

fn hex_of(colour: &str) -> Option<String> {
    let colour = colour.trim();
    if let Some(hex) = colour.strip_prefix('#') {
        let valid = matches!(hex.len(), 6 | 8) && hex.bytes().all(|b| b.is_ascii_hexdigit());
        return valid.then(|| format!("#{}", hex[..6].to_ascii_lowercase()));
    }
    let inner = colour
        .strip_prefix("rgba(")
        .or_else(|| colour.strip_prefix("rgb("))?
        .strip_suffix(')')?;
    let parts: Vec<&str> = inner
        .split([',', '/', ' '])
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    if !matches!(parts.len(), 3 | 4) {
        return None;
    }
    parts[..3]
        .iter()
        .try_fold(String::from("#"), |mut hex, part| {
            let channel: f64 = part.parse().ok()?;
            if !(0.0..=255.0).contains(&channel) {
                return None;
            }
            hex.push_str(&format!("{:02x}", channel.round() as u8));
            Some(hex)
        })
}

fn stamp(path: &Path) -> Option<(SystemTime, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    Some((meta.modified().ok()?, meta.len()))
}

/// Reads a copy, log first: opening the original, even read-only, can leave a `-wal` and `-shm` beside it.
fn read_store(store: &Path) -> Option<(Vec<StoreRow>, Option<PathBuf>)> {
    let wal = PathBuf::from(format!("{}-wal", store.display()));
    for _ in 0..2 {
        let before = (stamp(store)?, stamp(&wal));
        let copy = tempfile::Builder::new()
            .prefix("tabear-gecko")
            .tempdir()
            .ok()?;
        let target = copy.path().join("store.sqlite");
        let wal_copied = before.1.is_none() || copied(&wal, &copy.path().join("store.sqlite-wal"));
        if !wal_copied || !copied(store, &target) || (stamp(store)?, stamp(&wal)) != before {
            continue;
        }
        let rows = rows_of(&target)?;
        return Some((rows, before.1.map(|_| wal)));
    }
    None
}

fn copied(from: &Path, to: &Path) -> bool {
    read_capped(from, STORE_LIMIT)
        .and_then(|bytes| File::create(to).ok()?.write_all(&bytes).ok())
        .is_some()
}

fn rows_of(copy: &Path) -> Option<Vec<StoreRow>> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let connection = Connection::open_with_flags(copy, flags).ok()?;
    let mut statement = connection
        .prepare("SELECT path, name, avatar, themeBg FROM Profiles ORDER BY id")
        .ok()?;
    let text = |row: &rusqlite::Row<'_>, at: usize| -> rusqlite::Result<String> {
        Ok(row.get::<_, Option<String>>(at)?.unwrap_or_default())
    };
    let rows = statement
        .query_map([], |row| {
            Ok(StoreRow {
                path: text(row, 0)?,
                name: text(row, 1)?,
                avatar: text(row, 2)?,
                theme_bg: text(row, 3)?,
            })
        })
        .ok()?
        .take(ROW_LIMIT)
        .collect::<rusqlite::Result<Vec<_>>>()
        .ok()?;
    Some(
        rows.into_iter()
            .filter(|row| !row.path.is_empty())
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;
    use std::time::SystemTime;

    use rusqlite::Connection;
    use tempfile::TempDir;

    use super::{GROUPS, GeckoProfile, GeckoProfiles, gecko_profiles, hex_of, parse_profiles_ini};

    const STORE: &str = "1a2b3c4d";
    const HASH: &str = "308046B0AF4A39CB";

    type Row = (&'static str, &'static str, &'static str, &'static str);

    const MARIO_INI: &str = "[Profile1]\nName=Classic\nIsRelative=1\nPath=Profiles/bbb.classic\nDefault=1\n\n\
        [Profile0]\nName=default-release\nIsRelative=1\nPath=Profiles/aaa.default-release\nStoreID=1a2b3c4d\n\n\
        [Install308046B0AF4A39CB]\nDefault=Profiles/aaa.default-release\nLocked=1\n";

    const MARIO_ROWS: [Row; 2] = [
        (
            r"Profiles\aaa.default-release",
            "Original",
            "book",
            "rgb(32, 18, 58)",
        ),
        (
            r"Profiles\ccc.Work",
            "Work",
            "briefcase",
            "rgba(255, 128, 0, 1)",
        ),
    ];

    fn folders(root: &Path, names: &[&str]) {
        for name in names {
            fs::create_dir_all(root.join(name)).unwrap();
        }
    }

    fn mario_root() -> TempDir {
        let root = TempDir::new().unwrap();
        folders(
            root.path(),
            &[
                "Profiles/aaa.default-release",
                "Profiles/bbb.classic",
                "Profiles/ccc.Work",
            ],
        );
        fs::write(root.path().join("profiles.ini"), MARIO_INI).unwrap();
        drop(store_at(root.path(), STORE, &MARIO_ROWS));
        root
    }

    fn store_at(root: &Path, store_id: &str, rows: &[Row]) -> Connection {
        let dir = root.join(GROUPS);
        fs::create_dir_all(&dir).unwrap();
        let connection = Connection::open(dir.join(format!("{store_id}.sqlite"))).unwrap();
        let mode: String = connection
            .query_row("PRAGMA journal_mode = WAL", [], |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "wal");
        connection
            .execute_batch(
                r#"CREATE TABLE IF NOT EXISTS "Profiles" (id INTEGER NOT NULL, path TEXT NOT NULL UNIQUE, name TEXT NOT NULL, avatar TEXT NOT NULL, themeId TEXT NOT NULL, themeFg TEXT NOT NULL, themeBg TEXT NOT NULL, PRIMARY KEY(id));"#,
            )
            .unwrap();
        for row in rows {
            insert(&connection, row);
        }
        connection
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE)")
            .unwrap();
        connection
    }

    fn insert(connection: &Connection, (path, name, avatar, bg): &Row) {
        connection
            .execute(
                "INSERT INTO Profiles (path, name, avatar, themeId, themeFg, themeBg) VALUES (?1, ?2, ?3, 'theme', 'fg', ?4)",
                (path, name, avatar, bg),
            )
            .unwrap();
    }

    fn listing(dir: &Path) -> Vec<(String, u64, SystemTime)> {
        let mut entries: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                let meta = e.metadata().unwrap();
                (
                    e.file_name().to_string_lossy().into_owned(),
                    meta.len(),
                    meta.modified().unwrap(),
                )
            })
            .collect();
        entries.sort();
        entries
    }

    fn by_id<'a>(found: &'a GeckoProfiles, id: &str) -> &'a GeckoProfile {
        found
            .profiles
            .iter()
            .find(|p| p.id == id)
            .unwrap_or_else(|| panic!("no profile {id} in {:?}", found.profiles))
    }

    fn default_name(found: &GeckoProfiles) -> Option<&str> {
        found
            .profiles
            .iter()
            .find(|p| p.is_default)
            .map(|p| p.name.as_str())
    }

    fn folder_arg(root: &Path, rel: &str) -> Vec<String> {
        vec![
            "--profile".to_owned(),
            rel.split('/')
                .fold(root.to_path_buf(), |folder, part| folder.join(part))
                .to_string_lossy()
                .into_owned(),
        ]
    }

    #[test]
    fn a_profile_group_and_a_classic_profile_are_listed_together_sorted_by_name() {
        let root = mario_root();
        let found = gecko_profiles(root.path(), Some(HASH));

        let names: Vec<&str> = found.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Classic", "Original", "Work"]);
        assert!(found.unreadable.is_empty());

        let classic = by_id(&found, "Profiles/bbb.classic");
        assert_eq!(classic.args, ["-P", "Classic"]);
        assert_eq!(classic.color, None);

        let original = by_id(&found, "Profiles/aaa.default-release");
        assert_eq!(
            original.args,
            folder_arg(root.path(), "Profiles/aaa.default-release")
        );
        assert_eq!(original.color.as_deref(), Some("#20123a"));

        let work = by_id(&found, "Profiles/ccc.Work");
        assert_eq!(work.args, folder_arg(root.path(), "Profiles/ccc.Work"));
        assert_eq!(work.color.as_deref(), Some("#ff8000"));
        assert!(work.args[1].starts_with(&*root.path().to_string_lossy()));
    }

    #[test]
    fn the_default_profile_follows_the_install_hash_in_any_case() {
        let root = mario_root();
        assert_eq!(
            default_name(&gecko_profiles(root.path(), Some(HASH))),
            Some("Original")
        );
        assert_eq!(
            default_name(&gecko_profiles(root.path(), Some(&HASH.to_lowercase()))),
            Some("Original")
        );
        assert_eq!(
            gecko_profiles(root.path(), Some(HASH))
                .profiles
                .iter()
                .filter(|p| p.is_default)
                .count(),
            1
        );
    }

    #[test]
    fn without_a_hash_a_single_install_section_picks_the_default() {
        let root = mario_root();
        assert_eq!(
            default_name(&gecko_profiles(root.path(), None)),
            Some("Original")
        );
    }

    #[test]
    fn an_unknown_hash_without_installs_ini_falls_back_to_the_legacy_default() {
        let root = mario_root();
        let found = gecko_profiles(root.path(), Some("FFFFFFFFFFFFFFFF"));
        assert_eq!(default_name(&found), Some("Classic"));
    }

    #[test]
    fn installs_ini_supplies_the_default_when_profiles_ini_has_no_install_section() {
        let root = mario_root();
        let ini = MARIO_INI.split("[Install").next().unwrap();
        fs::write(root.path().join("profiles.ini"), ini).unwrap();
        fs::write(
            root.path().join("installs.ini"),
            "[308046B0AF4A39CB]\r\nDefault=Profiles/ccc.Work\r\nLocked=1\r\n",
        )
        .unwrap();

        let found = gecko_profiles(root.path(), Some(HASH));
        assert_eq!(default_name(&found), Some("Work"));
        assert!(found.sources.contains(&root.path().join("installs.ini")));
    }

    #[test]
    fn reading_a_store_whose_browser_is_closed_leaves_the_folder_untouched() {
        let root = mario_root();
        let groups = root.path().join(GROUPS);
        let store = groups.join(format!("{STORE}.sqlite"));
        assert!(!groups.join(format!("{STORE}.sqlite-wal")).exists());
        let header = fs::read(&store).unwrap();
        assert_eq!((header[18], header[19]), (2, 2));

        let before = listing(&groups);
        let found = gecko_profiles(root.path(), Some(HASH));

        assert_eq!(listing(&groups), before);
        assert!(found.profiles.iter().any(|p| p.name == "Work"));
        assert!(
            !found
                .sources
                .iter()
                .any(|s| s.to_string_lossy().ends_with("-wal"))
        );
    }

    #[test]
    fn a_row_still_in_the_wal_of_an_open_browser_is_found_without_touching_the_folder() {
        let root = mario_root();
        let groups = root.path().join(GROUPS);
        let store = groups.join(format!("{STORE}.sqlite"));
        let open = Connection::open(&store).unwrap();
        open.execute_batch("PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;")
            .unwrap();
        folders(root.path(), &["Profiles/ddd.Fresh"]);
        insert(&open, &(r"Profiles\ddd.Fresh", "Fresh", "star", "#112233"));
        let wal = groups.join(format!("{STORE}.sqlite-wal"));
        assert!(wal.metadata().unwrap().len() > 0);

        let before = listing(&groups);
        let found = gecko_profiles(root.path(), Some(HASH));

        assert_eq!(listing(&groups), before);
        assert_eq!(
            by_id(&found, "Profiles/ddd.Fresh").color.as_deref(),
            Some("#112233")
        );
        assert!(found.sources.contains(&wal));
        assert!(found.unreadable.is_empty());
        drop(open);
    }

    #[test]
    fn a_garbage_store_makes_the_group_stand_in_and_is_reported_unreadable() {
        let root = mario_root();
        let store = root.path().join(GROUPS).join(format!("{STORE}.sqlite"));
        fs::write(&store, b"this is not a database at all, just text").unwrap();

        let found = gecko_profiles(root.path(), Some(HASH));

        assert_eq!(found.unreadable, [store]);
        let names: Vec<&str> = found.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Classic", "default-release"]);
        assert_eq!(
            by_id(&found, "Profiles/aaa.default-release").args,
            folder_arg(root.path(), "Profiles/aaa.default-release")
        );
    }

    #[test]
    fn a_missing_store_makes_the_group_stand_in_and_is_reported_unreadable() {
        let root = mario_root();
        let store = root.path().join(GROUPS).join(format!("{STORE}.sqlite"));
        fs::remove_file(&store).unwrap();

        let found = gecko_profiles(root.path(), Some(HASH));

        assert_eq!(found.unreadable, [store]);
        assert!(found.profiles.iter().any(|p| p.name == "default-release"));
        assert!(!found.profiles.iter().any(|p| p.name == "Work"));
    }

    #[test]
    fn a_store_id_that_climbs_or_separates_is_never_used_to_build_a_path() {
        for bad in ["../evil", "a/b", r"a\b", ".."] {
            let root = mario_root();
            let ini = MARIO_INI.replace("StoreID=1a2b3c4d", &format!("StoreID={bad}"));
            fs::write(root.path().join("profiles.ini"), ini).unwrap();

            let found = gecko_profiles(root.path(), Some(HASH));

            assert!(found.unreadable.is_empty(), "{bad}");
            assert!(
                found.profiles.iter().any(|p| p.name == "default-release"),
                "{bad}"
            );
            assert!(!found.profiles.iter().any(|p| p.name == "Work"), "{bad}");
            assert!(
                found
                    .sources
                    .iter()
                    .all(|s| !s.to_string_lossy().contains("evil")),
                "{bad}"
            );
        }
    }

    #[test]
    fn avatars_only_resolve_to_plain_files_inside_the_avatars_folder() {
        let root = TempDir::new().unwrap();
        folders(
            root.path(),
            &["Profiles/a", "Profiles/b", "Profiles/c", "Profiles/d"],
        );
        let avatars = root.path().join(GROUPS).join("avatars");
        fs::create_dir_all(&avatars).unwrap();
        fs::write(avatars.join("mine.png"), b"png").unwrap();
        fs::write(root.path().join("x.png"), b"png").unwrap();
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=a\nIsRelative=1\nPath=Profiles/a\nStoreID=1a2b3c4d\n",
        )
        .unwrap();
        drop(store_at(
            root.path(),
            STORE,
            &[
                (r"Profiles\a", "Escaping", "../x.png", ""),
                (r"Profiles\b", "Custom", "mine.png", ""),
                (r"Profiles\c", "Builtin", "book", ""),
                (r"Profiles\d", "Windows", r"..\x.png", ""),
            ],
        ));

        let found = gecko_profiles(root.path(), None);

        assert_eq!(by_id(&found, "Profiles/a").picture, None);
        assert_eq!(
            by_id(&found, "Profiles/b").picture,
            Some(avatars.join("mine.png"))
        );
        assert_eq!(by_id(&found, "Profiles/c").picture, None);
        assert_eq!(by_id(&found, "Profiles/d").picture, None);
        assert_eq!(by_id(&found, "Profiles/a").color, None);
    }

    #[test]
    fn a_relative_path_that_climbs_out_of_the_root_is_not_offered() {
        let root = TempDir::new().unwrap();
        let outer = root.path().join("outer");
        folders(&outer, &["Profiles/ok"]);
        fs::create_dir_all(root.path().join("secret")).unwrap();
        let outer_root = outer.as_path();
        fs::write(
            outer_root.join("profiles.ini"),
            "[Profile0]\nName=Up\nIsRelative=1\nPath=../secret\n\n[Profile1]\nName=Ok\nIsRelative=1\nPath=Profiles/ok\n\n[Profile2]\nName=Nested\nIsRelative=1\nPath=Profiles/../../secret\n",
        )
        .unwrap();

        let found = gecko_profiles(outer_root, None);

        let names: Vec<&str> = found.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Ok"]);
    }

    #[test]
    fn a_store_row_that_climbs_out_of_the_root_is_not_offered() {
        let root = TempDir::new().unwrap();
        folders(root.path(), &["Profiles/a", "Profiles/b"]);
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=a\nIsRelative=1\nPath=Profiles/a\nStoreID=1a2b3c4d\n",
        )
        .unwrap();
        drop(store_at(
            root.path(),
            STORE,
            &[
                (r"..\Profiles\a", "Up", "", ""),
                (r"Profiles\b", "Fine", "", ""),
            ],
        ));

        let found = gecko_profiles(root.path(), None);

        let names: Vec<&str> = found.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Fine"]);
    }

    #[test]
    fn a_root_inside_the_tor_browser_yields_no_profiles() {
        let base = TempDir::new().unwrap();
        let root = base.path().join("TorBrowser").join("Data").join("Browser");
        folders(&root, &["profile.default"]);
        fs::write(
            root.join("profiles.ini"),
            "[Profile0]\nName=default\nIsRelative=1\nPath=profile.default\nDefault=1\n",
        )
        .unwrap();

        let found = gecko_profiles(&root, None);

        assert_eq!(found, GeckoProfiles::default());
    }

    #[test]
    fn colours_are_normalised_to_lowercase_six_digit_hex() {
        assert_eq!(hex_of("rgb(32, 18, 58)").as_deref(), Some("#20123a"));
        assert_eq!(hex_of("rgba(255,128,0,0.5)").as_deref(), Some("#ff8000"));
        assert_eq!(hex_of("#ABCDEF").as_deref(), Some("#abcdef"));
        assert_eq!(hex_of(" #AbCdEf80 ").as_deref(), Some("#abcdef"));
        for bad in [
            "",
            "red",
            "#abc",
            "#abcdeg",
            "rgb(1,2)",
            "rgb(256,0,0)",
            "rgb(1,2,3",
            "rgb(a,b,c)",
        ] {
            assert_eq!(hex_of(bad), None, "{bad}");
        }
    }

    #[test]
    fn profiles_ini_parses_with_bom_crlf_comments_and_spaces_and_ignores_other_sections() {
        let text = "\u{feff}; comment\r\n# another\r\n[General]\r\nStartWithLastProfile=1\r\n\r\n\
            [Profile0]\r\nName = Spaced Out \r\nIsRelative = 1\r\nPath = Profiles/x.y\r\nDefault = 1\r\n\r\n\
            [BackgroundTasksProfiles]\r\nMozillaBackgroundTask-ABC-foo=bar.default\r\n\r\n\
            [Profile]\r\nName=NoNumber\r\nPath=nope\r\n\r\n\
            [Install308046B0AF4A39CB]\r\nDefault = Profiles/x.y\r\n";

        let ini = parse_profiles_ini(text);

        assert_eq!(ini.profiles.len(), 1);
        let profile = &ini.profiles[0];
        assert_eq!(profile.name, "Spaced Out");
        assert_eq!(profile.path, "Profiles/x.y");
        assert!(profile.relative && profile.legacy_default);
        assert_eq!(profile.store_id, None);
        assert_eq!(ini.installs, [(HASH.to_owned(), "Profiles/x.y".to_owned())]);
    }

    #[test]
    fn a_profile_whose_folder_is_missing_is_not_offered() {
        let root = TempDir::new().unwrap();
        folders(root.path(), &["there"]);
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=Here\nIsRelative=1\nPath=there\n\n[Profile1]\nName=Gone\nIsRelative=1\nPath=gone\n",
        )
        .unwrap();

        let found = gecko_profiles(root.path(), None);

        let names: Vec<&str> = found.profiles.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Here"]);
        assert!(found.profiles[0].is_default);
    }

    #[test]
    fn a_classic_profile_without_a_name_opens_by_folder_and_takes_the_folder_name() {
        let root = TempDir::new().unwrap();
        folders(root.path(), &["Profiles/abc.unnamed"]);
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=\nIsRelative=1\nPath=Profiles/abc.unnamed\n",
        )
        .unwrap();

        let found = gecko_profiles(root.path(), None);

        assert_eq!(found.profiles.len(), 1);
        assert_eq!(found.profiles[0].name, "abc.unnamed");
        assert_eq!(
            found.profiles[0].args,
            folder_arg(root.path(), "Profiles/abc.unnamed")
        );
    }

    #[test]
    fn a_missing_profiles_ini_yields_no_profiles_and_names_the_file_it_looked_for() {
        let root = TempDir::new().unwrap();

        let found = gecko_profiles(root.path(), None);

        assert!(found.profiles.is_empty());
        assert_eq!(found.sources, [root.path().join("profiles.ini")]);
    }

    #[test]
    fn an_install_default_pointing_at_a_missing_folder_falls_back_to_the_legacy_default() {
        let root = mario_root();
        fs::remove_dir_all(root.path().join("Profiles/aaa.default-release")).unwrap();
        let found = gecko_profiles(root.path(), Some(HASH));
        assert_eq!(default_name(&found), Some("Classic"));
    }

    #[test]
    fn an_install_default_pointing_at_a_missing_folder_picks_the_only_offered_profile() {
        let root = TempDir::new().unwrap();
        folders(root.path(), &["only"]);
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=Only\nIsRelative=1\nPath=only\n\n[Install308046B0AF4A39CB]\nDefault=gone\n",
        )
        .unwrap();
        let found = gecko_profiles(root.path(), Some(HASH));
        assert_eq!(default_name(&found), Some("Only"));
    }

    #[test]
    fn a_store_row_with_an_absolute_path_opens_that_folder() {
        let root = TempDir::new().unwrap();
        let elsewhere = TempDir::new().unwrap();
        let custom = elsewhere.path().join("custom.profile");
        fs::create_dir_all(&custom).unwrap();
        folders(root.path(), &["Profiles/a"]);
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=a\nIsRelative=1\nPath=Profiles/a\nStoreID=1a2b3c4d\n",
        )
        .unwrap();
        let path = custom.to_string_lossy().into_owned();
        drop(store_at(
            root.path(),
            STORE,
            &[(Box::leak(path.into_boxed_str()), "Custom", "", "")],
        ));

        let found = gecko_profiles(root.path(), None);

        assert_eq!(found.profiles.len(), 1);
        assert_eq!(found.profiles[0].name, "Custom");
        assert_eq!(
            found.profiles[0].args,
            [
                "--profile".to_owned(),
                custom.to_string_lossy().into_owned()
            ]
        );
    }

    #[test]
    fn classic_profiles_sharing_a_name_open_by_folder_and_a_unique_name_opens_by_name() {
        let root = TempDir::new().unwrap();
        folders(root.path(), &["one", "two", "three"]);
        fs::write(
            root.path().join("profiles.ini"),
            "[Profile0]\nName=Twin\nIsRelative=1\nPath=one\n\n[Profile1]\nName=Twin\nIsRelative=1\nPath=two\n\n[Profile2]\nName=Solo\nIsRelative=1\nPath=three\n",
        )
        .unwrap();

        let found = gecko_profiles(root.path(), None);

        assert_eq!(by_id(&found, "one").args, folder_arg(root.path(), "one"));
        assert_eq!(by_id(&found, "two").args, folder_arg(root.path(), "two"));
        assert_eq!(by_id(&found, "three").args, ["-P", "Solo"]);
    }

    #[test]
    fn colours_accept_space_separated_alpha_slash_and_fractional_channels() {
        assert_eq!(hex_of("rgb(32 18 58)").as_deref(), Some("#20123a"));
        assert_eq!(hex_of("rgb(32 18 58 / 0.5)").as_deref(), Some("#20123a"));
        assert_eq!(hex_of("rgb(31.6, 18, 58)").as_deref(), Some("#20123a"));
        assert_eq!(hex_of("rgb(300, 0, 0)"), None);
        assert_eq!(hex_of("rgb(NaN, 0, 0)"), None);
    }
}
