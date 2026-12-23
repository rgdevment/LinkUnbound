//! What the foot of the picker shows, measured with the fonts it is drawn with: the reaches and
//! the sentence read whole, and the line over them is drawn from end to end.

use std::cell::RefCell;
use std::rc::Rc;

use i_slint_backend_testing::ElementHandle;
use linkunbound_core::{Browser, Density, Language, TextSize};
use slint::platform::software_renderer::{MinimalSoftwareWindow, RepaintBufferType};
use slint::platform::{Platform, WindowAdapter};
use slint::{ComponentHandle, Model, Rgb8Pixel, SharedPixelBuffer};

use crate::{Look, Palette, Picker, destinations, dress, in_the_row};

slint::slint! {
    export component Ruler inherits Window {
        in property <string> said;
        in property <int> weight;
        in property <length> size;
        out property <length> wide: words.preferred-width;
        words := Text {
            text: root.said;
            font-weight: root.weight;
            font-size: root.size;
        }
    }
}

const LOOKS: [Look; 6] = [
    Look::Bear,
    Look::List,
    Look::Tiles,
    Look::Compact,
    Look::Keys,
    Look::Text,
];

const LINK: &str = "https://docs.example.com/guias/uno?x=1";
const LONG_NAME: &str = "Navegador de la empresa para el trabajo de todos los días";

/// Words shaped at one width and drawn at another may differ by a hair.
const ROUNDING: f32 = 0.5;

fn picker(look: Look, language: &str, size: TextSize, name: &str) -> Picker {
    let window = Picker::new().expect("a window");
    window.set_look(look);
    window.set_halo(0.0);
    crate::measure::wear(&window, size, Density::Normal, false);
    let words = Language::of_code(language).expect("embedded").strings();
    let browser = Browser {
        id: "one".to_owned(),
        name: name.to_owned(),
        exe: "one.exe".to_owned(),
        ..Default::default()
    };
    let rows = destinations(&[browser]);
    dress(&window, &words, LINK, Some("Slack"), &rows);
    window.show().expect("shown");
    window.window().set_size(slint::LogicalSize::new(
        window.get_wanted_width(),
        window.get_wanted_height(),
    ));
    window
}

/// How wide some words are when nothing cuts them.
fn whole(said: &str, strong: bool, size: TextSize) -> f32 {
    let ruler = Ruler::new().expect("a ruler");
    ruler.set_said(said.into());
    ruler.set_weight(if strong { 600 } else { 400 });
    ruler.set_size(12.5 * size.zoom());
    ruler.get_wide()
}

/// Where each piece of an element starts and how wide it is, from left to right.
fn drawn(window: &Picker, id: &str) -> Vec<(f32, f32)> {
    let mut found: Vec<_> = ElementHandle::find_by_element_id(window, id)
        .map(|one| (one.absolute_position().x, one.size().width))
        .collect();
    found.sort_by(|one, other| one.0.total_cmp(&other.0));
    found
}

#[test]
fn a_reach_from_behind_more_cuts_no_other_in_any_look() {
    i_slint_backend_testing::init_no_event_loop();
    for look in LOOKS {
        for language in ["es", "en"] {
            for size in [TextSize::Normal, TextSize::Large] {
                let window = picker(look, language, size, "Chrome");
                let reaches: Vec<_> = window.get_all_reaches().iter().collect();
                for held in reaches.iter().filter(|reach| !reach.dead) {
                    window.set_reach_index(held.index);
                    let segments = drawn(&window, "RememberFoot::label");
                    let shown: Vec<_> = window.get_reaches().iter().collect();
                    assert_eq!(segments.len(), shown.len(), "{look:?}");
                    for (reach, (_, wide)) in shown.iter().zip(&segments) {
                        let needs = whole(&reach.label, reach.index == held.index, size);
                        assert!(
                            wide + ROUNDING >= needs,
                            "{look:?} {language} {size:?}, on {}: «{}» has {wide} of {needs}",
                            held.label,
                            reach.label
                        );
                    }
                    let more = drawn(&window, "RememberFoot::more-label");
                    assert!(
                        more[0].1 > 20.0 && more[0].0 + more[0].1 < window.get_wanted_width(),
                        "{look:?} {language} {size:?}, on {}: more has {more:?}",
                        held.label
                    );
                }
            }
        }
    }
}

