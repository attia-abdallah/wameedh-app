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
        bundle
            .format_pattern(pattern, args, &mut errors)
            .into_owned()
    })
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
