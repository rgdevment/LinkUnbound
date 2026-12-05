use std::fs;
use std::path::{Path, PathBuf};

use crate::native::file_icon;

/// Identifies the entry by the executable rather than by the browser id, which
/// is recycled: deleting `custom-2` and adding another browser handed the
/// newcomer the dead one's icon, because its exe is older than the leftover PNG.
fn fingerprint(exe: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in exe.to_ascii_lowercase().bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(0x1000_0000_01b3);
    }
    hash
}

/// Extraction touches the shell and the GDI, so a click must not pay for it
/// twice. The side rides in the name: asking for a different one has to miss the
/// cache, or the picker would scale yesterday's size and lose its edges. And a
/// browser that updated gets read again, or its icon stays wrong for good.
#[must_use]
pub fn cached_or_extract(exe: &str, id: &str, dir: &Path, side: u32) -> Option<PathBuf> {
    cached_or_drawn(exe, id, dir, side, file_icon)
}

type Pixels = (u32, u32, Vec<u8>);

fn cached_or_drawn(
    exe: &str,
    id: &str,
    dir: &Path,
    side: u32,
    shell: impl FnOnce(&Path, i32) -> Option<Pixels>,
) -> Option<PathBuf> {
    // The id comes from a file the user can edit, and `Path::join` lets an
    // absolute or UNC one throw the directory away entirely.
    let named = linkunbound_core::as_file_name(id);
    // `fit` marks icons shrunk here; the ones before were left for the renderer to shrink. `logo`
    // marks the ones read since a packaged app's logo was preferred to its program's placeholder.
    let target = dir.join(format!(
        "{named}-{:016x}-{side}-fit-logo.png",
        fingerprint(exe)
    ));
    let source = fs::metadata(exe).and_then(|m| m.modified()).ok();
    match (fs::metadata(&target).and_then(|m| m.modified()), source) {
        (Ok(cached), Some(built)) if cached >= built => return Some(target),
        (Ok(_), None) => return Some(target),
        _ => {}
    }

    let (width, height, pixels) = match crate::packaged::logo(exe, side)
        .and_then(|png| decoded(&png))
    {
        Some((width, height, straight)) => {
            // A PNG's alpha is straight; averaged as it is, the clear pixels' black would bleed in.
            let (width, height, pixels) = shrunk_to(side, width, height, &premultiplied(straight));
            (width, height, unpremultiplied(pixels))
        }
        None if exe.starts_with("@{") => return None,
        None => {
            let (width, height, pixels) = shell(Path::new(exe), i32::try_from(side).ok()?)?;
            shrunk_to(side, width, height, &pixels)
        }
    };
    fs::create_dir_all(dir).ok()?;

    // Named after this process, and swept on failure: a shared staging name let
    // two extractions of the same browser leave a half-written PNG behind, and
    // the mtime check would serve it for good.
    let staging = target.with_extension(format!("{}.tmp", std::process::id()));
    let written = (|| {
        let file = fs::File::create(&staging).ok()?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().ok()?;
        writer.write_image_data(&pixels).ok()?;
        Some(())
    })();
    if written.is_none() || fs::rename(&staging, &target).is_err() {
        let _ = fs::remove_file(&staging);
        return None;
    }
    Some(target)
}

/// A PNG on disk as straight RGBA, whatever colour type it was saved in.
fn decoded(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let file = std::io::BufReader::new(fs::File::open(path).ok()?);
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let frame = reader.next_frame(&mut buffer).ok()?;
    let bytes = &buffer[..frame.buffer_size()];
    let rgba: Vec<u8> = match frame.color_type {
        png::ColorType::Rgba => bytes.to_vec(),
        png::ColorType::Rgb => bytes
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[1], p[2], 255])
            .collect(),
        png::ColorType::GrayscaleAlpha => bytes
            .as_chunks::<2>()
            .0
            .iter()
            .flat_map(|p| [p[0], p[0], p[0], p[1]])
            .collect(),
        png::ColorType::Grayscale => bytes.iter().flat_map(|&g| [g, g, g, 255]).collect(),
        png::ColorType::Indexed => return None,
    };
    (rgba.len() == (frame.width * frame.height * 4) as usize).then_some((
        frame.width,
        frame.height,
        rgba,
    ))
}

