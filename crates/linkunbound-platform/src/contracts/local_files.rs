use std::path::{Path, PathBuf};

/// What Windows is registered for, and no more: a type the shell offers to open and then refuses
/// is a double click that ends in the settings window.
pub const WINDOWS_WEB_FILE_EXTENSIONS: &[&str] = &[
    "htm", "html", "xhtml", "xht", "pdf", "svg", "mhtml", "mht", "shtml", "webp", "avif",
];

/// What the bundle declares in `Info.plist`, both lists apart so either can be checked anywhere.
pub const MAC_WEB_FILE_EXTENSIONS: &[&str] = &["html", "htm", "xhtml", "svg", "pdf", "webp"];

/// What a Linux browser opens from disk, and every one of them a type Windows opens too.
pub const LINUX_WEB_FILE_EXTENSIONS: &[&str] =
    &["html", "htm", "xhtml", "shtml", "svg", "mht", "mhtml"];

/// The shape of the path a desktop hands the shell in place of a link, if it ever hands one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BarePaths {
    /// Only links arrive: a document comes as a `file:` URL or through an event of its own.
    Never,
    /// Explorer writes a drive letter, a colon and a separator.
    Drive,
    /// `xdg-open` and GIO expand `%u` to an absolute path for a document on this machine.
    Posix,
}

pub trait LocalFiles {
    const WEB_FILE_EXTENSIONS: &'static [&'static str];
    const BARE_PATHS: BarePaths;

    /// From the path alone: probing `\\host\share` hands the person's NTLM hash to `host`.
    fn on_this_machine(&self, path: &Path) -> bool;

    fn settled(&self, path: &Path) -> Option<PathBuf>;
}

#[cfg(test)]
mod tests {
    use super::{LINUX_WEB_FILE_EXTENSIONS, MAC_WEB_FILE_EXTENSIONS, WINDOWS_WEB_FILE_EXTENSIONS};

    #[test]
    fn every_type_the_mac_bundle_declares_is_one_the_mac_list_holds() {
        let plist = include_str!("../../../../app/src-tauri/Info.plist");
        let (_, declared) = plist
            .split_once("<key>LSItemContentTypes</key>")
            .expect("the bundle declares document types");
        let (declared, _) = declared.split_once("</array>").expect("a closed list");
        let mut covered: Vec<&str> = Vec::new();
        for kind in declared.split("<string>").skip(1) {
            let kind = kind.split("</string>").next().unwrap_or_default();
            let extensions: &[&str] = match kind {
                "public.html" => &["html", "htm"],
                "public.xhtml" => &["xhtml"],
                "public.svg-image" => &["svg"],
                "com.adobe.pdf" => &["pdf"],
                "org.webmproject.webp" => &["webp"],
                other => panic!("{other} is declared and this test does not know its extension"),
            };
            for extension in extensions {
                assert!(MAC_WEB_FILE_EXTENSIONS.contains(extension), "{extension}");
            }
            covered.extend(extensions);
        }
        for extension in MAC_WEB_FILE_EXTENSIONS {
            assert!(covered.contains(extension), ".{extension} is never offered");
        }
    }

    #[test]
    fn whatever_a_mac_opens_windows_opens_too() {
        for extension in MAC_WEB_FILE_EXTENSIONS {
            assert!(
                WINDOWS_WEB_FILE_EXTENSIONS.contains(extension),
                "{extension}"
            );
        }
    }

    #[test]
    fn whatever_linux_opens_windows_opens_too() {
        for extension in LINUX_WEB_FILE_EXTENSIONS {
            assert!(
                WINDOWS_WEB_FILE_EXTENSIONS.contains(extension),
                "{extension}"
            );
        }
    }
}
