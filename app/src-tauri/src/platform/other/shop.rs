use crate::platform::{Current, Shop};

/// No store sells this build: every answer is the contract's default.
impl Shop for Current {}
