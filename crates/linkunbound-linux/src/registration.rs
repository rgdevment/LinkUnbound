/// Nothing is declared to the desktop yet, so this copy is neither installed nor the default.
pub fn is_bundled() -> bool {
    false
}

pub fn is_default_browser() -> bool {
    false
}

pub fn association_report() -> Vec<(String, bool)> {
    Vec::new()
}

pub fn register() -> Result<(), String> {
    Err("notOnThisPlatform".to_owned())
}

pub fn unregister() -> Result<(), String> {
    Err("notOnThisPlatform".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_registered_and_both_ways_are_refused() {
        assert!(!is_bundled());
        assert!(!is_default_browser());
        assert!(association_report().is_empty());
        assert_eq!(register().err().as_deref(), Some("notOnThisPlatform"));
        assert_eq!(unregister().err().as_deref(), Some("notOnThisPlatform"));
    }
}
