use linkunbound_shell::platform::{Current, Icons};
use linkunbound_shell::{Listed, Picker, opener};
use slint::ComponentHandle;

use crate::{catalogue, folders, look};

fn with_icons(
    mut listed: Vec<Listed>,
    browsers: &[linkunbound_core::Browser],
    side: Option<u32>,
    icon: impl Fn(&linkunbound_core::Browser, u32) -> Option<String>,
) -> Vec<Listed> {
    let Some(side) = side else {
        return listed;
    };
    for row in &mut listed {
        if let Some(found) = browsers.iter().find(|b| b.id == row.browser_id) {
            row.icon = icon(found, side);
        }
    }
    listed
}

/// The side the icon is drawn at, in the pixels of the screen it is drawn on: what the look
/// draws it at, times the scale. Extracted at that and drawn one to one, it has edges; extracted
/// at anything else and scaled, it has none. A look that draws none asks for none.
pub fn physical_icon_side(picker: &Picker) -> Option<u32> {
    if !linkunbound_shell::draws_icons(picker.get_look()) {
        return None;
    }
    let scale = f64::from(picker.window().scale_factor()).max(1.0);
    Some((f64::from(picker.get_drawn_icon_side()) * scale).round() as u32)
}

pub fn rows(icon_side: Option<u32>, url: &str) -> Vec<Listed> {
    let browsers = catalogue();
    let data = folders::data_dir();
    let icons = data.join("icons");
    with_icons(
        opener::listed(&browsers, url, icon_side, &data),
        &browsers,
        icon_side,
        |browser, side| {
            Current
                .icon(browser.icon_source(), &browser.id, &icons, side)
                .map(|p| p.to_string_lossy().into_owned())
        },
    )
}

/// Once the rows say whether Orbit holds them, Tabear's icons are cut at its own side.
pub fn rows_for(picker: &Picker, url: &str) -> Vec<Listed> {
    let listed = rows(physical_icon_side(picker), url);
    if look::fit_the_rows(picker, &listed) {
        rows(physical_icon_side(picker), url)
    } else {
        listed
    }
}

#[cfg(test)]
mod tests {
    use super::with_icons;
    use linkunbound_shell::{Listed, Picker};

    /// Each row carries the icon of the browser it opens. Paired by anything else, every row
    /// shows somebody else's icon and the picker becomes a guess.
    #[test]
    fn every_row_carries_the_icon_of_its_own_browser() {
        let browsers = ["chrome", "firefox", "edge"].map(browser_named).to_vec();
        let listed: Vec<Listed> = browsers.iter().rev().map(|b| row_for(&b.id)).collect();

        let dressed = with_icons(listed, &browsers, Some(24), |b, _| {
            Some(format!("{}.png", b.id))
        });

        for row in &dressed {
            assert_eq!(
                row.icon.as_deref(),
                Some(format!("{}.png", row.browser_id).as_str()),
                "{} was handed another browser's icon",
                row.browser_id
            );
        }
    }

    /// A row naming a browser that is no longer installed keeps whatever it had rather than
    /// taking the first icon that comes along.
    #[test]
    fn a_row_with_no_browser_behind_it_is_left_as_it_was() {
        let dressed = with_icons(
            vec![row_for("gone")],
            &[browser_named("chrome")],
            Some(24),
            |_, _| Some("chrome.png".to_owned()),
        );

        assert_eq!(dressed[0].icon, None);
    }

    fn browser_named(id: &str) -> linkunbound_core::Browser {
        linkunbound_core::Browser {
            id: id.to_owned(),
            name: id.to_owned(),
            exe: "x.exe".to_owned(),
            ..Default::default()
        }
    }

    fn row_for(browser_id: &str) -> Listed {
        Listed {
            browser_id: browser_id.to_owned(),
            name: browser_id.to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn with_no_side_no_icon_is_asked_for() {
        let browsers = [browser_named("chrome")];
        let dressed = with_icons(vec![row_for("chrome")], &browsers, None, |_, _| {
            panic!("a look with no icons asks for none")
        });

        assert_eq!(dressed[0].icon, None);
    }

    #[test]
    fn text_asks_for_no_icon_side_and_classic_for_one() {
        use super::physical_icon_side;
        use linkunbound_core::PickerStyle;
        i_slint_backend_testing::init_no_event_loop();
        let picker = Picker::new().expect("a window");

        crate::look::style(&picker, PickerStyle::Text);
        assert_eq!(physical_icon_side(&picker), None);
        crate::look::style(&picker, PickerStyle::Classic);
        assert!(physical_icon_side(&picker).is_some());
    }
}
