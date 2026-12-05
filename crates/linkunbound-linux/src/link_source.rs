//! Which app the link was clicked in, with no process asked: nobody is traced.

use linkunbound_core::Origin;

pub fn source_app() -> Option<Origin> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_link_is_traced_to_an_app() {
        assert_eq!(source_app(), None);
    }
}
