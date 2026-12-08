use crate::platform::{Current, Diagnostics};

impl Diagnostics for Current {
    fn system_name(&self) -> String {
        linkunbound_win::system_name()
    }

    fn downloaded_as(&self) -> &'static str {
        "installer"
    }

    /// Asked of the shell, because a Desktop moved to OneDrive is no longer under the profile.
    fn desktop(&self) -> Option<std::path::PathBuf> {
        linkunbound_win::desktop().filter(|desktop| desktop.is_dir())
    }

    fn copy_text(&self, text: &str) -> bool {
        linkunbound_win::copy_text(text)
    }
}
