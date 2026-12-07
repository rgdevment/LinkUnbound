//! Whether the copy Slint made through `arboard` reached a clipboard: data-control, else X11.

use std::env;

/// Mutter and Muffin offer no data-control: only XWayland, through `DISPLAY`, takes the copy.
const WITHOUT_DATA_CONTROL: [&str; 3] = ["GNOME", "Pantheon", "X-Cinnamon"];

pub fn copy_text(text: &str) -> bool {
    !text.is_empty()
        && reaches_a_clipboard(
            is_set("DISPLAY"),
            is_set("WAYLAND_DISPLAY"),
            &env::var("XDG_CURRENT_DESKTOP").unwrap_or_default(),
        )
}

fn is_set(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| !value.is_empty())
}

fn reaches_a_clipboard(x11: bool, wayland: bool, desktops: &str) -> bool {
    x11 || wayland
        && !desktops
            .split(':')
            .any(|desktop| WITHOUT_DATA_CONTROL.contains(&desktop))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_to_copy_is_never_copied() {
        assert!(!copy_text(""));
    }

    #[test]
    fn x11_reaches_it_on_any_desktop() {
        for desktops in ["", "ubuntu:GNOME", "KDE"] {
            assert!(reaches_a_clipboard(true, false, desktops), "{desktops}");
            assert!(reaches_a_clipboard(true, true, desktops), "{desktops}");
        }
    }

    #[test]
    fn mutter_without_xwayland_has_no_way_there() {
        for desktops in ["GNOME", "ubuntu:GNOME", "Pantheon", "X-Cinnamon"] {
            assert!(!reaches_a_clipboard(false, true, desktops), "{desktops}");
        }
    }

    #[test]
    fn a_compositor_with_data_control_needs_no_xwayland() {
        for desktops in ["KDE", "sway", ""] {
            assert!(reaches_a_clipboard(false, true, desktops), "{desktops}");
        }
    }

    #[test]
    fn no_display_server_reaches_nothing() {
        assert!(!reaches_a_clipboard(false, false, "KDE"));
    }

    #[test]
    fn a_gnome_session_is_found_among_several_desktops() {
        for desktops in [
            "GNOME-Classic:GNOME",
            "ubuntu:GNOME",
            "Pantheon:GNOME",
            "X-GNOME:Pantheon",
        ] {
            assert!(!reaches_a_clipboard(false, true, desktops), "{desktops}");
        }
    }

    #[test]
    fn desktops_that_only_resemble_gnome_still_have_data_control() {
        for desktops in [
            "GNOME-Classic",
            "gnome",
            "pantheon",
            "GNOMEX",
            "MATE",
            "COSMIC",
        ] {
            assert!(reaches_a_clipboard(false, true, desktops), "{desktops}");
        }
    }

    #[test]
    fn stray_separators_in_the_desktop_list_change_nothing() {
        assert!(!reaches_a_clipboard(false, true, ":GNOME:"));
        assert!(!reaches_a_clipboard(false, true, "::Pantheon"));
        assert!(reaches_a_clipboard(false, true, ":::"));
        assert!(reaches_a_clipboard(true, false, ":GNOME:"));
    }
}
