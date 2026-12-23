//! What a choice is about to do, in one sentence: how far it reaches and where it opens. It is
//! handed over in pieces, so the picker weighs the names and cuts the browser before the reach.

use std::rc::Rc;

use linkunbound_core::{
    Strings, extension_of, first_folder_name_of, first_folder_of, local_file_type,
};

use slint::Model;

use crate::{Picker, Piece, Reaches, Sentence};

/// The picker asks for the sentence each time what it says changes.
pub fn follow(window: &Picker, words: Strings) {
    window.on_say(move |at, reach, private, reaches, rows| {
        let place = |at: i32| usize::try_from(at).ok();
        let to = place(at).and_then(|at| rows.row_data(at));
        let to_an_app = to.as_ref().is_some_and(|to| to.is_app);
        let what = place(reach)
            .and_then(|at| reaches.row_data(at))
            .filter(|reach| !reach.dead)
            .map(|reach| {
                if to_an_app {
                    reach.covers_for_app
                } else {
                    reach.covers
                }
            })
            .unwrap_or_default();
        let going = to.map(|to| Going {
            to: if to.profile.is_empty() {
                to.short.into()
            } else {
                format!("{} · {}", to.short, to.profile)
            },
            can_private: to.can_private,
        });
        sentence(&words, &what, going.as_ref(), private)
    });
}

/// What each reach covers, by the index `Reaches::at` reads.
#[must_use]
pub fn covers(
    words: &Strings,
    reach: Reaches,
    url: &str,
    host: &str,
    site: &str,
    source: Option<&str>,
) -> String {
    match reach {
        Reaches::Once => String::new(),
        Reaches::Url => words.say_what_url.to_owned(),
        Reaches::Host => words.say_what_site(host),
        Reaches::Site => match local_file_type(url) {
            Some(kind) => words.say_what_file_type(&kind),
            None => words.say_what_site(site),
        },
        Reaches::Prefix => {
            let folder = first_folder_of(url).unwrap_or_default();
            words.say_what_prefix(folder.split_once("://").map_or(&folder, |(_, rest)| rest))
        }
        Reaches::Suffix => words.say_what_suffix(&extension_of(url).unwrap_or_default()),
        Reaches::Contains => {
            words.say_what_contains(&first_folder_name_of(url).unwrap_or_default())
        }
        Reaches::FromApp => words.say_what_from_app(source.unwrap_or_default()),
    }
}

/// What each reach covers when an app opens it: the document's type, whatever the reach.
#[must_use]
pub fn covers_for_app(words: &Strings, reach: Reaches, url: &str, source: Option<&str>) -> String {
    let Some(kind) = local_file_type(url).filter(|_| reach != Reaches::Once) else {
        return String::new();
    };
    match source.filter(|_| reach.binds_to_the_source()) {
        Some(source) => words.say_what_file_type_from_app(&kind, source),
        None => words.say_what_file_type(&kind),
    }
}

/// The browser a choice goes to, and whether it opens private windows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Going {
    pub to: String,
    pub can_private: bool,
}

#[must_use]
pub fn sentence(words: &Strings, what: &str, going: Option<&Going>, private: bool) -> Sentence {
    let once = what.is_empty();
    let template = match going {
        Some(going) if private && !going.can_private => words.say_never_private,
        Some(_) if private && once => words.say_once_private,
        Some(_) if private => words.say_always_private,
        Some(_) if once => words.say_once,
        Some(_) => words.say_always,
        None if once => words.say_once_open,
        None => words.say_always_open,
    };
    let to = going.map_or("", |going| going.to.as_str());
    let pieces = pieces(template, what, to);
    let said = |which: fn(&Piece) -> bool| -> String {
        let said = pieces.iter().filter(|piece| which(piece));
        said.map(|piece| piece.text.as_str()).collect()
    };
    Sentence {
        whole: said(|_| true).replace(HELD_SPACE, " ").into(),
        what: said(|piece| piece.strong && !piece.gives).into(),
        to: said(|piece| piece.gives).into(),
        plain: said(|piece| !piece.strong).into(),
        pieces: Rc::new(slint::VecModel::from(pieces)).into(),
    }
}

/// A space at the end of a piece is not measured, so the words on each side would touch.
const HELD_SPACE: char = '\u{a0}';

fn pieces(template: &str, what: &str, to: &str) -> Vec<Piece> {
    let mut found = Vec::new();
    let mut rest = template;
    while let Some((before, after)) = rest.split_once("{{") {
        push(&mut found, before, false, false);
        let Some((name, after)) = after.split_once("}}") else {
            break;
        };
        match name.trim() {
            "what" => push(&mut found, what, true, false),
            "browser" => push(&mut found, to, true, true),
            _ => {}
        }
        rest = after;
    }
    push(&mut found, rest, false, false);
    found
}