fn premultiplied(mut pixels: Vec<u8>) -> Vec<u8> {
    for px in pixels.as_chunks_mut::<4>().0 {
        let alpha = u16::from(px[3]);
        for channel in &mut px[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    pixels
}

fn unpremultiplied(mut pixels: Vec<u8>) -> Vec<u8> {
    for px in pixels.as_chunks_mut::<4>().0 {
        let alpha = u16::from(px[3]);
        if alpha == 0 {
            continue;
        }
        for channel in &mut px[..3] {
            *channel = ((u16::from(*channel) * 255 + alpha / 2) / alpha).min(255) as u8;
        }
    }
    pixels
}

/// Windows hands over the next size the file holds when the one asked for is not in it, and a
/// renderer shrinking that on the fly samples it, which is what left the edges ragged. Each
/// pixel here is the average of the area it covers; the shell's pixels carry their alpha
/// premultiplied, so all four channels average alike.
fn shrunk_to(side: u32, width: u32, height: u32, pixels: &[u8]) -> (u32, u32, Vec<u8>) {
    if side == 0 || (width <= side && height <= side) {
        return (width, height, pixels.to_vec());
    }
    let scale = f64::from(width.max(height)) / f64::from(side);
    let fit = |n: u32| ((f64::from(n) / scale).round() as u32).max(1);
    let (w, h) = (fit(width), fit(height));
    let mut out = vec![0u8; (w * h * 4) as usize];
    for y in 0..h {
        let (y0, y1) = (
            f64::from(y) * scale,
            (f64::from(y + 1) * scale).min(f64::from(height)),
        );
        for x in 0..w {
            let (x0, x1) = (
                f64::from(x) * scale,
                (f64::from(x + 1) * scale).min(f64::from(width)),
            );
            let mut sum = [0f64; 4];
            let mut area = 0f64;
            for sy in y0.floor() as u32..y1.ceil() as u32 {
                let dy = (f64::from(sy + 1).min(y1) - f64::from(sy).max(y0)).max(0.0);
                for sx in x0.floor() as u32..x1.ceil() as u32 {
                    let dx = (f64::from(sx + 1).min(x1) - f64::from(sx).max(x0)).max(0.0);
                    let at = ((sy * width + sx) * 4) as usize;
                    for (c, total) in sum.iter_mut().enumerate() {
                        *total += f64::from(pixels[at + c]) * dx * dy;
                    }
                    area += dx * dy;
                }
            }
            let at = ((y * w + x) * 4) as usize;
            for (c, total) in sum.iter().enumerate() {
                out[at + c] = (total / area.max(f64::EPSILON)).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    (w, h, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Per process: the path was machine-global, so a second `cargo test` wiped
    /// this one's directory mid-run and the failures looked like product bugs.
    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("linkunbound-icons-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        dir
    }

    /// A program on disk that only its path and age matter for; the shell is never asked about it.
    fn program(dir: &Path, name: &str) -> String {
        fs::create_dir_all(dir).expect("a scratch directory");
        let path = dir.join(name);
        fs::write(&path, b"MZ").expect("a program");
        path.to_string_lossy().into_owned()
    }

    fn drawn(_: &Path, side: i32) -> Option<Pixels> {
        let side = u32::try_from(side).ok()?;
        Some((side, side, vec![200; (side * side * 4) as usize]))
    }

    /// Ids are handed back out when a browser is deleted. Keyed on the id
    /// alone, the newcomer hit the dead one's PNG and wore its icon for good,
    /// because a freshly installed exe is older than yesterday's cache file.
    #[test]
    fn two_browsers_sharing_an_id_do_not_share_an_icon() {
        let dir = scratch("recycled");
        let first = program(&dir, "first.exe");
        let second = program(&dir, "second.exe");
        let one = cached_or_drawn(&first, "custom-2", &dir, 24, drawn).expect("drawn");
        let two = cached_or_drawn(&second, "custom-2", &dir, 24, drawn).expect("drawn");
        assert_ne!(one, two, "the same id must not mean the same cache file");
        let _ = fs::remove_dir_all(&dir);
    }

    /// The id reaches this from a file the user can edit, and `Path::join`
    /// discards the directory outright when handed an absolute or UNC one.
    #[test]
    fn an_id_cannot_send_the_cache_file_somewhere_else() {
        let dir = scratch("escape");
        let exe = program(&dir, "browser.exe");
        for hostile in [r"..\..\escaped", r"\\attacker.test\share\x", r"C:\evil"] {
            let written = cached_or_drawn(&exe, hostile, &dir, 24, drawn).expect("should cache");
            assert!(
                written.starts_with(&dir),
                "{hostile} escaped the cache directory: {}",
                written.display()
            );
        }
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn what_is_drawn_becomes_a_png_that_is_reused_and_nothing_is_left_staged() {
        let dir = scratch("reused");
        let exe = program(&dir, "browser.exe");

        let first = cached_or_drawn(&exe, "browser", &dir, 24, drawn).expect("should draw");
        assert_eq!(first.extension().unwrap(), "png");
        let bytes = fs::read(&first).unwrap();
        assert_eq!(&bytes[1..4], b"PNG");

        let again = cached_or_drawn(&exe, "browser", &dir, 24, |_, _| {
            panic!("a cached icon must not be drawn again")
        })
        .expect("should hit the cache");
        assert_eq!(first, again);

        let other_side = cached_or_drawn(&exe, "browser", &dir, 48, drawn).expect("drawn");
        assert_ne!(first, other_side, "another side misses the cache");

        let leftovers: Vec<_> = fs::read_dir(&dir)
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "tmp"))
            .collect();
        assert!(leftovers.is_empty());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn nothing_drawn_is_nothing_cached() {
        let dir = scratch("undrawn");
        let exe = program(&dir, "browser.exe");
        assert!(cached_or_drawn(&exe, "browser", &dir, 24, |_, _| None).is_none());
        let _ = fs::remove_dir_all(&dir);
    }

    /// The one test that asks the shell itself, from several threads at once as a process can.
    #[test]
    fn the_shell_draws_programs_asked_for_at_once_and_nothing_for_a_missing_one() {
        let dir = scratch("shell");
        assert!(cached_or_extract(r"C:\nope\ghost.exe", "ghost", &dir, 24).is_none());
        let explorer = r"C:\Windows\explorer.exe";
        if !Path::new(explorer).exists() {
            return;
        }
        let drawn: Vec<_> = std::thread::scope(|threads| {
            let asked: Vec<_> = (0..8)
                .map(|n| {
                    let dir = &dir;
                    threads.spawn(move || cached_or_extract(explorer, &format!("row-{n}"), dir, 24))
                })
                .collect();
            asked.into_iter().map(|one| one.join().unwrap()).collect()
        });
        assert!(drawn.iter().all(Option::is_some), "{drawn:?}");
        let _ = fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod probe {
    use super::{cached_or_extract, shrunk_to};
    use crate::installed_browsers;

    /// `cargo test -p linkunbound-win -- --ignored --nocapture`
    #[test]
    #[ignore = "extracts from the local machine rather than asserting"]
    fn extract_every_installed_browser() {
        let dir = std::env::temp_dir().join("linkunbound-icons-probe");
        let _ = std::fs::remove_dir_all(&dir);
        for browser in installed_browsers() {
            match cached_or_extract(&browser.exe, &browser.id, &dir, 24) {
                Some(path) => {
                    let bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                    println!("{:<34} {} bytes", browser.name, bytes);
                }
                None => println!("{:<34} SIN ICONO", browser.name),
            }
        }
        println!("en {}", dir.display());
    }

    /// Four pixels become one that is their average, not whichever one a sample landed on.
    #[test]
    fn a_larger_icon_is_averaged_down_to_the_side_asked_for() {
        let pixels: Vec<u8> = [
            [0, 0, 0, 0],
            [200, 100, 40, 255],
            [200, 100, 40, 255],
            [0, 0, 0, 0],
        ]
        .into_iter()
        .flatten()
        .collect();
        let (w, h, out) = shrunk_to(1, 2, 2, &pixels);
        assert_eq!((w, h), (1, 1));
        assert_eq!(out, vec![100, 50, 20, 128]);

        let (w, h, same) = shrunk_to(4, 2, 2, &pixels);
        assert_eq!((w, h), (2, 2));
        assert_eq!(same, pixels, "a smaller icon is left alone");
    }
}
