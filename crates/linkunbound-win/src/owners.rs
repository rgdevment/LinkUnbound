use winreg::RegKey;
use winreg::enums::{HKEY_CLASSES_ROOT, HKEY_CURRENT_USER};

use crate::registration::{
    CHOICES_ROOT, chosen, declared_kinds, prog_id_is_ours, still_held, user_choice_path,
};
use linkunbound_core::program_of;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Association {
    pub kind: String,
    pub held: bool,
    pub owner: Option<Owner>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Owner {
    pub name: String,
    /// A program or a package's `@{…?ms-resource://…}` reference, as `icon_for` takes it.
    pub icon: Option<String>,
}

/// Which associations the app holds and which app holds the others, so the
/// interface can say what is wrong instead of just that something is.
#[must_use]
pub fn association_report() -> Vec<Association> {
    report_in(
        &RegKey::predef(HKEY_CURRENT_USER),
        CHOICES_ROOT,
        &RegKey::predef(HKEY_CLASSES_ROOT),
        crate::native::friendly_app_name,
    )
}

fn report_in(
    hkcu: &RegKey,
    choices_root: &str,
    classes: &RegKey,
    friendly: impl Fn(&str) -> Option<String>,
) -> Vec<Association> {
    declared_kinds()
        .map(|kind| {
            let choice = chosen(hkcu, &user_choice_path(choices_root, kind));
            let held = choice.as_deref().is_some_and(|id| still_held(classes, id));
            let owner = choice
                .or_else(|| class_default(classes, kind))
                .filter(|id| held || !prog_id_is_ours(id))
                .and_then(|id| owner_of(classes, &id, &friendly));
            Association {
                kind: kind.to_owned(),
                held,
                owner,
            }
        })
        .collect()
}

fn class_default(classes: &RegKey, kind: &str) -> Option<String> {
    if !kind.starts_with('.') {
        return None;
    }
    non_empty(
        classes
            .open_subkey(kind)
            .ok()?
            .get_value::<String, _>("")
            .ok()?,
    )
}

fn owner_of(
    classes: &RegKey,
    prog_id: &str,
    friendly: impl Fn(&str) -> Option<String>,
) -> Option<Owner> {
    let class = classes.open_subkey(prog_id).ok()?;
    let application = class.open_subkey("Application").ok();
    let value = |key: Option<&RegKey>, name: &str| {
        key.and_then(|key| key.get_value::<String, _>(name).ok())
            .and_then(non_empty)
    };
    let program = value(class.open_subkey(r"shell\open\command").ok().as_ref(), "")
        .and_then(|command| program_of(&expanded(&command)));
    let name = value(application.as_ref(), "ApplicationName")
        .and_then(|name| readable(&name))
        .or_else(|| friendly(prog_id))
        .or_else(|| program.as_deref().and_then(program_stem))?;
    let packaged_icon =
        value(application.as_ref(), "ApplicationIcon").filter(|icon| icon.starts_with("@{"));
    let icon = packaged_icon.or(program).or_else(|| {
        value(application.as_ref(), "ApplicationIcon")
            .or_else(|| value(class.open_subkey("DefaultIcon").ok().as_ref(), ""))
            .and_then(|location| icon_file(&expanded(&location)))
    });
    Some(Owner { name, icon })
}

fn non_empty(text: String) -> Option<String> {
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_owned())
}

fn readable(name: &str) -> Option<String> {
    if name.starts_with('@') {
        crate::native::indirect_string(name)
    } else {
        Some(name.to_owned())
    }
}

fn program_stem(program: &str) -> Option<String> {
    std::path::Path::new(program)
        .file_stem()
        .map(|stem| stem.to_string_lossy().into_owned())
}

fn icon_file(location: &str) -> Option<String> {
    let location = location.trim();
    let file = match location.strip_prefix('"') {
        Some(quoted) => quoted.split('"').next()?,
        None => location
            .rsplit_once(',')
            .filter(|(_, index)| index.trim().parse::<i32>().is_ok())
            .map_or(location, |(file, _)| file),
    };
    non_empty(file.to_owned())
}

