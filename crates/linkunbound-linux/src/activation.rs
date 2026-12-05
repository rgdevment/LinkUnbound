//! The xdg-activation token a link arrived with, handed to the next window.

/// No token is kept yet, so the window opens without one.
pub fn take_pending() -> Option<String> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_token_is_pending() {
        assert_eq!(take_pending(), None);
    }
}
