use super::{Browser, with_the_unseen};

fn browser(id: &str, exe: &str) -> Browser {
    Browser {
        id: id.to_owned(),
        name: id.to_owned(),
        exe: exe.to_owned(),
        ..Default::default()
    }
}

fn set_up(id: &str) -> Browser {
    Browser {
        name: format!("My {id}"),
        extra_args: vec!["--new-window".to_owned()],
        keys: [(String::new(), 'W')].into(),
        hidden: true,
        ..browser(id, "C:/x.exe")
    }
}

#[test]
fn a_browser_this_look_missed_comes_back_where_it_was_with_all_that_was_set() {
    let saved = ["a", "b", "c"].map(set_up);
    for missing in 0..saved.len() {
        let mut listed = saved.to_vec();
        listed.remove(missing);
        assert_eq!(with_the_unseen(listed, &saved), saved, "missing {missing}");
    }
}

#[test]
fn two_browsers_missed_in_a_row_come_back_in_their_order() {
    let saved = ["a", "b", "c", "d"].map(set_up);
    let listed = vec![saved[0].clone(), saved[3].clone()];
    assert_eq!(with_the_unseen(listed, &saved), saved);
}

#[test]
fn a_key_given_to_another_browser_while_one_was_missing_stays_with_the_other() {
    let shown = |id: &str, keys: &[(&str, char)]| Browser {
        keys: keys
            .iter()
            .map(|(row, key)| ((*row).to_owned(), *key))
            .collect(),
        ..browser(id, "C:/x.exe")
    };
    let saved = [
        shown("chrome", &[("Work", 'W'), ("Home", 'H')]),
        shown("firefox", &[]),
    ];
    let listed = vec![shown("firefox", &[("", 'w')])];

    let kept = with_the_unseen(listed, &saved);

    assert_eq!(kept[0].keys, [("Home".to_owned(), 'H')].into());
    assert_eq!(kept[1].keys, [(String::new(), 'w')].into());
}

#[test]
fn a_browser_added_by_hand_and_then_removed_stays_removed() {
    let mine = Browser {
        custom: true,
        ..set_up("mine")
    };
    let saved = [set_up("a"), mine];
    let listed = vec![saved[0].clone()];
    assert_eq!(with_the_unseen(listed.clone(), &saved), listed);
}

#[test]
fn the_order_just_given_stays_and_nothing_is_listed_twice() {
    let saved = ["a", "b", "c"].map(set_up);
    let listed = vec![saved[2].clone(), saved[0].clone()];
    let ids: Vec<String> = with_the_unseen(listed, &saved)
        .into_iter()
        .map(|b| b.id)
        .collect();
    assert_eq!(ids, ["c", "a", "b"]);
}
