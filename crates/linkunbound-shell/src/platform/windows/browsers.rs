use crate::platform::{Browsers, Current};
use linkunbound_core::Browser;

impl Browsers for Current {
    fn installed(&self) -> Vec<Browser> {
        linkunbound_win::installed_browsers()
    }
}
