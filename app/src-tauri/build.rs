fn main() {
    slint_version();
    tauri_build::build();
}

/// The report names the Slint the resident was built with, read from the lock file so it never
/// drifts from what shipped.
fn slint_version() {
    let lock = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Cargo.lock");
    println!("cargo:rerun-if-changed={}", lock.display());
    let text = std::fs::read_to_string(&lock).unwrap_or_default();
    let version = text
        .split("[[package]]")
        .find(|block| block.lines().any(|line| line.trim() == "name = \"slint\""))
        .and_then(|block| {
            block
                .lines()
                .find_map(|line| line.trim().strip_prefix("version = \""))
                .and_then(|rest| rest.strip_suffix('"'))
        })
        .unwrap_or("unknown")
        .to_owned();
    println!("cargo:rustc-env=TABEAR_SLINT={version}");
}
