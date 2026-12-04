/// Constants, so the compiler still drops the branch a system never takes, as `cfg!` does today.
pub trait Facts {
    const EXE_SUFFIX: &'static str;
    const FALLBACK_FONT: &'static str;
    const LOCKS_OPEN_FILES: bool;
}
