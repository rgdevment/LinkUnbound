/// Starting with the session is refused, whichever way it is asked.
pub fn set(_enabled: bool) -> Result<(), String> {
    Err("notOnThisPlatform".to_owned())
}

/// Nothing starts tabear with the session yet.
pub fn is_on() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_with_the_session_is_refused_either_way_and_stays_off() {
        assert_eq!(set(true).err().as_deref(), Some("notOnThisPlatform"));
        assert_eq!(set(false).err().as_deref(), Some("notOnThisPlatform"));
        assert!(!is_on());
    }
}
