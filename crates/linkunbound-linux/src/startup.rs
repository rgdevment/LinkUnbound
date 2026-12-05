/// Starting with the session is refused, whichever way it is asked.
pub fn set(_enabled: bool) -> Result<(), String> {
    Err("notOnThisPlatform".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starting_with_the_session_is_refused_either_way() {
        assert_eq!(set(true).err().as_deref(), Some("notOnThisPlatform"));
        assert_eq!(set(false).err().as_deref(), Some("notOnThisPlatform"));
    }
}
