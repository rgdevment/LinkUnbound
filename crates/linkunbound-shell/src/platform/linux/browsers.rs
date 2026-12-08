use crate::platform::{Browsers, Current};
use linkunbound_core::Browser;

impl Browsers for Current {
    fn installed(&self) -> Vec<Browser> {
        linkunbound_linux::installed_browsers()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whatever_this_machine_lists_can_be_started_and_is_not_tabear() {
        for browser in Current.installed() {
            assert!(
                std::path::Path::new(&browser.exe).is_absolute(),
                "{browser:?}"
            );
            assert!(!browser.exe.contains("linkunbound-"), "{browser:?}");
        }
    }
}
