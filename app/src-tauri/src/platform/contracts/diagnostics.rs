/// What the diagnostic report asks the system about itself. Where a system answers nothing, the
/// report still reads: the bare name of the system, and no clipboard.
pub trait Diagnostics {
    /// The system's name, release and build, as the report's `system` line opens.
    fn system_name(&self) -> String {
        std::env::consts::OS.to_owned()
    }

    /// What a copy installed outside any store is called on this system.
    fn downloaded_as(&self) -> &'static str {
        "download"
    }

    /// The folder the person sees as their desktop, wherever it was moved; `None` when there is
    /// none to write to.
    fn desktop(&self) -> Option<std::path::PathBuf> {
        std::env::var_os("HOME")
            .map(|home| std::path::PathBuf::from(home).join("Desktop"))
            .filter(|desktop| desktop.is_dir())
    }

    /// Puts the text on the system clipboard; false where it could not.
    fn copy_text(&self, _text: &str) -> bool {
        false
    }
}
