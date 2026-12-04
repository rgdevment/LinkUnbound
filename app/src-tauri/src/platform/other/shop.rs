use crate::platform::{Current, Shop};

/// No store sells this build: every answer is the contract's default.
impl Shop for Current {}

#[cfg(test)]
mod tests {
    use crate::platform::Current;
    use crate::platform::fake::{self, OtherLike};

    #[test]
    fn it_sells_nothing_like_its_untold_double() {
        fake::sells_nothing_like_its_untold_double::<OtherLike>(&Current);
    }
}
