//! What every Unix but macOS gets today, branch by branch, arrives here with each capability.

mod legacy;

/// The installed browsers, until the resident's `Browsers` contract takes them.
pub fn browsers() -> Vec<linkunbound_core::Browser> {
    Vec::new()
}
