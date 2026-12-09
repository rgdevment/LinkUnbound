#[cfg(test)]
use super::{Browser, merge};

fn user_data_beside(exe_dir: &std::path::Path) {
    let data = exe_dir.join("User Data");
    std::fs::create_dir_all(&data).unwrap();
    let state = serde_json::json!({"profile": {"info_cache": {
        "Default": {"name": "Main"},
        "Profile 1": {"name": "Work"}
    }}});
    std::fs::write(data.join("Local State"), state.to_string()).unwrap();
}

fn saved_custom(exe_dir: &std::path::Path) -> Browser {
    Browser {
        id: "custom-1".to_owned(),
        name: "Mine".to_owned(),
        exe: exe_dir.join("chrome.exe").to_str().unwrap().to_owned(),
        custom: true,
        ..Default::default()
    }
}

#[test]
fn a_saved_custom_browser_with_a_data_folder_beside_it_gets_its_profiles_on_merge() {
    let tmp = tempfile::tempdir().unwrap();
    user_data_beside(tmp.path());

    let merged = merge(Vec::new(), &[saved_custom(tmp.path())]);

    let ids: Vec<&str> = merged[0].profiles.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, ["Default", "Profile 1"]);
    assert_eq!(merged[0].profile_sources.len(), 1);
    assert_eq!(merged[0].profile_order, ["Default", "Profile 1"]);
}

#[test]
fn the_key_of_a_custom_browser_moves_to_its_first_profile_on_merge() {
    let tmp = tempfile::tempdir().unwrap();
    user_data_beside(tmp.path());
    let mut saved = saved_custom(tmp.path());
    saved.keys.insert(String::new(), 'M');

    let merged = merge(Vec::new(), &[saved]);

    assert_eq!(merged[0].key_for(Some("Default")), Some('M'));
    assert_eq!(merged[0].key_for(None), None);
}

#[test]
fn a_custom_browser_whose_data_folder_disappears_loses_its_profiles_and_what_hung_from_them() {
    let tmp = tempfile::tempdir().unwrap();
    user_data_beside(tmp.path());
    let mut saved = merge(Vec::new(), &[saved_custom(tmp.path())]).remove(0);
    saved.hidden_profiles.insert("Profile 1".to_owned());
    saved.keys.insert("Profile 1".to_owned(), 'W');
    std::fs::remove_dir_all(tmp.path().join("User Data")).unwrap();

    let merged = merge(Vec::new(), &[saved]);

    assert!(merged[0].profiles.is_empty());
    assert!(merged[0].profile_sources.is_empty());
    assert!(merged[0].hidden_profiles.is_empty());
    assert!(merged[0].keys.is_empty());
    assert!(merged[0].profile_order.is_empty());
}

#[test]
fn profiles_saved_by_hand_stay_when_no_data_folder_is_found() {
    let tmp = tempfile::tempdir().unwrap();
    let mut saved = saved_custom(tmp.path());
    saved.profiles = vec![crate::Profile {
        id: "work".to_owned(),
        name: "Work".to_owned(),
        args: vec!["--profile-directory=Work".to_owned()],
        ..Default::default()
    }];

    let merged = merge(Vec::new(), &[saved]);

    assert_eq!(
        merged[0].profile("work").unwrap().args,
        ["--profile-directory=Work"]
    );
    assert_eq!(
        merged[0]
            .launch(Some("work"), false, "https://example.com/")
            .unwrap(),
        ["--profile-directory=Work", "https://example.com/"]
    );
}
