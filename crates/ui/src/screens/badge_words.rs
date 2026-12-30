//! What a badge says and how it looks (P8.01), the same for whoever gives them, on Me and on
//! the public profile: its name, its rule in words, what met it, and its round mark.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::badges::{Had, Rule, Why};
use wameedh_words::note::badge_name;

use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::{comma, day};
use crate::screens::logistics_words::of;
use crate::screens::media::{Thumbs, when_seen};

/// The marks a badge can have, in the order they are picked from.
pub const ICONS: [(&str, Icon); 8] = [
    ("bulb", Icon::Bulb),
    ("check", Icon::Check),
    ("certificate", Icon::Certificate),
    ("people", Icon::People),
    ("trophy", Icon::Trophy),
    ("projects", Icon::Projects),
    ("star", Icon::Star),
    ("clock", Icon::Clock),
];

/// The pictures of badges by their id (an empty address: it couldn't be had).
#[derive(Clone, Copy)]
pub struct BadgeMarks(pub Thumbs);

/// Its text: of one the app came with, in the reader's language.
pub fn about(lang: Lang, builtin: Option<&str>, about: Option<&str>) -> Option<String> {
    match (builtin, about) {
        (Some("came"), Some(_)) => Some(t(lang, "badge-came-about", None)),
        (_, a) => a.map(str::to_string),
    }
}

/// "Scan the QR code at a workshop", "10 check-ins in a year".
fn condition(lang: Lang, r: &Rule, place: Option<String>) -> String {
    let workshop = r.at == "workshop" && matches!(r.when.as_str(), "scan" | "check_in" | "helped");
    let key = format!(
        "bdg-rule-{}{}",
        r.when,
        if workshop { "-workshop" } else { "" }
    );
    let mut said = with_n(lang, &key, r.times as usize);
    if let Some(place) = place {
        said = with(lang, "bdg-rule-place", &[("rule", said), ("place", place)]);
    }
    if r.year {
        said = with(lang, "bdg-rule-year", &[("rule", said)]);
    }
    said
}

/// Every condition; `named` finds a workshop's name by its id.
pub fn rule_line(lang: Lang, rules: &[Rule], named: impl Fn(&str) -> Option<String>) -> String {
    rules
        .iter()
        .map(|r| condition(lang, r, r.place.clone().or_else(|| named(&r.at))))
        .collect::<Vec<_>>()
        .join(comma(lang))
}

/// "10th check-in Mon 7 Dec, Embedded Systems".
pub fn met_line(lang: Lang, w: &Why, on: &str, this_year: i32) -> String {
    let kind = if w.kind == "scan" {
        "check_in"
    } else {
        &w.kind
    };
    let n = w.n.max(1);
    let mut a = fluent_bundle::FluentArgs::new();
    a.set("n", n);
    a.set("nth", with_n(lang, "bdg-nth", n as usize));
    let what = t(lang, &format!("bdg-met-{kind}"), Some(&a));
    let said = with(
        lang,
        "bdg-met-day",
        &[("what", what), ("day", day(lang, on, this_year))],
    );
    match &w.place {
        Some(p) => format!("{said}{}\u{2068}{p}\u{2069}", comma(lang)),
        None => said,
    }
}

/// What everyone reads of a badge someone has: "Reached the final at Roboko 2026, Algiers.
/// Given by Abdallah, Sun 3 May." Without words of its own, only the day.
pub fn had_line(lang: Lang, b: &Had, this_year: i32) -> (Option<String>, String) {
    let on = day(lang, &b.day, this_year);
    let given = b.by.as_ref().map(|by| {
        let by = crate::screens::ticket_words::first_name(by);
        with(
            lang,
            "bdg-given-by",
            &[("by", by), ("day", on.trim_end_matches('.').to_string())],
        )
    });
    let says = about(lang, b.builtin.as_deref(), b.about.as_deref());
    match (says, given) {
        (Some(a), Some(g)) => (Some(format!("{a} {g}")), String::new()),
        (Some(a), None) => (Some(a), on),
        (None, Some(g)) => (Some(g), String::new()),
        (None, None) => (None, on),
    }
}

/// "from Abdallah and Imane": each once.
pub fn from_whom(lang: Lang, names: &[String]) -> Option<String> {
    let mut each: Vec<String> = Vec::new();
    for n in names {
        let n = crate::screens::ticket_words::first_name(n);
        if !each.contains(&n) {
            each.push(n);
        }
    }
    // "d’Abdallah et Imane": the first one says how it starts.
    if let Some(first) = each.first_mut() {
        *first = of(lang, first);
    }
    let last = each.pop()?;
    Some(if each.is_empty() {
        last
    } else {
        with(
            lang,
            "bdg-and",
            &[("a", each.join(comma(lang))), ("b", last)],
        )
    })
}

pub fn name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    badge_name(lang, builtin, name)
}

