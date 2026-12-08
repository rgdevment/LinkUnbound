use crate::platform::{Current, Diagnostics};

impl Diagnostics for Current {
    fn system_name(&self) -> String {
        linkunbound_win::system_name()
    }

    fn downloaded_as(&self) -> &'static str {
        "installer"
    }

    fn copy_text(&self, text: &str) -> bool {
        linkunbound_win::copy_text(text)
    }
}
