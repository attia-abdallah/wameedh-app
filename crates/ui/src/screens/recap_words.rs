//! What a year recap says and which screens someone gets (P8.05; R122, R126, R127): the app's
//! sentences in the reader's language, the blanks of a text filled for one person, and the
//! screens that have nothing to say left out.

use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::recap::{Layer, Moment, Recap, Screen, Shot};

use crate::i18n::t;
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::comma;
use crate::screens::logistics_words::of;
use crate::screens::media::how_many;
use crate::screens::ticket_words::first_name;

/// Every number a recap can show, in the order they are picked from.
pub const STATS: [&str; 11] = [
    "evenings",
    "hours",
    "tasks",
    "workshops",
    "certificates",
    "tickets",
    "took",
    "borrowed",
    "streak",
    "points",
    "stars",
];

/// "2026–2027", kept on one line (the word joiner after the dash).
pub fn years(year: i32) -> String {
    format!("{year}\u{2013}\u{2060}{}", year + 1)
}

/// "Your year, 2026–2027".
pub fn your_year(lang: Lang, year: i32) -> String {
    with(lang, "rcp-your-year", &[("years", years(year))])
}

fn day(lang: Lang, iso: &str) -> String {
    Day::parse(iso)
        .map(|d| d.short_with_weekday(lang))
        .unwrap_or_default()
}

/// "Oct", above a point of the trace.
pub fn month(lang: Lang, iso: &str) -> String {
    let Some(d) = Day::parse(iso) else {
        return String::new();
    };
    let whole = d.short_month_year(lang);
    let m = whole
        .strip_suffix(&format!(" {}", d.year))
        .unwrap_or(&whole);
    let mut c = m.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}

/// "October", inside a sentence.
fn long_month(lang: Lang, iso: &str) -> String {
    let Some(d) = Day::parse(iso) else {
        return String::new();
    };
    let whole = d.month_year(lang);
    whole
        .strip_suffix(&format!(" {}", d.year))
        .unwrap_or(&whole)
        .to_string()
}

/// "23 evenings at the club"; the number alone and its words are `figure`'s.
pub fn counted(lang: Lang, stat: &str, n: u32) -> String {
    with_n(lang, &format!("rcp-n-{stat}"), n as usize)
}

/// ("23", "evenings at the club"): the number big, and what it counts.
pub fn figure(lang: Lang, stat: &str, n: u32) -> (String, String) {
    (
        n.to_string(),
        with_n(lang, &format!("rcp-l-{stat}"), n as usize),
    )
}

/// "Your first workshop" over "Intro to Arduino, A103".
pub fn moment(lang: Lang, m: &Moment) -> (String, String) {
    let place = m.place.clone().unwrap_or_default();
    let n = m.n.unwrap_or(1);
    match m.kind.as_str() {
        "first" => {
            let key = if m.ever {
                "rcp-m-first-ever"
            } else {
                "rcp-m-first"
            };
            let line = match &m.room {
                Some(r) => format!("{place}{}{r}", comma(lang)),
                None => place,
            };
            (t(lang, key, None), line)
        }
        "certificate" => (place, t(lang, "rcp-m-certificate", None)),
        "helped" => (place, with_n(lang, "rcp-m-helped", n as usize)),
        "took" => (place, with_n(lang, "rcp-m-took", n as usize)),
        _ => (
            counted(lang, "evenings", n),
            with(lang, "rcp-m-last", &[("day", day(lang, &m.day))]),
        ),
    }
}

/// "Open day, Sat 12 Dec. With Rami."
fn story(lang: Lang, s: &Shot) -> String {
    let place = format!("{}{}{}", s.album, comma(lang), day(lang, &s.day));
    let names = match s.with.as_slice() {
        [] => {
            return if place.ends_with('.') {
                place
            } else {
                format!("{place}.")
            };
        }
        [a] => a.clone(),
        [a, b, ..] => with(lang, "rcp-two", &[("a", a.clone()), ("b", b.clone())]),
    };
    with(
        lang,
        "rcp-with",
        &[
            ("place", place.trim_end_matches('.').to_string()),
            ("names", names),
        ],
    )
}

/// "23 evenings at the club, 4 stars, and 412 pictures for everyone else to remember the year."
fn thanks_line(lang: Lang, r: &Recap) -> Option<String> {
    let mut parts: Vec<String> = ["evenings", "stars"]
        .iter()
        .filter_map(|s| r.facts.numbers.get(*s).map(|n| counted(lang, s, *n)))
        .collect();
    if let Some(n) = r.facts.numbers.get("took") {
        parts.push(with_n(lang, "rcp-thanks-took", *n as usize));
    }
    let last = parts.pop()?;
    let said = match parts.len() {
        0 => last,
        1 => with(lang, "rcp-two", &[("a", parts.remove(0)), ("b", last)]),
        _ => with(
            lang,
            "rcp-and",
            &[("a", parts.join(comma(lang))), ("b", last)],
        ),
    };
    Some(format!("{said}."))
}

