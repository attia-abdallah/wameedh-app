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
    let src = match lang {
        Lang::En => EN,
        Lang::Fr => FR,
        Lang::Ar => AR,
    };
    let id = lang.tag().parse().expect("valid language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    bundle.set_use_isolating(true);
    let res =
        FluentResource::try_new(src.to_string()).expect("the .ftl file parses (checked by tests)");
    bundle
        .add_resource(res)
        .expect("no duplicate message ids (checked by tests)");
    bundle
}

/// The message `id` in `lang`, with optional arguments. A missing message shows its
/// id, so a gap is visible in testing instead of an empty line.
pub fn t(lang: Lang, id: &str, args: Option<&FluentArgs>) -> String {
    BUNDLES.with(|b| {
        let mut map = b.borrow_mut();
        let bundle = map.entry(lang).or_insert_with(|| build(lang));
        let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
            return id.to_string();
        };
        let mut errors = vec![];
        let text = bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned();
        // A French day ends with its own full stop ("6 déc.").
        if lang == Lang::Fr {
            one_stop(text)
        } else {
            text
        }
    })
}

/// "6 déc.. 0:42" is "6 déc. 0:42"; three dots stay three.
/// The day may end inside the marks Fluent puts around it.
fn one_stop(text: String) -> String {
    let text = text.replace(".\u{2069}.", ".\u{2069}");
    if !text.contains("..") {
        return text;
    }
    let chars: Vec<char> = text.chars().collect();
    let dot = |i: Option<usize>| i.and_then(|i| chars.get(i)) == Some(&'.');
    (0..chars.len())
        .filter(|&i| {
            let second_of_two = dot(Some(i))
                && dot(i.checked_sub(1))
                && !dot(i.checked_sub(2))
                && !dot(Some(i + 1));
            !second_of_two
        })
        .map(|i| chars[i])
        .collect()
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
        assert_eq!(one_stop("Et puis... voilà".into()), "Et puis... voilà");
        assert_eq!(one_stop("le 6 déc..".into()), "le 6 déc.");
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

    /// Every key the code asks for by name exists (a rename once left Log in
    /// showing raw keys).
    #[test]
    fn every_key_used_exists() {
        let known = ids(EN);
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
