//! The browser the end-to-end tests point a rule at: it opens nothing and writes down what it was
//! started with, one file per start, in the folder `LINKUNBOUND_FAKE_BROWSER_OUT` names.
//!
//! Each argument is followed by a NUL, which no argument can carry, so the file keeps empty ones,
//! spaces, quotes and line breaks exactly as they arrived.

use std::io::Write;

fn main() {
    let Some(dir) = std::env::var_os("LINKUNBOUND_FAKE_BROWSER_OUT") else {
        std::process::exit(2);
    };
    let mut record = Vec::new();
    for arg in std::env::args_os().skip(1) {
        record.extend_from_slice(arg.to_string_lossy().as_bytes());
        record.push(0);
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos());
    let dir = std::path::PathBuf::from(dir);
    let name = format!("{nanos:040}-{}.args", std::process::id());
    // Written under another name first, so a reader never finds half a record.
    let partial = dir.join(format!("{name}.partial"));
    let done = std::fs::File::create(&partial)
        .and_then(|mut file| file.write_all(&record))
        .and_then(|()| std::fs::rename(&partial, dir.join(&name)));
    if done.is_err() {
        std::process::exit(3);
    }
}
