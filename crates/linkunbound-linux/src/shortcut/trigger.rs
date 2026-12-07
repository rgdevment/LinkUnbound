//! A trigger as settings spells it, read into the names the GlobalShortcuts portal expects.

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
    let named = match bare {
        "SPACE" => "space",
        "ENTER" | "RETURN" => "Return",
        "ESCAPE" | "ESC" => "Escape",
        "TAB" => "Tab",
        "MINUS" | "-" => "minus",
        "EQUAL" | "=" => "equal",
        "COMMA" | "," => "comma",
        "PERIOD" | "." => "period",
        "SLASH" | "/" => "slash",
        "SEMICOLON" | ";" => "semicolon",
        "QUOTE" | "'" => "apostrophe",
        "BACKQUOTE" | "`" => "grave",
        "BRACKETLEFT" | "[" => "bracketleft",
        "BRACKETRIGHT" | "]" => "bracketright",
        "BACKSLASH" | "\\" => "backslash",
        _ => return None,
    };
    Some(named.to_owned())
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
}
