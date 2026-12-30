//! The words the app and its server functions share: the languages, the dates, and what a
//! note says. Vercel builds only the server folder, so they live here and the app takes
//! them from `wameedh-core` and `wameedh-supa` as before.
//!
//! Nothing here touches the network or the screen.

pub mod certificate;
pub mod date;
pub mod lang;
pub mod note;

use std::cell::RefCell;
use std::collections::HashMap;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};

pub use lang::{Dir, Lang};

/// This crate's own texts; the app adds them to its bundles.
pub fn source(lang: Lang) -> &'static str {
    match lang {
        Lang::En => include_str!("../i18n/en.ftl"),
        Lang::Fr => include_str!("../i18n/fr.ftl"),
        Lang::Ar => include_str!("../i18n/ar.ftl"),
    }
}

/// A language's messages, from one or more texts. Placeables keep their own direction.
pub fn bundle(lang: Lang, sources: &[&str]) -> FluentBundle<FluentResource> {
    let id = lang.tag().parse().expect("valid language tag");
    let mut bundle = FluentBundle::new(vec![id]);
    bundle.set_use_isolating(true);
    for src in sources {
        let res = FluentResource::try_new(src.to_string())
            .expect("the .ftl file parses (checked by tests)");
        bundle
            .add_resource(res)
            .expect("no duplicate message ids (checked by tests)");
    }
    bundle
}

/// The message `id`. A missing one shows its id, so a gap is visible in testing instead
/// of an empty line.
pub fn message(
    bundle: &FluentBundle<FluentResource>,
    lang: Lang,
    id: &str,
    args: Option<&FluentArgs>,
) -> String {
    let Some(pattern) = bundle.get_message(id).and_then(|m| m.value()) else {
        return id.to_string();
    };
    let mut errors = vec![];
    let text = bundle
        .format_pattern(pattern, args, &mut errors)
        .into_owned();
    // A French day ends with its own full stop ("6 déc."); so can what somebody typed, in any
    // language ("Reason: they asked.").
    if lang == Lang::Fr {
        one_stop(text)
    } else {
        one_after_marks(text)
    }
}

thread_local! {
    static BUNDLES: RefCell<HashMap<Lang, FluentBundle<FluentResource>>> = RefCell::new(HashMap::new());
}

/// One of this crate's own messages.
pub(crate) fn t(lang: Lang, id: &str, args: Option<&FluentArgs>) -> String {
    BUNDLES.with(|b| {
        let mut map = b.borrow_mut();
        let own = map
            .entry(lang)
            .or_insert_with(|| bundle(lang, &[source(lang)]));
        message(own, lang, id, args)
    })
}

/// The full stop a sentence adds after a value that ends with one goes away. The value can stand
/// inside another one, so several marks can close between the two stops.
fn one_after_marks(text: String) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let before = out.trim_end_matches('\u{2069}');
        if c == '.' && before.len() < out.len() && before.ends_with('.') {
            continue;
        }
        out.push(c);
    }
    out
}

/// "6 déc.. 0:42" is "6 déc. 0:42"; three dots stay three.
/// The day may end inside the marks Fluent puts around it.
pub fn one_stop(text: String) -> String {
    let text = one_after_marks(text);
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

/// The name of anything the app comes with and an admin can rename: `kind` starts its key.
pub fn builtin_name(
    t: impl Fn(Lang, &str) -> String,
    lang: Lang,
    kind: &str,
    builtin: Option<&str>,
    name: &str,
) -> String {
    let Some(key) = builtin.map(|b| format!("{kind}-{}", b.replace('_', "-"))) else {
        return name.to_string();
    };
    // Renamed by the app admin (P0.34): the new name, in every language.
    let english = t(Lang::En, &key);
    if english == key || !english.eq_ignore_ascii_case(name.trim()) {
        return name.to_string();
    }
    t(lang, &key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn ids(lang: Lang) -> BTreeSet<String> {
        let res = FluentResource::try_new(source(lang).to_string()).expect("parses");
        res.entries()
            .filter_map(|e| match e {
                fluent_syntax::ast::Entry::Message(m) => Some(m.id.name.to_string()),
                _ => None,
            })
            .collect()
    }

    /// The three languages carry the same messages, and nothing Fluent couldn't read.
    #[test]
    fn languages_match() {
        let en = ids(Lang::En);
        for lang in Lang::ALL {
            assert_eq!(en, ids(lang), "{} differs", lang.tag());
            bundle(lang, &[source(lang)]);
        }
    }

    #[test]
    fn one_full_stop() {
        // Somebody's own words end with a full stop, two marks deep (the audit log on a phone).
        assert_eq!(
            one_after_marks("\u{2068}Reason: \u{2068}they asked.\u{2069}\u{2069}. 2 Dec".into()),
            "\u{2068}Reason: \u{2068}they asked.\u{2069}\u{2069} 2 Dec"
        );
        assert_eq!(one_stop("Et puis... voilà".into()), "Et puis... voilà");
        assert_eq!(one_stop("le 6 déc..".into()), "le 6 déc.");
        assert_eq!(
            one_stop("\u{2068}6 déc.\u{2069}. 0:42".into()),
            "\u{2068}6 déc.\u{2069} 0:42"
        );
    }
}
