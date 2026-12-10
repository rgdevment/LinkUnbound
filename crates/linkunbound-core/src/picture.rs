use std::path::Path;

const PICTURE_MOST: u64 = 1024 * 1024;
const DECODED_MOST: usize = 8 * 1024 * 1024;

/// A damaged photo would draw a blank circle, where none lets the color and initial show.
#[must_use]
pub fn readable_png(path: &Path) -> Option<Vec<u8>> {
    if std::fs::metadata(path).ok()?.len() > PICTURE_MOST {
        return None;
    }
    let bytes = std::fs::read(path).ok()?;
    decodes(&bytes).then_some(bytes)
}

fn decodes(bytes: &[u8]) -> bool {
    let limits = png::Limits {
        bytes: DECODED_MOST,
    };
    let decoder = png::Decoder::new_with_limits(std::io::Cursor::new(bytes), limits);
    let Ok(mut reader) = decoder.read_info() else {
        return false;
    };
    let Some(size) = reader
        .output_buffer_size()
        .filter(|size| *size <= DECODED_MOST)
    else {
        return false;
    };
    let mut buffer = vec![0; size];
    reader.next_frame(&mut buffer).is_ok()
}

#[cfg(test)]
pub(crate) const ONE_RED_PIXEL: [u8; 70] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0xf8, 0xcf, 0xc0, 0xf0,
    0x1f, 0x00, 0x05, 0x00, 0x01, 0xff, 0x89, 0x99, 0x3d, 0x1d, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45,
    0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
];

#[cfg(test)]
mod tests {
    use super::{ONE_RED_PIXEL, PICTURE_MOST, readable_png};

    #[test]
    fn only_a_png_that_decodes_to_the_end_is_a_picture() {
        let dir = tempfile::tempdir().unwrap();
        let at = |name: &str, bytes: &[u8]| {
            let path = dir.path().join(name);
            std::fs::write(&path, bytes).unwrap();
            path
        };

        let good = at("good.png", &ONE_RED_PIXEL);
        assert_eq!(readable_png(&good).as_deref(), Some(&ONE_RED_PIXEL[..]));

        assert_eq!(readable_png(&at("empty.png", &[])), None);
        assert_eq!(readable_png(&at("junk.png", b"png")), None);
        assert_eq!(readable_png(&at("header.png", &ONE_RED_PIXEL[..8])), None);
        assert_eq!(readable_png(&at("cut.png", &ONE_RED_PIXEL[..45])), None);
        let mut damaged = ONE_RED_PIXEL;
        damaged[45] ^= 0xff;
        assert_eq!(readable_png(&at("damaged.png", &damaged)), None);
        assert_eq!(readable_png(&dir.path().join("missing.png")), None);
        let big = usize::try_from(PICTURE_MOST).unwrap() + 1;
        assert_eq!(readable_png(&at("big.png", &vec![0; big])), None);

        let mut huge = Vec::new();
        let mut encoder = png::Encoder::new(&mut huge, 2048, 1100);
        encoder.set_color(png::ColorType::Rgba);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![0; 2048 * 1100 * 4]).unwrap();
        writer.finish().unwrap();
        assert!(huge.len() < 1024 * 1024);
        assert_eq!(readable_png(&at("huge.png", &huge)), None);
    }
}
