//! A trigger as settings spells it, read into the names the GlobalShortcuts portal expects.

/// The keys with a name, as settings spells them and as xkb does.
const NAMED: [(&str, &str); 15] = [
    ("Space", "space"),
    ("Enter", "Return"),
    ("Escape", "Escape"),
    ("Tab", "Tab"),
    ("Minus", "minus"),
    ("Equal", "equal"),
    ("Comma", "comma"),
    ("Period", "period"),
    ("Slash", "slash"),
    ("Semicolon", "semicolon"),
    ("Quote", "apostrophe"),
    ("Backquote", "grave"),
    ("BracketLeft", "bracketleft"),
    ("BracketRight", "bracketright"),
    ("Backslash", "backslash"),
];

const SPELLED_MODIFIERS: [&str; 4] = ["Ctrl", "Alt", "Shift", "Super"];

#[must_use]
pub fn xdg_trigger(spelled: &str) -> Option<String> {
    let mut modifiers: Vec<&'static str> = Vec::new();
    let mut key = None;
    for part in spelled.split('+').map(str::trim) {
        match modifier(part) {
            Some(named) if !modifiers.contains(&named) => modifiers.push(named),
            Some(_) => {}
            None if key.is_none() => key = Some(keysym(part)?),
            None => return None,
        }
    }
    let key = key?;
    Some(
        modifiers
            .into_iter()
            .chain([key.as_str()])
            .collect::<Vec<_>>()
            .join("+"),
    )
}

fn modifier(part: &str) -> Option<&'static str> {
    Some(match part.to_ascii_uppercase().as_str() {
        "CTRL" | "CONTROL" => "CTRL",
        "ALT" | "OPTION" => "ALT",
        "SHIFT" => "SHIFT",
        "SUPER" | "META" | "COMMAND" | "CMD" | "WIN" => "LOGO",
        _ => return None,
    })
}

fn keysym(part: &str) -> Option<String> {
    let upper = part.to_ascii_uppercase();
    let bare = upper
        .strip_prefix("KEY")
        .or_else(|| upper.strip_prefix("DIGIT"))
        .filter(|rest| rest.len() == 1)
        .unwrap_or(&upper);
    let mut chars = bare.chars();
    if let (Some(only), None) = (chars.next(), chars.next())
        && only.is_ascii_alphanumeric()
    {
        return Some(only.to_ascii_lowercase().to_string());
    }
    if let Some(number) = bare.strip_prefix('F')
        && !number.starts_with('0')
        && let Ok(n) = number.parse::<u8>()
        && (1..=24).contains(&n)
    {
        return Some(format!("F{n}"));
    }
    let spelled = match bare {
        "RETURN" => "ENTER",
        "ESC" => "ESCAPE",
        "-" => "MINUS",
        "=" => "EQUAL",
        "," => "COMMA",
        "." => "PERIOD",
        "/" => "SLASH",
        ";" => "SEMICOLON",
        "'" => "QUOTE",
        "`" => "BACKQUOTE",
        "[" => "BRACKETLEFT",
        "]" => "BRACKETRIGHT",
        "\\" => "BACKSLASH",
        other => other,
    };
    NAMED
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(spelled))
        .map(|(_, xkb)| (*xkb).to_owned())
}

/// In settings' own spelling and order: `Press <Shift><Alt>l` is `Alt+Shift+L`.
#[must_use]
pub fn shown_trigger(description: &str) -> String {
    let said = description.trim();
    let accelerator = said.find('<').map_or_else(
        || said.split_whitespace().last().unwrap_or_default(),
        |start| &said[start..],
    );
    spelled(accelerator).unwrap_or_else(|| {
        said.strip_prefix("Press ")
            .map(str::trim)
            .filter(|rest| !rest.is_empty())
            .unwrap_or(said)
            .to_owned()
    })
}

fn spelled(accelerator: &str) -> Option<String> {
    let mut held = [false; SPELLED_MODIFIERS.len()];
    let mut rest = accelerator;
    while let Some(after) = rest.strip_prefix('<') {
        let (name, tail) = after.split_once('>')?;
        held[accelerator_modifier(name)?] = true;
        rest = tail;
    }
    let key = spelled_key(rest)?;
    Some(
        SPELLED_MODIFIERS
            .iter()
            .zip(held)
            .filter_map(|(name, on)| on.then_some(*name))
            .chain([key.as_str()])
            .collect::<Vec<_>>()
            .join("+"),
    )
}

