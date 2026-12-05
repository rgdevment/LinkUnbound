//! Where the pointer is and how much room there is, with nobody asked: the picker centres itself.

pub fn cursor() -> Option<(i32, i32)> {
    None
}

pub fn work_area_at(_x: i32, _y: i32) -> Option<(i32, i32, i32, i32)> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_is_placed() {
        assert_eq!(cursor(), None);
        assert_eq!(work_area_at(10, 10), None);
    }
}
