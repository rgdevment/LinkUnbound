use crate::platform::{Current, Diagnostics};

impl Diagnostics for Current {
    fn system_name(&self) -> String {
        let said = std::process::Command::new("/usr/bin/sw_vers")
            .arg("-productVersion")
            .output()
            .ok()
            .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
            .unwrap_or_default();
        format!("macOS {said}")
    }

    fn copy_text(&self, text: &str) -> bool {
        linkunbound_mac::copy_text(text)
    }
}
