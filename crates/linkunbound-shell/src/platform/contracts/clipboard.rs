pub trait Clipboard {
    /// False when it could not, so the picker says so.
    fn copy_text(&self, text: &str) -> bool;
}