fn push(found: &mut Vec<Piece>, text: &str, strong: bool, gives: bool) {
    if text.is_empty() {
        return;
    }
    let text = if strong { text.to_owned() } else { held(text) };
    found.push(Piece {
        text: text.into(),
        strong,
        gives,
    });
}

fn held(text: &str) -> String {
    let inner = text.trim_matches(' ');
    let start = text.len() - text.trim_start_matches(' ').len();
    let end = text.len() - inner.len() - start;
    let space = |count: usize| String::from(HELD_SPACE).repeat(count);
    format!("{}{inner}{}", space(start), space(end))
}

#[cfg(test)]
mod tests {
    use super::{Going, covers, sentence};
    use crate::Reaches;
    use linkunbound_core::{Language, Strings};
    use slint::Model;

    fn spanish() -> Strings {
        Language::of_code("es").expect("es is embedded").strings()
    }

    fn work() -> Going {
        Going {
            to: "Chrome · Trabajo".to_owned(),
            can_private: true,
        }
    }

    fn whole(what: &str, going: Option<&Going>, private: bool) -> String {
        sentence(&spanish(), what, going, private).whole.into()
    }

    #[test]
    fn the_sentence_says_how_far_the_choice_reaches_and_where_it_opens() {
        let work = work();
        let site = "Todo example.com";
        assert_eq!(
            whole(site, Some(&work), false),
            "Todo example.com se abrirá siempre en Chrome · Trabajo"
        );
        assert_eq!(
            whole(site, Some(&work), true),
            "Todo example.com se abrirá siempre en Chrome · Trabajo, en privado"
        );
        assert_eq!(
            whole("", Some(&work), false),
            "Solo esta vez, en Chrome · Trabajo"
        );
        assert_eq!(
            whole("", Some(&work), true),
            "Solo esta vez, en Chrome · Trabajo, en privado"
        );
        assert_eq!(
            whole(site, None, false),
            "Todo example.com se abrirá siempre donde elijas"
        );
        assert_eq!(whole("", None, true), "Solo esta vez, sin guardar nada");
    }

    #[test]
    fn a_browser_without_private_windows_says_so_instead() {
        let never = Going {
            to: "Vivaldi".to_owned(),
            can_private: false,
        };
        assert_eq!(
            whole("Todo example.com", Some(&never), true),
            "Vivaldi no abre ventanas privadas: elige otro"
        );
        assert_eq!(
            whole("", Some(&never), false),
            "Solo esta vez, en Vivaldi",
            "outside private it opens as any other"
        );
    }

    #[test]
    fn only_the_destination_gives_way_and_the_names_carry_the_weight() {
        let said = sentence(&spanish(), "Todo example.com", Some(&work()), false);
        let pieces: Vec<_> = said
            .pieces
            .iter()
            .map(|one| (one.text.to_string(), one.strong, one.gives))
            .collect();
        assert_eq!(
            pieces,
            [
                ("Todo example.com".to_owned(), true, false),
                ("\u{a0}se abrirá siempre en\u{a0}".to_owned(), false, false),
                ("Chrome · Trabajo".to_owned(), true, true),
            ]
        );
        assert_eq!(said.what, "Todo example.com");
        assert_eq!(said.to, "Chrome · Trabajo");
        assert_eq!(said.plain, "\u{a0}se abrirá siempre en\u{a0}");
    }

    #[test]
    fn each_reach_names_what_it_covers() {
        let words = spanish();
        let url = "https://docs.example.com/guias/uno.pdf?x=1";
        let said = |reach| {
            covers(
                &words,
                reach,
                url,
                "docs.example.com",
                "example.com",
                Some("Slack"),
            )
        };
        assert_eq!(said(Reaches::Once), "");
        assert_eq!(said(Reaches::Url), "Esta dirección exacta");
        assert_eq!(said(Reaches::Host), "Todo docs.example.com");
        assert_eq!(said(Reaches::Site), "Todo example.com");
        assert_eq!(
            said(Reaches::Prefix),
            "Lo que empiece con docs.example.com/guias"
        );
        assert_eq!(said(Reaches::Suffix), "Lo que termine con .pdf");
        assert_eq!(said(Reaches::Contains), "Lo que contenga guias");
        assert_eq!(said(Reaches::FromApp), "Todo lo que llegue desde Slack");
        assert_eq!(
            covers(
                &words,
                Reaches::Site,
                "file:///C:/Users/a/informe.PDF",
                "informe.PDF",
                "informe.pdf",
                None
            ),
            "Todo archivo .pdf"
        );
    }
}
