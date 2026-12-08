use winreg::RegKey;
use winreg::enums::HKEY_LOCAL_MACHINE;

/// The edition, release and build a report opens with, such as
/// `Windows 11 Pro 24H2 (build 26100.2605)`. Windows 11 still calls itself 10 in the registry.
#[must_use]
pub fn system_name() -> String {
    let Ok(key) = RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
    else {
        return "Windows".to_owned();
    };
    let read = |name: &str| key.get_value::<String, _>(name).unwrap_or_default();
    let build = read("CurrentBuildNumber");
    let name = read("ProductName");
    let name = if build.parse::<u32>().is_ok_and(|it| it >= 22_000) {
        name.replace("Windows 10", "Windows 11")
    } else {
        name
    };
    let patch = key
        .get_value::<u32, _>("UBR")
        .map(|it| format!(".{it}"))
        .unwrap_or_default();
    // `DisplayVersion` arrived with 20H2; earlier releases only wrote `ReleaseId`.
    let release = Some(read("DisplayVersion"))
        .filter(|it| !it.is_empty())
        .unwrap_or_else(|| read("ReleaseId"));
    if release.is_empty() {
        format!("{name} (build {build}{patch})")
    } else {
        format!("{name} {release} (build {build}{patch})")
    }
}
