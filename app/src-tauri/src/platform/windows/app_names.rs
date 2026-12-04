use crate::platform::{AppNames, Current};

/// An app is named by its file on Windows: every answer is the contract's default.
impl AppNames for Current {}

#[cfg(test)]
mod tests {
    use crate::platform::Current;
    use crate::platform::fake::{self, WindowsLike};

    #[test]
    fn it_names_nothing_like_its_untold_double() {
        fake::names_nothing_like_its_untold_double::<WindowsLike>(&Current);
    }
}
