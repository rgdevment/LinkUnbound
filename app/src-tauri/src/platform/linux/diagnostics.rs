use gtk::glib;

use crate::platform::{Current, Diagnostics};

impl Diagnostics for Current {
    fn system_name(&self) -> String {
        std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|said| pretty_name(&said))
            .unwrap_or_else(|| "Linux".to_owned())
    }

    fn downloaded_as(&self) -> &'static str {
        "package"
    }

    /// The desktop XDG names, which a Spanish session calls Escritorio.
    fn desktop(&self) -> Option<std::path::PathBuf> {
        glib::user_special_dir(glib::UserDirectory::Desktop).filter(|desktop| desktop.is_dir())
    }

    fn copy_text(&self, text: &str) -> bool {
        let clipboard = gtk::Clipboard::get(&gtk::gdk::SELECTION_CLIPBOARD);
        clipboard.set_text(text);
        clipboard.store();
        true
    }
}

fn pretty_name(os_release: &str) -> Option<String> {
    os_release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map(|value| value.trim().trim_matches('"').to_owned())
        .filter(|name| !name.is_empty())
}

#[cfg(test)]
mod tests {
    use super::pretty_name;

    #[test]
    fn the_system_is_named_as_os_release_spells_it() {
        let said = "NAME=\"Ubuntu\"\nPRETTY_NAME=\"Ubuntu 26.04 LTS\"\nID=ubuntu\n";
        assert_eq!(pretty_name(said).as_deref(), Some("Ubuntu 26.04 LTS"));
        assert_eq!(
            pretty_name("PRETTY_NAME=Debian GNU/Linux 13\n").as_deref(),
            Some("Debian GNU/Linux 13")
        );
        assert_eq!(pretty_name("NAME=Fedora\n"), None);
        assert_eq!(pretty_name("PRETTY_NAME=\"\"\n"), None);
    }
}
