use crate::platform::{Current, Tray as Hosting};
use linkunbound_core::Strings;

pub use crate::platform::{Asked, TrayHost};

pub type Tray = <Current as Hosting>::Host;

#[must_use]
pub fn install(words: &Strings) -> Option<Tray> {
    Current.host(words)
}

#[must_use]
pub fn image_from_png(bytes: &[u8]) -> Option<(u32, u32, Vec<u8>)> {
    let decoder = png::Decoder::new(std::io::Cursor::new(bytes));
    let mut reader = decoder.read_info().ok()?;
    let mut buffer = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut buffer).ok()?;
    buffer.truncate(info.buffer_size());
    Some((info.width, info.height, buffer))
}

#[cfg(test)]
mod tests {
    use super::image_from_png;
    use crate::platform::{Current, Tray};

    #[test]
    fn the_tray_picture_decodes_to_something_the_shell_can_show() {
        let (width, height, pixels) = image_from_png(Current.drawing()).expect("should decode");
        assert_eq!((width, height), (32, 32));
        assert_eq!(pixels.len(), (width * height * 4) as usize);
    }

    /// A template is recoloured from its alpha, so the glyph has to be drawn in it: a picture
    /// with no alpha would arrive as a menu bar icon of nothing.
    #[test]
    fn the_menu_bar_template_carries_the_glyph_in_its_alpha() {
        let template =
            include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png").as_slice();
        let (width, height, pixels) = image_from_png(template).expect("should decode");
        assert_eq!((width, height), (32, 32));
        let ink = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 0)
            .count();
        assert!(ink > 0, "a template with no alpha is an empty menu bar");
    }

    /// The colour icon is a full-colour 32 by 32 picture; the template is one ink told apart
    /// by alpha alone, so every pixel it draws has the same colour.
    #[test]
    fn the_colour_icon_has_many_inks_and_the_template_has_one() {
        let colour = include_bytes!("../../../app/src-tauri/icons/32x32.png").as_slice();
        let template =
            include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png").as_slice();
        let (width, height, pixels) = image_from_png(colour).expect("should decode");
        assert_eq!((width, height), (32, 32));
        let inks = |bytes: &[u8]| {
            let mut seen: Vec<[u8; 3]> = bytes
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|p| p[3] > 0)
                .map(|p| [p[0], p[1], p[2]])
                .collect();
            seen.sort_unstable();
            seen.dedup();
            seen.len()
        };
        assert!(inks(&pixels) > 1);
        let (_, _, glyph) = image_from_png(template).expect("should decode");
        assert_eq!(inks(&glyph), 1);
    }

    #[test]
    fn the_taskbar_gets_the_icon_in_colour_and_the_menu_bar_the_template() {
        let colour = include_bytes!("../../../app/src-tauri/icons/32x32.png").as_slice();
        let template =
            include_bytes!("../../../app/src-tauri/icons/menubar-template-32.png").as_slice();
        assert_ne!(colour, template);
        let handed = if <Current as Tray>::TEMPLATE {
            template
        } else {
            colour
        };
        assert_eq!(Current.drawing(), handed);
    }
}
