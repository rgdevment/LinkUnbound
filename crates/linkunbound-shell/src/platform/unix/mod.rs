//! Shared by `macos/`, `linux/` and `other/`, not a system: the socket, its lock, the `Channel` and the `OpenWith` of each.

pub(super) mod channel;
mod open_with;
