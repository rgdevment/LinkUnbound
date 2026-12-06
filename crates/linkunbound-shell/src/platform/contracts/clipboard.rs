pub trait Clipboard {
    /// Where the system's clipboard is Slint's, the picker copies through a hidden text field.
    const COPIES_THROUGH_THE_WINDOW: bool;

    /// False when it could not, so the picker says so. Through the window, the picker has already
    /// copied and this answers only whether it reached the clipboard.
    fn copy_text(&self, text: &str) -> bool;
}
