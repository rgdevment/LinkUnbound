fn main() {
    slint_version();
    feed_keys();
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

/// A build that names feed keys carries both, SLH-DSA and distinct, or it does not build at all.
fn feed_keys() {
    println!("cargo:rerun-if-env-changed=TABEAR_FEED_KEY");
    println!("cargo:rerun-if-env-changed=TABEAR_FEED_SPARE");
    let read = |name: &str| std::env::var(name).unwrap_or_default().trim().to_owned();
    let (main, spare) = (read("TABEAR_FEED_KEY"), read("TABEAR_FEED_SPARE"));
    if main.is_empty() && spare.is_empty() {
        return;
    }
    for key in [&main, &spare] {
        assert!(
            slh_dsa(key),
            "«{key}» is not an SLH-DSA minisign public key"
        );
    }
    assert_ne!(main, spare, "the spare feed key is the main one");
}

fn slh_dsa(key: &str) -> bool {
    key.len() == 56
        && key.starts_with("U0")
        && key
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'+' || byte == b'/')
}
