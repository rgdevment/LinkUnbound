use crate::platform::{Browsers, Current};
use linkunbound_core::Browser;

impl Browsers for Current {
    fn installed(&self) -> Vec<Browser> {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_browser_is_found_where_nobody_is_asked() {
        assert!(Current.installed().is_empty());
    }
}
