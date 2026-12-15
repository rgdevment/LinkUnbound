/// The stack walk on Linux does not say where an image starts: frames are counted from here.
// Only declared so its address is taken: nothing reads through it.
#[allow(unsafe_code)]
#[must_use]
pub fn image_base() -> Option<usize> {
    unsafe extern "C" {
        static __ehdr_start: u8;
    }
    Some((&raw const __ehdr_start) as usize)
}

#[cfg(test)]
mod tests {
    use super::image_base;

    fn mappings_of_the_executable() -> Vec<(usize, usize, usize)> {
        let exe = std::fs::canonicalize("/proc/self/exe").expect("the executable");
        let exe = exe.to_str().expect("a UTF-8 path");
        std::fs::read_to_string("/proc/self/maps")
            .expect("the mappings")
            .lines()
            .filter(|line| line.ends_with(exe))
            .map(|line| {
                let fields: Vec<&str> = line.split_whitespace().collect();
                let (start, end) = fields[0].split_once('-').expect("a range");
                let hex = |s: &str| usize::from_str_radix(s, 16).expect("hex");
                (hex(start), hex(end), hex(fields[2]))
            })
            .collect()
    }

    #[test]
    fn the_base_is_where_the_executable_is_mapped_from_its_first_byte() {
        let base = image_base().expect("a base");
        let mappings = mappings_of_the_executable();
        assert!(
            mappings
                .iter()
                .any(|&(start, _, offset)| start == base && offset == 0),
            "{base:#x} is not where the executable starts: {mappings:x?}"
        );
    }

    #[test]
    fn our_own_code_lies_past_the_base_inside_the_executable() {
        let base = image_base().expect("a base");
        let here = image_base as fn() -> Option<usize> as usize;
        assert!(here > base);
        assert!(
            mappings_of_the_executable()
                .iter()
                .any(|&(start, end, _)| (start..end).contains(&here)),
            "{here:#x} is not in the executable"
        );
    }
}
