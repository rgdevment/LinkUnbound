pub use linkunbound_core::Claim;

pub trait Shortcut {
    /// Never blocks: a desktop that has to ask the person asks only when `asked`, and answers later.
    fn claim(&self, wanted: Option<&str>, asked: bool) -> Claim;

    fn settled(&self) -> Option<Claim>;

    fn pressed(&self) -> bool;

    /// Quitting ends the hold, not what the desktop approved: that outlives the run.
    fn let_go(&self) {
        let _ = self.claim(None, false);
    }

    /// Drops what the hold keeps in a thread-local, before `main` returns and the TLS go.
    fn put_down(&self) {}
}
