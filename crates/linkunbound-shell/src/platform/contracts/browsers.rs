use linkunbound_core::Browser;

pub trait Browsers {
    /// As the system lists them: mixing in what was saved and ordering stay with `catalogue`.
    fn installed(&self) -> Vec<Browser>;
}