/// `REG_EXPAND_SZ` comes back unexpanded; a `%` that names no variable stays as written.
pub(crate) fn expanded(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        let value = after
            .find('%')
            .filter(|&end| end > 0)
            .and_then(|end| Some((std::env::var(&after[..end]).ok()?, end)));
        match value {
            Some((value, end)) => {
                out.push_str(&value);
                rest = &after[end + 1..];
            }
            None => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registration::{FILE_EXTENSIONS, PROG_ID, Registration, SHOWN_NAME};

    fn scratch(name: &str) -> String {
        format!(r"Software\LinkUnbound-test\{name}")
    }

    fn scrub(root: &str) {
        let _ = RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(root);
    }

    fn hkcu_key(path: &str) -> RegKey {
        RegKey::predef(HKEY_CURRENT_USER)
            .create_subkey(path)
            .expect("a scratch key")
            .0
    }

    fn choose(root: &str, kind: &str, prog_id: &str) {
        hkcu_key(&user_choice_path(root, kind))
            .set_value("ProgId", &prog_id)
            .expect("the choice");
    }

    fn define_class(root: &str, prog_id: &str, command: Option<&str>, name: Option<&str>) {
        let class = format!(r"{root}\Classes\{prog_id}");
        if let Some(command) = command {
            hkcu_key(&format!(r"{class}\shell\open\command"))
                .set_value("", &command)
                .expect("the command");
        }
        if let Some(name) = name {
            hkcu_key(&format!(r"{class}\Application"))
                .set_value("ApplicationName", &name)
                .expect("the name");
        }
    }

    fn classes_of(root: &str) -> RegKey {
        hkcu_key(&format!(r"{root}\Classes"))
    }

    fn report(root: &str, friendly: impl Fn(&str) -> Option<String>) -> Vec<Association> {
        report_in(
            &RegKey::predef(HKEY_CURRENT_USER),
            root,
            &classes_of(root),
            friendly,
        )
    }

    fn of_kind<'a>(report: &'a [Association], kind: &str) -> &'a Association {
        report
            .iter()
            .find(|entry| entry.kind == kind)
            .expect("the kind is reported")
    }

    #[test]
    fn the_report_lists_every_declared_type_in_order_with_nothing_held_or_owned() {
        let root = scratch("report-empty");
        scrub(&root);
        let listed = report(&root, |_| None);
        let kinds: Vec<&str> = listed.iter().map(|entry| entry.kind.as_str()).collect();
        let mut expected = vec!["http", "https"];
        expected.extend(FILE_EXTENSIONS);
        assert_eq!(kinds, expected);
        assert_eq!(listed.len(), 13);
        assert!(
            listed
                .iter()
                .all(|entry| !entry.held && entry.owner.is_none())
        );
        scrub(&root);
    }

    #[test]
    fn a_classic_prog_id_names_its_owner_and_takes_the_icon_from_its_program() {
        let root = scratch("report-classic");
        scrub(&root);
        define_class(
            &root,
            "ChromeHTML",
            Some(r#""C:\Program Files\Some Browser\browser.exe" --single "%1""#),
            Some("Some Browser"),
        );
        choose(&root, "https", "ChromeHTML");
        let listed = report(&root, |_| None);
        let https = of_kind(&listed, "https");
        assert!(!https.held);
        assert_eq!(
            https.owner,
            Some(Owner {
                name: "Some Browser".to_owned(),
                icon: Some(r"C:\Program Files\Some Browser\browser.exe".to_owned()),
            })
        );
        assert_eq!(of_kind(&listed, "http").owner, None);
        scrub(&root);
    }

    #[test]
    fn the_newer_choice_decides_the_owner_in_the_report() {
        let root = scratch("report-latest");
        scrub(&root);
        define_class(&root, "OldHTM", Some(r"C:\old.exe %1"), Some("Old"));
        define_class(&root, "NewHTM", Some(r"C:\new.exe %1"), Some("New"));
        choose(&root, "https", "OldHTM");
        hkcu_key(&format!(
            r"{}Latest\ProgId",
            user_choice_path(&root, "https")
        ))
        .set_value("ProgId", &"NewHTM")
        .expect("the newer choice");
        let listed = report(&root, |_| None);
        assert_eq!(
            of_kind(&listed, "https")
                .owner
                .as_ref()
                .map(|o| o.name.as_str()),
            Some("New")
        );
        scrub(&root);
    }

    #[test]
    fn a_packaged_prog_id_takes_its_name_from_the_shell_and_its_icon_from_the_package() {
        let root = scratch("report-packaged");
        scrub(&root);
        let class = format!(r"{root}\Classes\AppXbogus0000");
        let app = hkcu_key(&format!(r"{class}\Application"));
        app.set_value(
            "ApplicationName",
            &"@{Bogus.Package_1.0.0.0_x64__zzzzzzzzzzzzz?ms-resource://Bogus.Package/Resources/Name}",
        )
        .unwrap();
        let icon = "@{Bogus.Package_1.0.0.0_x64__zzzzzzzzzzzzz?ms-resource://Bogus.Package/Files/logo.png}";
        app.set_value("ApplicationIcon", &icon).unwrap();
        choose(&root, "http", "AppXbogus0000");
        let listed = report(&root, |id| {
            (id == "AppXbogus0000").then(|| "Packaged Browser".to_owned())
        });
        assert_eq!(
            of_kind(&listed, "http").owner,
            Some(Owner {
                name: "Packaged Browser".to_owned(),
                icon: Some(icon.to_owned()),
            })
        );
        scrub(&root);
    }

    #[test]
    fn a_plain_application_name_is_used_as_written() {
        let root = scratch("report-plain-name");
        scrub(&root);
        define_class(
            &root,
            "PlainHTML",
            Some(r"C:\Tools\plain.exe %1"),
            Some("Plain Name"),
        );
        choose(&root, "https", "PlainHTML");
        let listed = report(&root, |_| Some("not this one".to_owned()));
        assert_eq!(
            of_kind(&listed, "https")
                .owner
                .as_ref()
                .map(|o| o.name.as_str()),
            Some("Plain Name")
        );
        scrub(&root);
    }

    #[test]
    fn without_an_application_key_the_name_is_the_programs_file_stem() {
        let root = scratch("report-stem");
        scrub(&root);
        define_class(
            &root,
            "StemHTML",
            Some(r#""C:\Tools\Picker Pro.exe" "%1""#),
            None,
        );
        choose(&root, "https", "StemHTML");
        let listed = report(&root, |_| None);
        assert_eq!(
            of_kind(&listed, "https").owner,
            Some(Owner {
                name: "Picker Pro".to_owned(),
                icon: Some(r"C:\Tools\Picker Pro.exe".to_owned()),
            })
        );
        scrub(&root);
    }

    #[test]
    fn without_a_command_the_icon_comes_from_the_default_icon_without_its_index() {
        let root = scratch("report-default-icon");
        scrub(&root);
        define_class(&root, "QuotedIcon", None, Some("Quoted"));
        hkcu_key(&format!(r"{root}\Classes\QuotedIcon\DefaultIcon"))
            .set_value("", &r#""C:\Icons\a b.ico",0"#)
            .unwrap();
        define_class(&root, "BareIcon", None, Some("Bare"));
        hkcu_key(&format!(r"{root}\Classes\BareIcon\DefaultIcon"))
            .set_value("", &r"C:\Icons\b.ico,0")
            .unwrap();
        choose(&root, "http", "QuotedIcon");
        choose(&root, "https", "BareIcon");
        let listed = report(&root, |_| None);
        let icon = |kind: &str| {
            of_kind(&listed, kind)
                .owner
                .as_ref()
                .and_then(|o| o.icon.clone())
        };
        assert_eq!(icon("http").as_deref(), Some(r"C:\Icons\a b.ico"));
        assert_eq!(icon("https").as_deref(), Some(r"C:\Icons\b.ico"));
        scrub(&root);
    }

    #[test]
    fn a_choice_naming_a_class_that_is_gone_has_no_owner() {
        let root = scratch("report-dangling");
        scrub(&root);
        choose(&root, "https", "GoneHTML");
        let listed = report(&root, |_| Some("anything".to_owned()));
        let https = of_kind(&listed, "https");
        assert!(!https.held);
        assert_eq!(https.owner, None);
        scrub(&root);
    }

    #[test]
    fn our_own_class_left_dangling_is_neither_held_nor_named_as_the_owner() {
        let root = scratch("report-ours-dangling");
        scrub(&root);
        Registration::under(&root)
            .register_wherever(r"C:\Program Files\LinkUnbound-gone\linkunbound-shell.exe")
            .expect("the registration is written");
        choose(&root, "https", PROG_ID);
        let listed = report(&root, |_| None);
        let https = of_kind(&listed, "https");
        assert!(!https.held);
        assert_eq!(https.owner, None);
        scrub(&root);
    }

    #[test]
    fn an_extension_nobody_chose_takes_its_owner_from_the_class_default_and_a_scheme_has_none() {
        let root = scratch("report-class-default");
        scrub(&root);
        define_class(
            &root,
            "htmlfile",
            Some(r"C:\Tools\viewer.exe %1"),
            Some("Viewer"),
        );
        hkcu_key(&format!(r"{root}\Classes\.html"))
            .set_value("", &"htmlfile")
            .unwrap();
        define_class(
            &root,
            "httpfile",
            Some(r"C:\Tools\other.exe %1"),
            Some("Other"),
        );
        hkcu_key(&format!(r"{root}\Classes\http"))
            .set_value("", &"httpfile")
            .unwrap();
        let listed = report(&root, |_| None);
        assert_eq!(
            of_kind(&listed, ".html")
                .owner
                .as_ref()
                .map(|o| o.name.as_str()),
            Some("Viewer")
        );
        assert_eq!(of_kind(&listed, "http").owner, None);
        assert_eq!(of_kind(&listed, ".pdf").owner, None);
        scrub(&root);
    }

    #[test]
    fn held_is_true_only_for_our_class_whose_program_exists_and_it_is_named_after_the_app() {
        let root = scratch("report-held");
        scrub(&root);
        let reg = Registration::under(&root);
        let here = std::env::current_exe().expect("the test binary");
        reg.register_wherever(&here.to_string_lossy())
            .expect("the registration is written");
        choose(&root, "https", PROG_ID);
        define_class(
            &root,
            "OtherHTML",
            Some(r"C:\Tools\other.exe %1"),
            Some("Other"),
        );
        choose(&root, "http", "OtherHTML");
        let listed = report(&root, |_| None);
        let https = of_kind(&listed, "https");
        assert!(https.held);
        assert_eq!(
            https.owner.as_ref().map(|o| o.name.as_str()),
            Some(SHOWN_NAME)
        );
        assert!(!of_kind(&listed, "http").held);
        scrub(&root);
    }

    #[test]
    fn an_icon_location_loses_its_quotes_and_its_index() {
        assert_eq!(
            icon_file(r#""C:\Program Files\App\app.exe",0"#).as_deref(),
            Some(r"C:\Program Files\App\app.exe")
        );
        assert_eq!(
            icon_file(r"C:\App\app.exe,2").as_deref(),
            Some(r"C:\App\app.exe")
        );
        assert_eq!(
            icon_file(r"C:\App\app.ico").as_deref(),
            Some(r"C:\App\app.ico")
        );
        assert_eq!(
            icon_file(r"C:\Apps, Tools\app.ico").as_deref(),
            Some(r"C:\Apps, Tools\app.ico")
        );
        assert_eq!(
            icon_file(r"C:\App\app.dll,-102").as_deref(),
            Some(r"C:\App\app.dll")
        );
        assert_eq!(icon_file("  "), None);
        assert_eq!(icon_file(r#""",0"#), None);
    }

    #[test]
    fn environment_variables_expand_and_everything_else_stays_as_written() {
        let system_root = std::env::var("SystemRoot").expect("Windows sets it");
        assert_eq!(
            expanded(r"%SystemRoot%\System32\x.exe"),
            format!(r"{system_root}\System32\x.exe")
        );
        assert_eq!(expanded(r#""%1""#), r#""%1""#);
        assert_eq!(expanded(r"%NOPE_X%\a"), r"%NOPE_X%\a");
        assert_eq!(expanded("50% off"), "50% off");
        assert_eq!(expanded("%"), "%");
        assert_eq!(expanded("%%"), "%%");
    }
}
