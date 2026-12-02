use std::path::{Path, PathBuf};

#[path = "../build/locales.rs"]
#[allow(dead_code)]
mod locales;

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("linkunbound-locales-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("a place to write");
        Self(root)
    }

    fn put(&self, file: &str, text: &str) -> &Self {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().expect("a file is in a folder")).expect("its folder");
        std::fs::write(path, text).expect("written");
        self
    }

    fn language(&self, code: &str, tray: &str, picker: &str) -> &Self {
        self.put(
            &format!("{code}/meta.json"),
            &format!(r#"{{"name": "{code}"}}"#),
        )
        .put(&format!("{code}/shell/tray.json"), tray)
        .put(&format!("{code}/shell/picker.json"), picker)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn english(folder: &Folder) -> &Folder {
    folder.language(
        "en",
        r#"{"tray_quit": "Exit", "tray_settings": "Settings"}"#,
        r#"{"picker_title": "Open with"}"#,
    )
}

fn refusal(folder: &Folder) -> String {
    match locales::load(folder.path()) {
        Ok(_) => panic!("the folder was taken as it is"),
        Err(why) => why,
    }
}

#[test]
fn a_regional_language_falls_back_to_its_primary_one_then_to_english_key_by_key() {
    let folder = Folder::new("chain");
    english(&folder)
        .language("es", r#"{"tray_quit": "Salir"}"#, "{}")
        .language("es-CL", "{}", r#"{"picker_title": "Abrir con, po"}"#);

    let found = locales::load(folder.path()).expect("a valid folder");
    let chilean = found
        .languages
        .iter()
        .find(|l| l.code == "es-CL")
        .expect("es-CL is a language");
    assert_eq!(chilean.shell["tray_quit"], "Salir", "from es");
    assert_eq!(chilean.shell["picker_title"], "Abrir con, po", "its own");
    assert_eq!(chilean.shell["tray_settings"], "Settings", "from en");
    assert_eq!(chilean.name, "es-CL");
}

#[test]
fn a_regional_language_without_its_primary_one_falls_back_to_english() {
    let folder = Folder::new("orphan");
    english(&folder).language("pt-BR", r#"{"tray_quit": "Sair"}"#, "{}");

    let found = locales::load(folder.path()).expect("a valid folder");
    let brazilian = found
        .languages
        .iter()
        .find(|l| l.code == "pt-BR")
        .expect("pt-BR is a language");
    assert_eq!(brazilian.shell["tray_quit"], "Sair");
    assert_eq!(brazilian.shell["picker_title"], "Open with");
}

#[test]
fn a_folder_without_meta_json_is_not_a_language() {
    let folder = Folder::new("no-meta");
    english(&folder).put("drafts/shell/tray.json", "{}");

    let found = locales::load(folder.path()).expect("a valid folder");
    let codes: Vec<&str> = found.languages.iter().map(|l| l.code.as_str()).collect();
    assert_eq!(codes, ["en"]);
}

#[test]
fn a_missing_shell_file_says_which_and_where_to_copy_it_from() {
    let folder = Folder::new("missing");
    english(&folder)
        .put("es-CL/meta.json", r#"{"name": "Español de Chile"}"#)
        .put("es-CL/shell/picker.json", "{}");

    assert_eq!(
        refusal(&folder),
        "locales/es-CL is missing shell/tray.json: copy it from locales/en/shell/"
    );
}

#[test]
fn a_file_named_in_other_capitals_is_told_its_right_name() {
    let folder = Folder::new("capitals");
    english(&folder)
        .put("es/meta.json", r#"{"name": "Español"}"#)
        .put("es/shell/Tray.json", "{}")
        .put("es/shell/picker.json", "{}");

    assert_eq!(
        refusal(&folder),
        "locales/es/shell/Tray.json must be named tray.json, as in locales/en/shell/"
    );
}

#[test]
fn a_shell_file_english_lacks_is_refused() {
    let folder = Folder::new("extra");
    english(&folder)
        .language("es", "{}", "{}")
        .put("es/shell/extras.json", "{}");

    assert!(refusal(&folder).starts_with("locales/es has shell/extras.json"));
}

#[test]
fn a_key_in_two_files_of_one_language_is_refused() {
    let folder = Folder::new("twice");
    english(&folder).language(
        "es",
        r#"{"tray_quit": "Salir"}"#,
        r#"{"tray_quit": "Salir"}"#,
    );

    assert_eq!(
        refusal(&folder),
        "locales/es: the key tray_quit is in both shell/picker.json and shell/tray.json: keep it in one"
    );
}

#[test]
fn two_folders_naming_the_same_language_are_refused() {
    let folder = Folder::new("same");
    english(&folder)
        .language("pt-BR", "{}", "{}")
        .language("pt_br", "{}", "{}");

    assert!(refusal(&folder).contains("name the same language"));
}

#[test]
fn a_word_that_is_not_text_is_refused() {
    let folder = Folder::new("number");
    english(&folder).language("es", r#"{"tray_quit": 3}"#, "{}");

    assert_eq!(
        refusal(&folder),
        "locales/es/shell/tray.json: tray_quit is not text"
    );
}

#[test]
fn the_real_folder_loads() {
    let real = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../locales");
    let found = locales::load(&real).expect("locales/ is valid");
    assert!(found.languages.iter().any(|l| l.code == "es"));
    assert!(found.keys.iter().any(|(k, _)| k == "tray_quit"));
}