/// The round mark: an icon of ours, or the badge's own picture.
#[component]
pub fn BadgeMark(
    icon: String,
    #[prop(into)] picture: Signal<Option<String>>,
    /// Across: 40 in a list, 56 on a profile, 64 in the editor.
    #[prop(default = 56)]
    size: u32,
    /// Still to get: a dashed ring.
    #[prop(optional)]
    ahead: bool,
) -> impl IntoView {
    let marks = use_context::<BadgeMarks>();
    let node = NodeRef::<leptos::html::Span>::new();
    let ask = Callback::new(move |()| {
        if let (Some(m), Some(id)) = (marks, picture.get_untracked())
            && !m.0.urls.with_untracked(|u| u.contains_key(&id))
        {
            m.0.want.run(id);
        }
    });
    when_seen(node, Callback::new(move |_| ask.run(())));
    Effect::new(move |was: Option<Option<String>>| {
        let now = picture.get();
        if was.is_some_and(|w| w != now) {
            ask.run(());
        }
        now
    });
    let url = Memo::new(move |_| {
        let id = picture.get()?;
        marks.and_then(|m| m.0.urls.with(|u| u.get(&id).cloned()))
    });
    let drawn = ICONS
        .iter()
        .find(|(k, _)| *k == icon)
        .map_or(Icon::Bulb, |(_, i)| *i);
    view! {
        <span class="bdg-mark" class:bdg-ahead=ahead style:inline-size=format!("{size}px") style:block-size=format!("{size}px")
            class:sk=move || picture.with(Option::is_some) && url.with(Option::is_none) node_ref=node aria-hidden="true">
            {move || match (picture.get(), url.get()) {
                (Some(_), Some(u)) if !u.is_empty() => view! { <img src=u alt="" /> }.into_any(),
                (Some(_), None) => ().into_any(),
                // An icon stands for a picture that couldn't be had.
                _ => view! { <IconView icon=drawn size={if size < 50 { 20 } else { 24 }} /> }.into_any(),
            }}
        </span>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without the marks that keep a name's direction.
    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    fn rule(when: &str, at: &str, times: u32, year: bool) -> Rule {
        Rule {
            when: when.into(),
            at: at.into(),
            times,
            year,
            place: None,
        }
    }

    #[test]
    fn a_rule_reads_as_drawn() {
        let line = |r| plain(rule_line(Lang::En, &[r], |_| None));
        assert_eq!(
            line(rule("scan", "workshop", 1, false)),
            "Scan the QR code at a workshop"
        );
        assert_eq!(
            line(rule("check_in", "any", 10, true)),
            "10 check-ins in a year"
        );
        assert_eq!(
            line(rule("certificate", "any", 1, false)),
            "Get your first certificate"
        );
        assert_eq!(
            plain(rule_line(
                Lang::Ar,
                &[rule("check_in", "any", 10, true)],
                |_| None
            )),
            "10 مرات حضور في السنة"
        );
        assert_eq!(
            plain(rule_line(
                Lang::En,
                &[rule("helped", "w", 2, false)],
                |_| { Some("PCB design".into()) }
            )),
            "Help at 2 club events, PCB design"
        );
    }

    #[test]
    fn what_met_it_reads_as_drawn() {
        let w = |kind: &str, n, place: &str| Why {
            kind: kind.into(),
            n,
            year: false,
            place: Some(place.into()),
        };
        assert_eq!(
            plain(met_line(
                Lang::En,
                &w("check_in", 10, "Embedded Systems"),
                "2026-12-07",
                2026
            )),
            "10th check-in Mon 7 Dec, Embedded Systems"
        );
        assert_eq!(
            plain(met_line(
                Lang::En,
                &w("certificate", 1, "PCB design"),
                "2026-12-08",
                2026
            )),
            "First certificate confirmed Tue 8 Dec, PCB design"
        );
        assert!(
            plain(met_line(
                Lang::Ar,
                &w("check_in", 10, "x"),
                "2026-12-07",
                2026
            ))
            .contains("الحضور العاشر")
        );
        assert!(
            plain(met_line(Lang::Fr, &w("scan", 1, "x"), "2026-12-07", 2026))
                .starts_with("Premier pointage")
        );
    }

    #[test]
    fn every_kind_has_its_words_in_each_language() {
        for lang in [Lang::En, Lang::Fr, Lang::Ar] {
            for kind in [
                "scan",
                "check_in",
                "certificate",
                "helped",
                "ticket",
                "handed_in",
            ] {
                for at in ["any", "workshop"] {
                    for n in [1, 2, 3, 12] {
                        let said = rule_line(lang, &[rule(kind, at, n, true)], |_| None);
                        assert!(!said.contains("bdg-"), "{said}");
                        let met = Why {
                            kind: kind.into(),
                            n,
                            ..Why::default()
                        };
                        assert!(!met_line(lang, &met, "2026-12-07", 2026).contains("bdg-"));
                    }
                }
            }
        }
    }

    #[test]
    fn stars_say_who_gave_them_each_once() {
        let by = ["Abdallah Attia", "Imane Rahmani", "Abdallah Attia"].map(String::from);
        assert_eq!(
            plain(from_whom(Lang::En, &by).unwrap()),
            "Abdallah and Imane"
        );
        assert_eq!(
            plain(from_whom(Lang::Fr, &by).unwrap()),
            "d’Abdallah et Imane"
        );
        assert_eq!(from_whom(Lang::En, &[]), None);
    }
}