#[test]
fn a_long_destination_gives_way_before_the_reach_in_every_look() {
    i_slint_backend_testing::init_no_event_loop();
    for look in LOOKS {
        let window = picker(look, "es", TextSize::Normal, LONG_NAME);
        let reaches: Vec<_> = window.get_all_reaches().iter().collect();
        let kept = |reach: &&crate::Reach| in_the_row(reach.index) && reach.index != 0;
        for reach in reaches.iter().filter(kept) {
            window.set_reach_index(reach.index);
            let said = window.get_said();
            let pieces = drawn(&window, "SentenceLine::said-piece");
            assert_eq!(pieces.len(), 3, "{look:?}: {}", said.whole);
            let needs = whole(&said.what, true, TextSize::Normal);
            assert!(
                pieces[0].1 + ROUNDING >= needs,
                "{look:?}: «{}» has {} of {needs}",
                said.what,
                pieces[0].1
            );
            assert!(
                pieces[2].1 < whole(&said.to, true, TextSize::Normal),
                "{look:?}: the name is the one cut"
            );
            let tab = drawn(&window, "SentenceLine::tab")[0].0;
            assert!(pieces[2].0 + pieces[2].1 <= tab, "{look:?}: clear of Tab");
        }
    }
}

#[test]
fn the_folder_a_rule_starts_with_is_read_whole_in_every_look() {
    i_slint_backend_testing::init_no_event_loop();
    for look in LOOKS {
        for language in ["es", "en"] {
            let window = picker(look, language, TextSize::Normal, "Firefox · Trabajo");
            window.set_reach_index(4);
            let said = window.get_said();
            assert!(said.what.ends_with("docs.example.com/guias"), "{look:?}");
            assert_eq!(window.get_read_out(), said.whole, "{look:?}");
            let wide = drawn(&window, "SentenceLine::said-piece")[0].1;
            let needs = whole(&said.what, true, TextSize::Normal);
            assert!(
                wide + ROUNDING >= needs,
                "{look:?} {language}: «{}» has {wide} of {needs}",
                said.what
            );
        }
    }
}

thread_local!(static WINDOWS: RefCell<Vec<Rc<MinimalSoftwareWindow>>> = const { RefCell::new(Vec::new()) });

struct InMemory;

impl Platform for InMemory {
    fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
        let window = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
        WINDOWS.with_borrow_mut(|all| all.push(window.clone()));
        Ok(window)
    }
}

/// The software renderer drew only the first stretch of the line's gradient.
#[test]
fn the_line_over_the_foot_is_drawn_from_end_to_end_in_every_look() {
    slint::platform::set_platform(Box::new(InMemory)).expect("the only platform here");
    for look in LOOKS {
        for light in [true, false] {
            WINDOWS.with_borrow_mut(Vec::clear);
            let window = picker(look, "es", TextSize::Normal, "Chrome");
            window.global::<Palette>().set_light(light);
            let (wide, tall) = (window.get_wanted_width(), window.get_wanted_height());
            let mut pixels = SharedPixelBuffer::<Rgb8Pixel>::new(wide as u32, tall as u32);
            let stride = pixels.width() as usize;
            WINDOWS.with_borrow(|all| {
                for one in all {
                    one.request_redraw();
                    one.draw_if_needed(|renderer| {
                        if one.size() == slint::PhysicalSize::new(wide as u32, tall as u32) {
                            renderer.render(pixels.make_mut_slice(), stride);
                        }
                    });
                }
            });
            let ink = |x: usize, y: usize| i32::from(pixels.as_slice()[y * stride + x].g);
            let lines: Vec<_> = ElementHandle::find_by_element_type_name(&window, "Hair")
                .filter(|line| line.size().height > 0.0)
                .collect();
            assert!(!lines.is_empty() || look == Look::Compact, "{look:?}");
            for line in lines {
                let (at, size) = (line.absolute_position(), line.size());
                let y = at.y.round() as usize;
                for part in [0.2, 0.5, 0.8] {
                    let x = (at.x + size.width * part) as usize;
                    assert!(
                        (ink(x, y) - ink(x, y - 2)).abs() >= 6,
                        "{look:?}, light {light}: nothing drawn at {part} of the line"
                    );
                }
            }
        }
    }
}

#[test]
fn the_track_is_read_in_the_order_it_is_drawn() {
    i_slint_backend_testing::init_no_event_loop();
    let window = picker(Look::List, "es", TextSize::Normal, "Chrome");
    let mut drawn: Vec<_> = ElementHandle::find_by_element_id(&window, "RememberFoot::segment")
        .map(|one| (one.absolute_position().x, one.accessible_label()))
        .collect();
    drawn.sort_by(|one, other| one.0.total_cmp(&other.0));
    let mut at = 0;
    for (_, label) in drawn {
        let reach = window.get_all_reaches().iter().find(|one| one.index == at);
        assert_eq!(
            label.as_deref(),
            reach.map(|one| one.label.to_string()).as_deref()
        );
        let dead: Vec<bool> = window
            .get_all_reaches()
            .iter()
            .map(|one| one.dead)
            .collect();
        at = crate::next_live(&dead, at, 1);
    }
}
