use crate::platform::{Browsers, Current};
use linkunbound_core::Browser;

impl Browsers for Current {
    fn installed(&self) -> Vec<Browser> {
        Vec::new()
    }
}
