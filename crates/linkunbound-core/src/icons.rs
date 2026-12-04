use std::fs;
use std::path::{Path, PathBuf};

fn fingerprint(source: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in source.to_ascii_lowercase().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

pub fn cached_icon(
    source: &str,
    id: &str,
    dir: &Path,
    side: u32,
    draw: impl FnOnce(&Path, u32) -> Option<Vec<u8>>,
) -> Option<PathBuf> {
    let named = crate::as_file_name(id);
    let target = dir.join(format!("{named}-{:016x}-{side}.png", fingerprint(source)));
    let built = fs::metadata(source).and_then(|m| m.modified()).ok();
    match (fs::metadata(&target).and_then(|m| m.modified()), built) {
        (Ok(cached), Some(built)) if cached >= built => return Some(target),
        (Ok(_), None) => return Some(target),
        _ => {}
    }

    let png = draw(Path::new(source), side)?;
    fs::create_dir_all(dir).ok()?;
    let staging = target.with_extension(format!("{}.tmp", std::process::id()));
    if fs::write(&staging, png).is_err() || fs::rename(&staging, &target).is_err() {
        let _ = fs::remove_file(&staging);
        return None;
    }
    Some(target)
}

/// Sweeps the pictures of browsers no longer in the catalogue, and staging files a crash left
/// behind. The cache otherwise grows with every browser ever installed, at every size ever
/// asked for; a picture of a browser still here is kept at every size, screens being several.
pub fn prune<'a>(dir: &Path, kept: impl Iterator<Item = &'a str>) {
    let kept: Vec<String> = kept
        .map(|id| format!("{}-", crate::as_file_name(id)))
        .collect();
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let stale = name.ends_with(".tmp") || !kept.iter().any(|prefix| name.starts_with(prefix));
        if stale {
            let _ = fs::remove_file(entry.path());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{cached_icon, fingerprint, prune};
    use std::path::PathBuf;

    #[test]
    fn two_sources_are_told_apart_even_when_their_bytes_overlap() {
        assert_ne!(fingerprint("a"), fingerprint("e"));
        assert_ne!(fingerprint("ab"), fingerprint("ba"));
        assert_eq!(fingerprint("Chrome.app"), fingerprint("chrome.APP"));
    }

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("linkunbound-icons-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch directory");
        dir.join(name)
    }

    #[test]
    fn the_pictures_of_browsers_that_are_gone_are_swept_and_the_rest_kept_at_every_size() {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-icons-prune-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("a directory");
        for name in [
            "chrome-0000000000000001-24.png",
            "chrome-0000000000000001-40.png",
            "chrome-0000000000000002-24.png",
            "opera-0000000000000003-24.png",
            "chrome-0000000000000001-24.12345.tmp",
        ] {
            std::fs::write(dir.join(name), b"x").expect("a file");
        }
        prune(&dir, ["chrome", "firefox"].into_iter());
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .expect("readable")
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [
                "chrome-0000000000000001-24.png",
                "chrome-0000000000000001-40.png",
                "chrome-0000000000000002-24.png",
            ]
        );
        prune(&dir.join("nowhere"), std::iter::empty());
    }

    #[test]
    fn a_picture_is_drawn_once_and_served_from_then_on() {
        let source = scratch("browser.bin");
        std::fs::write(&source, b"x").expect("a source");
        let dir = scratch("icons");
        let mut drawn = 0;
        let mut draw = |_: &std::path::Path, _: u32| {
            drawn += 1;
            Some(b"png".to_vec())
        };

        let first = cached_icon(&source.to_string_lossy(), "chrome", &dir, 24, &mut draw)
            .expect("a picture");
        let again = cached_icon(&source.to_string_lossy(), "chrome", &dir, 24, &mut draw)
            .expect("the same picture");
        assert_eq!(first, again);
        assert_eq!(drawn, 1);
        assert_eq!(std::fs::read(&first).expect("readable"), b"png");
    }

    #[test]
    fn another_side_or_another_source_is_another_picture() {
        let one = scratch("one.bin");
        let two = scratch("two.bin");
        std::fs::write(&one, b"x").expect("a source");
        std::fs::write(&two, b"x").expect("a source");
        let dir = scratch("icons-apart");
        let draw = |_: &std::path::Path, side: u32| Some(side.to_le_bytes().to_vec());

        let small = cached_icon(&one.to_string_lossy(), "b", &dir, 16, draw).expect("16");
        let large = cached_icon(&one.to_string_lossy(), "b", &dir, 32, draw).expect("32");
        let other = cached_icon(&two.to_string_lossy(), "b", &dir, 16, draw).expect("other");
        assert_ne!(small, large);
        assert_ne!(small, other);
    }

    #[test]
    fn a_picture_that_cannot_be_drawn_leaves_nothing_behind() {
        let source = scratch("blank.bin");
        std::fs::write(&source, b"x").expect("a source");
        let dir = scratch("icons-none");
        assert!(cached_icon(&source.to_string_lossy(), "b", &dir, 24, |_, _| None).is_none());
        let left: Vec<_> = std::fs::read_dir(&dir)
            .map(|d| d.flatten().collect())
            .unwrap_or_default();
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn a_source_that_changed_since_is_drawn_again() {
        let source = scratch("fresh.bin");
        std::fs::write(&source, b"x").expect("a source");
        let dir = scratch("icons-fresh");
        let mut drawn = 0;
        let mut draw = |_: &std::path::Path, _: u32| {
            drawn += 1;
            Some(b"png".to_vec())
        };
        let first =
            cached_icon(&source.to_string_lossy(), "b", &dir, 24, &mut draw).expect("a picture");
        let stale = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(&first)
            .and_then(|f| f.set_modified(stale))
            .expect("an older picture");
        cached_icon(&source.to_string_lossy(), "b", &dir, 24, &mut draw).expect("redrawn");
        assert_eq!(drawn, 2);
    }

    #[test]
    fn a_source_that_is_gone_still_serves_the_picture_it_left() {
        let source = scratch("gone.bin");
        std::fs::write(&source, b"x").expect("a source");
        let dir = scratch("icons-gone");
        let first = cached_icon(&source.to_string_lossy(), "b", &dir, 24, |_, _| {
            Some(b"png".to_vec())
        })
        .expect("a picture");
        std::fs::remove_file(&source).expect("taken away");
        let again = cached_icon(&source.to_string_lossy(), "b", &dir, 24, |_, _| None)
            .expect("served from the cache");
        assert_eq!(first, again);
    }

    #[test]
    fn an_id_that_names_a_path_stays_inside_the_directory() {
        let source = scratch("safe.bin");
        std::fs::write(&source, b"x").expect("a source");
        let dir = scratch("icons-safe");
        let made = cached_icon(&source.to_string_lossy(), "../../evil", &dir, 24, |_, _| {
            Some(b"png".to_vec())
        })
        .expect("a picture");
        assert!(made.starts_with(&dir), "{made:?}");
    }

    #[test]
    fn a_picture_that_cannot_be_staged_is_not_cached() {
        let source = scratch("blocked.bin");
        std::fs::write(&source, b"x").expect("a source");
        let dir = scratch("icons-blocked");
        let named = crate::as_file_name("b");
        let target = dir.join(format!(
            "{named}-{:016x}-24.png",
            fingerprint(&source.to_string_lossy())
        ));
        let staging = target.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::create_dir_all(&staging).expect("a folder where the picture is staged");
        let drawn = cached_icon(&source.to_string_lossy(), "b", &dir, 24, |_, _| {
            Some(vec![1, 2, 3])
        });
        assert!(drawn.is_none());
        assert!(!target.exists());
    }
}
