//! Interface text in English, French and Arabic, from Fluent files in `i18n/`
//! (decided 11 Dec: Fluent handles Arabic's six plural forms). Never build sentences
//! by joining strings (design-rules 13): every sentence is one message.
//!
//! Placeables are wrapped in Unicode isolates, so a name, number or code inside an
//! Arabic sentence keeps its own direction (design-rules 17).

use std::cell::RefCell;
use std::collections::HashMap;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
use wameedh_core::Lang;

const EN: &str = include_str!("../i18n/en.ftl");
const FR: &str = include_str!("../i18n/fr.ftl");
const AR: &str = include_str!("../i18n/ar.ftl");

thread_local! {
    static BUNDLES: RefCell<HashMap<Lang, FluentBundle<FluentResource>>> = RefCell::new(HashMap::new());
}

fn build(lang: Lang) -> FluentBundle<FluentResource> {
    let own = match lang {
        Lang::En => EN,
        Lang::Fr => FR,
        Lang::Ar => AR,
    };
    // What a note says is shared with the server (server/words).
    wameedh_words::bundle(lang, &[own, wameedh_words::source(lang)])
}

/// The message `id` in `lang`, with optional arguments. A missing message shows its
/// id, so a gap is visible in testing instead of an empty line.
pub fn t(lang: Lang, id: &str, args: Option<&FluentArgs>) -> String {
    BUNDLES.with(|b| {
        let mut map = b.borrow_mut();
        let bundle = map.entry(lang).or_insert_with(|| build(lang));
        let text = wameedh_words::message(bundle, lang, id, args);
        // A text that was never written shows its own name on the page. The click test fails on
        // it (29 Dec: "hi-tab-check" stood where "To check" belongs, and only a photo showed it).
        if cfg!(debug_assertions) && text == id && id.contains('-') {
            leptos::logging::error!("no text called {id}");
        }
        whole_code(text)
    })
}

/// An error code stays on one line: "D-503" never ends a line at its hyphen. The word
/// joiner after the hyphen has no width.
fn whole_code(text: String) -> String {
    let b = text.as_bytes();
    let hyphens: Vec<usize> = (1..b.len().saturating_sub(3))
        .filter(|&i| {
            b[i] == b'-'
                && b[i - 1].is_ascii_uppercase()
                && b[i + 1..i + 4].iter().all(u8::is_ascii_digit)
                && (i < 2 || !b[i - 2].is_ascii_alphanumeric())
                && b.get(i + 4).is_none_or(|c| !c.is_ascii_alphanumeric())
        })
        .collect();
    let mut text = text;
    for i in hyphens.into_iter().rev() {
        text.insert(i + 1, '\u{2060}');
    }
    text
}

/// The parts of a line, a full stop between them: one, even after a day that has its own.
/// A name's direction marks can stand after that stop. An empty part is left out.
pub trait Sentences {
    fn sentences(&self) -> String;
}

impl Sentences for [String] {
    fn sentences(&self) -> String {
        let mut line = String::new();
        for part in self.iter().filter(|p| !p.is_empty()) {
            if !line.is_empty() {
                let ends = line.trim_end_matches(['\u{2068}', '\u{2069}']);
                line.push_str(if ends.ends_with('.') { " " } else { ". " });
            }
            line.push_str(part);
        }
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn an_error_code_never_breaks() {
        assert_eq!(
            whole_code("Error \u{2068}D-503\u{2069}".into()),
            "Error \u{2068}D-\u{2060}503\u{2069}"
        );
        assert_eq!(
            whole_code("Try again. Error A-429".into()),
            "Try again. Error A-\u{2060}429"
        );
        // A member's or a certificate's code is copied and typed: it stays as it is.
        let code = "\u{2068}W-2026-0142\u{2069}, \u{2068}W-0142\u{2069}";
        assert_eq!(whole_code(code.into()), code);
    }

    fn ids(src: &str) -> BTreeSet<String> {
        let res = FluentResource::try_new(src.to_string()).expect("parses");
        res.entries()
            .filter_map(|e| match e {
                fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_string()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn one_full_stop_after_a_french_day() {
        let line = |a: &str, b: &str| [a.to_string(), b.to_string()].sentences();
        assert_eq!(line("dim. 6 déc.", "0:42"), "dim. 6 déc. 0:42");
        assert_eq!(line("Sun 6 Dec", "0:42"), "Sun 6 Dec. 0:42");
        assert_eq!(
            line("\u{2068}6 déc.\u{2069}", "0:42"),
            "\u{2068}6 déc.\u{2069} 0:42"
        );
    }

    /// The three languages carry exactly the same messages.
    #[test]
    fn languages_match() {
        let en = ids(EN);
        assert_eq!(en, ids(FR), "fr.ftl differs from en.ftl");
        assert_eq!(en, ids(AR), "ar.ftl differs from en.ftl");
        for l in Lang::ALL {
            build(l);
        }
    }

    /// In French, "?", "!", ":" and ";" stay on the line of the word before them: the
    /// space there is a no-break one ("Retirer les titres de 2 personnes ?" once left
    /// its question mark alone on a phone).
    #[test]
    fn french_marks_stay_with_their_word() {
        let loose: Vec<&str> = [FR, wameedh_words::source(Lang::Fr)]
            .into_iter()
            .flat_map(str::lines)
            .filter(|l| !l.trim_start().starts_with('#'))
            .filter(|l| {
                l.match_indices(['?', '!', ':', ';']).any(|(at, _)| {
                    let next = l[at + 1..].chars().next();
                    l[..at].ends_with(' ')
                        && l[..at]
                            .trim_end()
                            .ends_with(|c: char| c.is_alphanumeric() || "}»)".contains(c))
                        && next.is_none_or(|c| c.is_whitespace() || c == '<')
                })
            })
            .collect();
        assert!(
            loose.is_empty(),
            "an ordinary space before a mark: {loose:#?}"
        );
    }

    /// Every key the code asks for by name exists (a rename once left Log in
    /// showing raw keys).
    #[test]
    fn every_key_used_exists() {
        let mut known = ids(EN);
        known.extend(ids(wameedh_words::source(Lang::En)));
        let mut missing = Vec::new();
        let mut stack = vec![std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = stack.pop() {
            for entry in std::fs::read_dir(&dir).expect("reads src") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let text = std::fs::read_to_string(&path).unwrap_or_default();
                for opener in [
                    "tr(\"",
                    "t(ui.lang.get(), \"",
                    "t(ui.lang.get_untracked(), \"",
                    "t(lang, \"",
                ] {
                    for (at, _) in text.match_indices(opener) {
                        // The end of another name, as in push_str(.
                        if text[..at].ends_with(|c: char| c.is_alphanumeric() || c == '_') {
                            continue;
                        }
                        let rest = &text[at + opener.len()..];
                        let key = &rest[..rest.find('"').unwrap_or(0)];
                        if !key.is_empty() && !known.contains(key) {
                            missing.push(format!("{}: {key}", path.display()));
                        }
                    }
                }
            }
        }
        assert!(missing.is_empty(), "keys not in en.ftl: {missing:#?}");
    }
}