fn accelerator_modifier(name: &str) -> Option<usize> {
    Some(match name.to_ascii_lowercase().as_str() {
        "control" | "ctrl" | "ctl" | "primary" => 0,
        "alt" | "mod1" => 1,
        "shift" => 2,
        "super" | "meta" | "mod4" => 3,
        _ => return None,
    })
}

fn spelled_key(keysym: &str) -> Option<String> {
    let mut chars = keysym.chars();
    if let (Some(only), None) = (chars.next(), chars.next())
        && only.is_ascii_alphanumeric()
    {
        return Some(only.to_ascii_uppercase().to_string());
    }
    if let Some(number) = keysym.strip_prefix(['F', 'f'])
        && !number.starts_with('0')
        && let Ok(n) = number.parse::<u8>()
        && (1..=24).contains(&n)
    {
        return Some(format!("F{n}"));
    }
    let keysym = if keysym == "KP_Enter" {
        "Return"
    } else {
        keysym
    };
    NAMED
        .iter()
        .find(|(_, xkb)| xkb.eq_ignore_ascii_case(keysym))
        .map(|(name, _)| (*name).to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_becomes_its_lowercase_keysym() {
        for letter in 'A'..='Z' {
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{letter}")),
                Some(format!("CTRL+{}", letter.to_ascii_lowercase()))
            );
        }
    }

    #[test]
    fn every_key_spelling_of_a_letter_becomes_its_lowercase_keysym() {
        assert_eq!(xdg_trigger("KeyL"), Some("l".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+KeyL"), Some("CTRL+l".to_owned()));
    }

    #[test]
    fn every_digit_becomes_itself_bare_or_spelled_as_a_digit_key() {
        for digit in 0..=9 {
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{digit}")),
                Some(format!("CTRL+{digit}"))
            );
            assert_eq!(
                xdg_trigger(&format!("Ctrl+Digit{digit}")),
                Some(format!("CTRL+{digit}"))
            );
        }
    }

    #[test]
    fn every_function_key_up_to_f24_keeps_its_name() {
        for n in 1..=24 {
            assert_eq!(xdg_trigger(&format!("Alt+F{n}")), Some(format!("ALT+F{n}")));
        }
    }

    #[test]
    fn a_lone_function_key_has_no_modifiers() {
        assert_eq!(xdg_trigger("F9"), Some("F9".to_owned()));
    }

    #[test]
    fn named_keys_use_their_xkb_names() {
        assert_eq!(xdg_trigger("Ctrl+Space"), Some("CTRL+space".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+Escape"), Some("CTRL+Escape".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+Enter"), Some("CTRL+Return".to_owned()));
        assert_eq!(xdg_trigger("Ctrl+Tab"), Some("CTRL+Tab".to_owned()));
    }

    #[test]
    fn punctuation_keys_use_their_xkb_names() {
        let cases = [
            ("Minus", "minus"),
            ("Equal", "equal"),
            ("Comma", "comma"),
            ("Period", "period"),
            ("Slash", "slash"),
            ("Semicolon", "semicolon"),
            ("Quote", "apostrophe"),
            ("Backquote", "grave"),
            ("BracketLeft", "bracketleft"),
            ("BracketRight", "bracketright"),
            ("Backslash", "backslash"),
        ];
        for (spelled, keysym) in cases {
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{spelled}")),
                Some(format!("CTRL+{keysym}"))
            );
        }
    }

    #[test]
    fn modifiers_use_the_names_of_the_xdg_spec() {
        assert_eq!(xdg_trigger("Ctrl+A"), Some("CTRL+a".to_owned()));
        assert_eq!(xdg_trigger("Control+A"), Some("CTRL+a".to_owned()));
        assert_eq!(xdg_trigger("Alt+A"), Some("ALT+a".to_owned()));
        assert_eq!(xdg_trigger("Shift+A"), Some("SHIFT+a".to_owned()));
        assert_eq!(xdg_trigger("Super+A"), Some("LOGO+a".to_owned()));
        assert_eq!(xdg_trigger("Meta+A"), Some("LOGO+a".to_owned()));
    }

    #[test]
    fn modifiers_keep_the_order_they_were_spelled_in() {
        assert_eq!(xdg_trigger("Ctrl+Shift+L"), Some("CTRL+SHIFT+l".to_owned()));
        assert_eq!(xdg_trigger("Alt+Shift+L"), Some("ALT+SHIFT+l".to_owned()));
        assert_eq!(
            xdg_trigger("Control+Alt+Digit1"),
            Some("CTRL+ALT+1".to_owned())
        );
    }

    #[test]
    fn a_trigger_is_read_regardless_of_case() {
        assert_eq!(xdg_trigger("ctrl+shift+l"), Some("CTRL+SHIFT+l".to_owned()));
    }

    #[test]
    fn a_repeated_modifier_is_named_once() {
        assert_eq!(xdg_trigger("Ctrl+Control+L"), Some("CTRL+l".to_owned()));
    }

    #[test]
    fn a_trigger_without_a_key_is_refused() {
        assert_eq!(xdg_trigger(""), None);
        assert_eq!(xdg_trigger("Shift"), None);
        assert_eq!(xdg_trigger("Ctrl+Shift"), None);
    }

    #[test]
    fn a_trigger_with_two_keys_is_refused() {
        assert_eq!(xdg_trigger("Ctrl+A+B"), None);
    }

    #[test]
    fn an_unknown_key_is_refused() {
        assert_eq!(xdg_trigger("Ctrl+Banana"), None);
    }

    #[test]
    fn function_keys_out_of_range_or_padded_are_refused() {
        assert_eq!(xdg_trigger("F0"), None);
        assert_eq!(xdg_trigger("F25"), None);
        assert_eq!(xdg_trigger("F01"), None);
    }

    #[test]
    fn a_gnome_description_reads_as_settings_spells_it() {
        assert_eq!(shown_trigger("Press <Shift><Alt>l"), "Alt+Shift+L");
        assert_eq!(shown_trigger("Press <Control><Shift>l"), "Ctrl+Shift+L");
        assert_eq!(shown_trigger("Press <Primary><Super>1"), "Ctrl+Super+1");
        assert_eq!(shown_trigger("Press <Alt>F5"), "Alt+F5");
        assert_eq!(shown_trigger("Press <Ctrl>space"), "Ctrl+Space");
        assert_eq!(shown_trigger("Press <Mod1><Mod4>Return"), "Alt+Super+Enter");
    }

    #[test]
    fn a_description_in_another_language_is_read_by_its_accelerator() {
        assert_eq!(shown_trigger("Pulsa <Shift><Alt>l"), "Alt+Shift+L");
        assert_eq!(shown_trigger("Press F9"), "F9");
    }

    #[test]
    fn every_named_key_reads_back_as_settings_spells_it() {
        for (name, xkb) in NAMED {
            assert_eq!(
                shown_trigger(&format!("<Control>{xkb}")),
                format!("Ctrl+{name}")
            );
            assert_eq!(
                xdg_trigger(&format!("Ctrl+{name}")),
                Some(format!("CTRL+{xkb}"))
            );
        }
        assert_eq!(shown_trigger("<Control>KP_Enter"), "Ctrl+Enter");
    }

    #[test]
    fn what_settings_wrote_already_reads_the_same() {
        for spelled in ["Alt+Shift+L", "Ctrl+Space", "F9", "CTRL+SHIFT+l"] {
            assert_eq!(shown_trigger(spelled), spelled);
            assert_eq!(shown_trigger(&shown_trigger(spelled)), spelled);
        }
    }

    #[test]
    fn what_is_not_an_accelerator_loses_only_the_press() {
        assert_eq!(shown_trigger("Press <Hyper>l"), "<Hyper>l");
        assert_eq!(shown_trigger("Press <Shift>"), "<Shift>");
        assert_eq!(shown_trigger("Press <Shift"), "<Shift");
        assert_eq!(shown_trigger("Press Ctrl+Banana"), "Ctrl+Banana");
        assert_eq!(shown_trigger("Strg+Alt+L"), "Strg+Alt+L");
        assert_eq!(shown_trigger("Press "), "Press");
        assert_eq!(shown_trigger("   "), "");
    }
}
