use linkunbound_core::fonts::Family;

/// No family is listed: the picker writes in the fallback.
pub fn families() -> Vec<Family> {
    Vec::new()
}

pub fn installed(_name: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_family_is_known() {
        assert!(families().is_empty());
        assert!(!installed("Inter"));
    }
}