/// One of the app's own sentences; none when this person has nothing to put in it.
pub fn say(lang: Lang, key: &str, r: &Recap) -> Option<String> {
    let name = first_name(&r.name);
    match key {
        "opening" => Some(with(
            lang,
            "rcp-opening",
            &[("name", name.clone()), ("of", of(lang, &name))],
        )),
        "opening-line" => {
            let (a, b) = (r.facts.first.as_deref()?, r.facts.last.as_deref()?);
            let (a, b) = (long_month(lang, a), long_month(lang, b));
            (a != b).then(|| with(lang, "rcp-opening-line", &[("first", a), ("last", b)]))
        }
        "pictures" => Some(with(
            lang,
            "rcp-in-pictures",
            &[("what", how_many(lang, r.pictures, r.videos)?)],
        )),
        "picture" => one(r).map(|s| story(lang, s)),
        "took" => {
            let n = *r.facts.numbers.get("took")?;
            // "And", after the ones they are in.
            let key = if r.pictures + r.videos > 0 {
                "rcp-took-and"
            } else {
                "rcp-took"
            };
            Some(with_n(lang, key, n as usize))
        }
        "took-line" => r
            .most_took
            .as_ref()
            .map(|a| with(lang, "rcp-took-line", &[("album", a.clone())])),
        "thanks" => Some(with(lang, "rcp-thanks", &[("name", name)])),
        "thanks-line" => thanks_line(lang, r),
        _ => None,
    }
}

/// The app's sentence as it is edited: with its blanks, not one person's words.
pub fn say_blank(lang: Lang, key: &str) -> String {
    t(lang, &format!("rcp-say-{key}"), None)
}

/// "{name}, welcome": each blank filled for this person. One that isn't a blank stays as typed.
pub fn fill(lang: Lang, text: &str, r: &Recap) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let Some(j) = rest[i..].find('}') else {
            rest = &rest[i..];
            break;
        };
        let blank = &rest[i + 1..i + j];
        match blank {
            "name" => out.push_str(&first_name(&r.name)),
            "year" => out.push_str(&years(r.year)),
            "workshop" => out.push_str(r.facts.most.as_deref().unwrap_or_default()),
            "first_day" => out.push_str(&day(lang, r.facts.first.as_deref().unwrap_or(""))),
            "last_day" => out.push_str(&day(lang, r.facts.last.as_deref().unwrap_or(""))),
            // The ones only the app's own sentences use.
            "pictures" => {
                out.push_str(&how_many(lang, r.pictures, r.videos).unwrap_or_default());
            }
            "first" => out.push_str(&long_month(lang, r.facts.first.as_deref().unwrap_or(""))),
            "last" => out.push_str(&long_month(lang, r.facts.last.as_deref().unwrap_or(""))),
            "story" => out.push_str(&one(r).map(|s| story(lang, s)).unwrap_or_default()),
            "album" => out.push_str(r.most_took.as_deref().unwrap_or_default()),
            s if STATS.contains(&s) => {
                out.push_str(&r.facts.numbers.get(s).copied().unwrap_or(0).to_string());
            }
            _ => out.push_str(&rest[i..=i + j]),
        }
        rest = &rest[i + j + 1..];
    }
    out.push_str(rest);
    out
}

/// What a text layer says to this person.
pub fn said(lang: Lang, l: &Layer, r: &Recap) -> Option<String> {
    match (&l.text, &l.say) {
        (Some(text), _) => Some(fill(lang, text, r)),
        (None, Some(key)) => say(lang, key, r),
        _ => None,
    }
    .filter(|s| !s.trim().is_empty())
}

/// How many of the sheet show; the next one is the picture with a screen of its own.
fn sheet_count(r: &Recap) -> usize {
    let layers = r.screens.iter().flat_map(|s| &s.layers);
    layers
        .filter(|l| l.kind == "pictures" && l.what.as_deref() == Some("in") && l.items.is_none())
        .map(|l| l.count.unwrap_or(6) as usize)
        .max()
        .unwrap_or(0)
}

