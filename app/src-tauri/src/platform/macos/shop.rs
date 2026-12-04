use crate::platform::{Current, Shop};

/// No store sells this build on a Mac: every answer is the contract's default.
impl Shop for Current {}

#[cfg(test)]
mod tests {
    use crate::platform::Current;
    use crate::platform::fake::{self, MacLike};

    #[test]
    fn it_sells_nothing_like_its_untold_double() {
        fake::sells_nothing_like_its_untold_double::<MacLike>(&Current);
    }
}
