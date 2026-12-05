use linkunbound_core::Browser;

/// Nobody is asked yet, so no browser is found.
pub fn installed_browsers() -> Vec<Browser> {
    Vec::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_browser_is_found() {
        assert!(installed_browsers().is_empty());
    }
}