/// The picture shown alone when nobody chose one: the best that isn't on the sheet.
fn one(r: &Recap) -> Option<&Shot> {
    let picture = |s: &&Shot| s.kind == "picture";
    // The one a person's recap was given instead.
    let given = r
        .screens
        .iter()
        .flat_map(|s| &s.layers)
        .filter(|l| l.what.as_deref() == Some("one"))
        .find_map(|l| l.items.as_ref()?.first());
    if let Some(id) = given {
        return r.chosen.iter().find(|s| s.id == *id);
    }
    r.inside
        .iter()
        .skip(sheet_count(r))
        .find(picture)
        .or_else(|| r.inside.iter().find(picture))
}

/// The pictures of a layer this person may see.
pub fn shots(l: &Layer, r: &Recap) -> Vec<Shot> {
    let many = l.count.unwrap_or(6) as usize;
    if let Some(ids) = &l.items {
        return ids
            .iter()
            .filter_map(|id| r.chosen.iter().find(|s| s.id == *id))
            .cloned()
            .collect();
    }
    match l.what.as_deref() {
        Some("in") => r.inside.iter().take(many).cloned().collect(),
        Some("took") => r.took.iter().take(many).cloned().collect(),
        Some("one") => one(r).cloned().into_iter().collect(),
        _ => Vec::new(),
    }
}

/// The light is one screen in two steps: the bulb to tap, then thank you.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Whole,
    Light,
    Thanks,
}

/// Whether a layer has something to show this person.
fn has(lang: Lang, l: &Layer, r: &Recap) -> bool {
    match l.kind.as_str() {
        "number" => l
            .stat
            .as_deref()
            .is_some_and(|s| r.facts.numbers.get(s).is_some_and(|n| *n > 0)),
        "moments" => !r.facts.moments.is_empty(),
        "pictures" => !shots(l, r).is_empty(),
        "text" => said(lang, l, r).is_some(),
        _ => true,
    }
}

/// The screens this person gets: one whose numbers, points or pictures are all missing isn't
/// shown (R122, R126). The others lose only the layers that are.
pub fn screens(lang: Lang, r: &Recap) -> Vec<Screen> {
    r.screens
        .iter()
        .filter_map(|s| {
            let facts = |l: &&Layer| matches!(l.kind.as_str(), "number" | "moments" | "pictures");
            let asked = s.layers.iter().filter(facts).count();
            let kept: Vec<Layer> = s
                .layers
                .iter()
                .filter(|l| has(lang, l, r))
                .cloned()
                .collect();
            if asked > 0 && kept.iter().filter(facts).count() == 0 {
                return None;
            }
            if kept.is_empty() && s.kind != "light" && s.back != "file" {
                return None;
            }
            Some(Screen {
                layers: kept,
                ..s.clone()
            })
        })
        .collect()
}

/// The steps of the bars at the top: (which screen, which part of it).
pub fn steps(all: &[Screen]) -> Vec<(usize, Part)> {
    all.iter()
        .enumerate()
        .flat_map(|(i, s)| {
            if s.kind == "light" {
                vec![(i, Part::Light), (i, Part::Thanks)]
            } else {
                vec![(i, Part::Whole)]
            }
        })
        .collect()
}

/// When each layer of a screen starts, in milliseconds after it opens: the trace takes 1.1 s
/// from top to bottom, and a layer comes when it is reached, or after the one before.
pub fn starts(layers: &[Layer]) -> Vec<u32> {
    const DRAWN: u32 = 1100;
    const SHOWS: u32 = 360;
    let n = layers.len().max(1) as u32;
    let mut before = 0;
    layers
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let at = if l.starts.as_deref() == Some("after") && i > 0 {
                before + SHOWS / 2
            } else {
                (120 + DRAWN * i as u32 / (n + 1)).max(before)
            } + l.delay.unwrap_or(0) * 100;
            before = at;
            at
        })
        .collect()
}

