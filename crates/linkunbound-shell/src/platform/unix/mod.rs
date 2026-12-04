//! Shared by `macos/` and `other/`, not a system: the socket, its lock, the `Channel` and the `OpenWith` of both.

pub(super) mod channel;
mod open_with;