/// What a screen is called in the editor: its own name, or its kind's.
pub fn screen_name(lang: Lang, s: &Screen) -> String {
    s.name
        .clone()
        .unwrap_or_else(|| t(lang, &format!("rcp-s-{}", s.kind), None))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use serde_json::json;

    pub(crate) fn amina() -> Recap {
        serde_json::from_value(json!({
            "year": 2026, "person": "p", "name": "Amina Belkacem",
            "screens": [
                { "id": "opening", "kind": "opening", "back": "trace", "layers": [
                    { "id": "a", "kind": "text", "say": "opening" }, { "id": "b", "kind": "text", "say": "opening-line" }] },
                { "id": "year", "kind": "year", "back": "trace", "layers": [{ "id": "m", "kind": "moments" }] },
                { "id": "numbers", "kind": "numbers", "back": "trace", "layers": [
                    { "id": "e", "kind": "number", "stat": "evenings", "as": "number" },
                    { "id": "t", "kind": "number", "stat": "tasks", "as": "number" }] },
                { "id": "stars", "kind": "stars", "back": "trace", "layers": [{ "id": "s", "kind": "number", "stat": "stars", "as": "stars" }] },
                { "id": "pictures", "kind": "pictures", "back": "trace", "layers": [
                    { "id": "t", "kind": "text", "say": "pictures" }, { "id": "p", "kind": "pictures", "what": "in", "count": 2 }] },
                { "id": "picture", "kind": "picture", "back": "trace", "layers": [
                    { "id": "p", "kind": "pictures", "what": "one" }, { "id": "t", "kind": "text", "say": "picture" }] },
                { "id": "light", "kind": "light", "back": "trace", "layers": [{ "id": "t", "kind": "text", "say": "thanks" }] }
            ],
            "facts": { "numbers": { "evenings": 23, "stars": 4, "took": 412 },
                "moments": [{ "kind": "first", "day": "2026-10-04", "place": "Intro to Arduino", "room": "A103", "ever": true }],
                "first": "2026-10-04", "last": "2027-06-08" },
            "pictures": 38, "videos": 3,
            "in": [ { "id": "1", "kind": "picture", "album": "Open day", "day": "2026-12-12" },
                    { "id": "2", "kind": "video", "album": "Open day", "day": "2026-12-12" },
                    { "id": "3", "kind": "video", "album": "Trip", "day": "2027-01-02" },
                    { "id": "4", "kind": "picture", "album": "Open day", "day": "2026-12-12", "with": ["Rami"] } ]
        }))
        .unwrap()
    }

    #[test]
    fn the_apps_sentences_are_filled_for_the_person() {
        let r = amina();
        let s = |k| {
            say(Lang::En, k, &r)
                .unwrap_or_default()
                .replace(['\u{2068}', '\u{2069}'], "")
        };
        assert_eq!(s("opening"), "Amina’s year at Wameedh");
        assert_eq!(
            s("opening-line"),
            "From the first workshop in October to the last check-in in June."
        );
        assert_eq!(s("pictures"), "You’re in 38 pictures and 3 videos");
        assert_eq!(s("picture"), "Open day, Sat 12 Dec. With Rami.");
        assert_eq!(s("took"), "And 412 you took");
        assert_eq!(
            s("thanks-line"),
            "23 evenings at the club, 4 stars, and 412 pictures for everyone else to remember the year."
        );
        assert_eq!(month(Lang::En, "2026-10-04"), "Oct");
    }

    #[test]
    fn a_screen_with_nothing_to_say_is_left_out() {
        let mut r = amina();
        let kinds = |r: &Recap| {
            screens(Lang::En, r)
                .into_iter()
                .map(|s| s.kind)
                .collect::<Vec<_>>()
        };
        assert_eq!(
            kinds(&r),
            [
                "opening", "year", "numbers", "stars", "pictures", "picture", "light"
            ]
        );
        // The tasks of someone who did none are gone, the evenings stay.
        assert_eq!(screens(Lang::En, &r)[2].layers.len(), 1);
        assert_eq!(steps(&screens(Lang::En, &r)).len(), 8);
        r.facts.numbers.clear();
        r.inside.clear();
        r.pictures = 0;
        r.videos = 0;
        assert_eq!(kinds(&r), ["opening", "year", "light"]);
    }

    #[test]
    fn the_picture_alone_is_not_one_of_the_sheet() {
        let r = amina();
        assert_eq!(one(&r).map(|s| s.id.as_str()), Some("4"));
        let mut few = r.clone();
        few.inside.truncate(1);
        assert_eq!(one(&few).map(|s| s.id.as_str()), Some("1"));
    }

    #[test]
    fn blanks_are_filled_and_the_rest_stays_as_typed() {
        let r = amina();
        assert_eq!(
            fill(Lang::En, "{name}, {evenings} and {tasks}", &r),
            "Amina, 23 and 0"
        );
        assert_eq!(
            fill(Lang::En, "{year}: {what} {", &r),
            "2026–\u{2060}2027: {what} {"
        );
        let mut r = r;
        r.facts.first = Some("2026-10-03".into());
        r.facts.last = None;
        assert_eq!(
            fill(Lang::En, "From {first_day}{last_day}", &r),
            "From Sat 3 Oct"
        );
    }

    #[test]
    fn a_layer_comes_when_the_trace_reaches_it_or_after_the_one_before() {
        let l = |starts: &str, delay| Layer {
            starts: Some(starts.into()),
            delay: Some(delay),
            ..Default::default()
        };
        assert_eq!(
            starts(&[l("trace", 0), l("after", 0), l("trace", 5)]),
            [120, 300, 1170]
        );
    }
}
