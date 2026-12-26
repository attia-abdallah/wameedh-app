//! How a loan is said, the same on every page: what is out, since when, back by when and how
//! late, who lent it.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::loans::{Borrower, Count, Found, Loan, Member, Move, Moved, Out};

use super::logistics_inventory::{comma, with_n};
use crate::i18n::{Sentences, t};
use crate::screens::people::title_name;
use crate::screens::unlock::first_name;

/// `Sentences` for parts that aren't in a list yet.
pub fn sentences(parts: impl IntoIterator<Item = String>) -> String {
    parts.into_iter().collect::<Vec<_>>().sentences()
}

/// The first letter in capitals: a day starts the sentence in French ("Sam. 12 déc.").
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Something typed by someone, in its own direction inside a sentence.
pub fn own(s: &str) -> String {
    format!("\u{2068}{s}\u{2069}")
}

/// An id of the app's own, for one press.
pub fn new_id() -> String {
    use wasm_bindgen::JsCast;
    let made = || {
        let crypto = js_sys::Reflect::get(&js_sys::global(), &"crypto".into()).ok()?;
        let make = js_sys::Reflect::get(&crypto, &"randomUUID".into()).ok()?;
        let make = make.dyn_into::<js_sys::Function>().ok()?;
        make.call0(&crypto).ok()?.as_string()
    };
    // Older than randomUUID: as much chance, in the same shape.
    made().unwrap_or_else(|| {
        let part = |n: u32| format!("{:04x}", (js_sys::Math::random() * f64::from(n)) as u32);
        let p: Vec<String> = (0..8).map(|_| part(65536)).collect();
        let (v, r) = (part(4096), part(4096));
        format!(
            "{}{}-{}-4{}-8{}-{}{}{}",
            p[0],
            p[1],
            p[2],
            &v[1..],
            &r[1..],
            p[3],
            p[4],
            p[5]
        )
    })
}

/// Days since 1 January 1970.
fn serial(d: Day) -> i64 {
    let y = i64::from(d.year) - i64::from(d.month <= 2);
    let era = y.div_euclid(400);
    let of_era = y.rem_euclid(400);
    let m = (i64::from(d.month) + 9) % 12;
    let of_year = (153 * m + 2) / 5 + i64::from(d.day) - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// "Sat 23 Jan"; with its year when it is another one and not in the next six months.
pub fn day(lang: Lang, iso: &str, today: &str) -> String {
    let (Some(d), Some(now)) = (Day::parse(iso), Day::parse(today)) else {
        return String::new();
    };
    let ahead = serial(d) - serial(now);
    let s = if d.year == now.year || (0..=183).contains(&ahead) {
        d.short_with_weekday(lang)
    } else {
        d.format_with_weekday(lang)
    };
    first(lang, d, s)
}

/// The first of a month is "1er" in French.
pub fn first(lang: Lang, d: Day, said: String) -> String {
    if lang == Lang::Fr && d.day == 1 {
        said.replacen(" 1 ", " 1er ", 1)
    } else {
        said
    }
}

/// How many days past the day it was due.
pub fn days_late(l: &Loan, today: &str) -> u32 {
    let due = l.back_by.as_deref().and_then(Day::parse);
    match (due, Day::parse(today)) {
        (Some(d), Some(now)) => (serial(now) - serial(d)).max(0) as u32,
        _ => 0,
    }
}

fn on(lang: Lang, key: &str, day: String) -> String {
    let mut a = FluentArgs::new();
    a.set("day", day);
    t(lang, key, Some(&a))
}

pub fn since(lang: Lang, l: &Loan, today: &str) -> String {
    on(lang, "ln-since", day(lang, &l.since, today))
}

/// "Back by Mon 30 Nov, 9 days late".
pub fn back_by(lang: Lang, l: &Loan, today: &str) -> Option<String> {
    let due = l.back_by.as_deref()?;
    let s = on(lang, "ln-back-by-day", day(lang, due, today));
    Some(match days_late(l, today) {
        0 => s,
        n => format!("{s}{}{}", comma(lang), with_n(lang, "ln-late", n)),
    })
}

/// "Lent by Ayoub", "From Ayoub": the first name.
pub fn by(lang: Lang, key: &str, l: &Loan) -> Option<String> {
    let mut a = FluentArgs::new();
    a.set("by", first_name(l.lent_by.as_deref()?));
    Some(t(lang, key, Some(&a)))
}

/// "Arduino Uno 2, Motors with wheels 4".
pub fn counts<'a>(lang: Lang, items: impl IntoIterator<Item = (&'a str, u32)>) -> String {
    items
        .into_iter()
        .map(|(name, n)| format!("{} {n}", own(name)))
        .collect::<Vec<_>>()
        .join(comma(lang))
}

pub fn out(lang: Lang, items: &[Out]) -> String {
    counts(lang, items.iter().map(|i| (i.name.as_str(), i.n)))
}

/// A name inside a sentence: a team's starts with its article in French, "l’équipe Volt".
pub fn within(lang: Lang, name: &str) -> String {
    match name.strip_prefix("Équipe ") {
        Some(rest) if lang == Lang::Fr => format!("l’équipe {rest}"),
        _ => name.to_string(),
    }
}

/// A list inside a sentence. Its names have their own direction, so an Arabic list that starts
/// with one in Latin letters has to say that it goes from the right.
pub fn inside(lang: Lang, list: String) -> String {
    match lang {
        Lang::Ar => format!("\u{200F}{list}"),
        _ => list,
    }
}

/// Who it goes to, after "to": Arabic writes the word and the name as one, "لفريق Volt".
pub fn to_whom(lang: Lang, name: &str) -> String {
    let arabic = |c: char| ('\u{0620}'..'\u{064B}').contains(&c);
    match name.strip_prefix("ال") {
        _ if lang != Lang::Ar => within(lang, name),
        Some(rest) => format!("لل{rest}"),
        None if name.starts_with(arabic) => format!("ل{name}"),
        None => format!("لـ {name}"),
    }
}

/// "de Karim Bouzid", "d’Ilyes Hamdi", in French; the name alone elsewhere.
pub fn of(lang: Lang, name: &str) -> String {
    let name = within(lang, name);
    if lang != Lang::Fr {
        return name;
    }
    let first = crate::screens::search::plain(&name);
    if first.starts_with(['a', 'e', 'i', 'o', 'u', 'y']) && !first.starts_with("ya") {
        format!("d’{name}")
    } else {
        format!("de {name}")
    }
}

/// The letters in the circle: two, one in Arabic, whose letters would join.
pub fn letters(name: &str) -> String {
    let two = crate::screens::past_years::initials(name);
    match two.chars().next() {
        Some(c) if ('\u{0590}'..'\u{0900}').contains(&c) => c.to_string(),
        _ => two,
    }
}

/// "Member, L2. ilyes.h"; a team's people and what it is for; someone's phone.
pub fn found_line(lang: Lang, f: &Found) -> String {
    if let Some(members) = &f.members {
        let n = (!members.is_empty()).then(|| with_n(lang, "ln-people", members.len() as u32));
        let parts = n.into_iter().chain(f.event.as_deref().map(own));
        return parts.collect::<Vec<_>>().join(comma(lang));
    }
    if f.person.is_none() {
        return without_account(lang, f.phone.as_deref());
    }
    let title = f.title.as_ref().map_or_else(
        || t(lang, "title-member", None),
        |x| title_name(lang, x.builtin.as_deref(), &x.name),
    );
    let first = std::iter::once(title)
        .chain(f.level.clone())
        .collect::<Vec<_>>()
        .join(comma(lang));
    sentences(std::iter::once(first).chain(f.username.as_deref().map(own)))
}

/// Who is in a group.
pub fn names(lang: Lang, members: &[Member]) -> String {
    let all: Vec<_> = members.iter().map(|m| m.name.as_str()).collect();
    all.join(comma(lang))
}

/// The same, with the numbers to call: "Samir Hadj (0555 12 34 56), Lina Saadi".
fn names_to_call(lang: Lang, members: &[Member]) -> String {
    let one = |m: &Member| match &m.phone {
        Some(p) => format!("{} ({})", own(&m.name), own(p)),
        None => m.name.clone(),
    };
    members
        .iter()
        .map(one)
        .collect::<Vec<_>>()
        .join(comma(lang))
}

/// "No account. 0555 12 34 56".
pub fn without_account(lang: Lang, phone: Option<&str>) -> String {
    let phone = phone.map(|p| format!("\u{2066}{p}\u{2069}"));
    sentences(std::iter::once(t(lang, "ln-no-account", None)).chain(phone))
}

/// Under a borrower's name: "L3, group 1. Also in Team Volt", or who is in the team.
pub fn borrower_line(lang: Lang, b: &Borrower) -> String {
    if b.grouped {
        return names_to_call(lang, &b.members);
    }
    if !b.account {
        return without_account(lang, b.phone.as_deref());
    }
    let group = b.group.as_ref().map(|g| {
        let mut a = FluentArgs::new();
        a.set("group", g.clone());
        t(lang, "ln-group", Some(&a))
    });
    let studies = b.level.clone().into_iter().chain(group);
    let studies = studies.collect::<Vec<_>>().join(comma(lang));
    let teams = (!b.teams.is_empty()).then(|| {
        let names: Vec<_> = b.teams.iter().map(|n| within(lang, n)).collect();
        let mut a = FluentArgs::new();
        a.set("teams", names.join(comma(lang)));
        t(lang, "ln-also-in", Some(&a))
    });
    sentences(std::iter::once(studies).chain(teams))
}

/// Words with items in them, each its count behind it: as text for a file or a search, or on
/// a page, where an item opens. Each list has a mark in the words, by its place.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    words: String,
    lists: Vec<Vec<Count>>,
}

const MARK: u32 = 0xE000;

fn marked(c: char) -> Option<usize> {
    (c as u32)
        .checked_sub(MARK)
        .filter(|n| *n < 16)
        .map(|n| n as usize)
}

impl Said {
    /// Keeps a list; answers what stands for it in the words.
    fn list(&mut self, items: Vec<Count>) -> String {
        self.lists.push(items);
        char::from_u32(MARK + self.lists.len() as u32 - 1).map_or(String::new(), String::from)
    }

    fn of(&self, c: char) -> Option<&Vec<Count>> {
        self.lists.get(marked(c)?)
    }

    pub fn text(&self, lang: Lang) -> String {
        let mut s = String::new();
        for c in self.words.chars() {
            match self.of(c) {
                Some(l) => s += &counts(lang, l.iter().map(|i| (i.name.as_str(), i.n))),
                None => s.push(c),
            }
        }
        s
    }

    pub fn view(&self, lang: Lang, on_item: Option<Callback<String>>) -> AnyView {
        let mut parts = Vec::new();
        let mut words = String::new();
        for c in self.words.chars() {
            if let Some(l) = self.of(c) {
                parts.push(std::mem::take(&mut words).into_any());
                parts.push(items_view(lang, l, on_item));
            } else {
                words.push(c);
            }
        }
        parts.push(words.into_any());
        parts.into_any()
    }
}

/// "Arduino Uno 2, Motors with wheels 4" on a page: each opens its item.
pub fn items_view(lang: Lang, items: &[Count], on_item: Option<Callback<String>>) -> AnyView {
    let last = items.len().saturating_sub(1);
    let one = |(at, i): (usize, &Count)| {
        let name = item_name(i.name.clone(), &i.item, on_item.filter(|_| !i.removed));
        let after = if at < last { comma(lang) } else { "" };
        view! { {name}{format!(" {}{after}", i.n)} }
    };
    items.iter().enumerate().map(one).collect_view().into_any()
}

/// What is out, the same way.
pub fn out_view(lang: Lang, items: &[Out], on_item: Option<Callback<String>>) -> AnyView {
    let count = |i: &Out| Count {
        item: i.item.clone(),
        name: i.name.clone(),
        n: i.n,
        ..Default::default()
    };
    items_view(lang, &items.iter().map(count).collect::<Vec<_>>(), on_item)
}

/// An item's name, a link to its page; only the name when it has none to open.
pub fn item_name(name: String, item: &str, on_item: Option<Callback<String>>) -> AnyView {
    let Some(go) = on_item.filter(|_| !item.is_empty()) else {
        return view! { <bdi>{name}</bdi> }.into_any();
    };
    let href = crate::addresses::Place::Item(item.to_string()).path();
    let item = item.to_string();
    let open = move |ev: leptos::ev::MouseEvent| {
        // Another tab, when it is asked for.
        if ev.ctrl_key() || ev.meta_key() || ev.shift_key() {
            return;
        }
        ev.prevent_default();
        go.run(item.clone());
    };
    view! { <bdi><a class="ln-item-link" href=href on:click=open>{name}</a></bdi> }.into_any()
}

/// "Lent Arduino Uno 2", "Took back Arduino Uno 1. One header pin bent", "Wrote off LCD 1,
/// cracked".
pub fn moved(lang: Lang, m: &Moved, today: &str) -> Said {
    let mut said = Said::default();
    let mut a = FluentArgs::new();
    a.set("items", inside(lang, said.list(m.items.clone())));
    let key = match m.kind {
        Move::Lent => "ln-moved-lent",
        Move::Back => "ln-moved-back",
        Move::Pardoned => "ln-moved-pardoned",
        Move::WrittenOff => "ln-moved-written-off",
        Move::Corrected => {
            let of = m.of.as_deref().unwrap_or_default();
            a.set("day", day(lang, of, today));
            "ln-moved-corrected"
        }
    };
    let what = t(lang, key, Some(&a));
    said.words = match m.note.as_deref() {
        Some(n) if m.kind == Move::WrittenOff => {
            format!("{what}{}{}", comma(lang), own(&small(n)))
        }
        n => sentences(std::iter::once(what).chain(n.map(own))),
    };
    said
}

/// Said on inside a sentence: "Burned" becomes "burned", "LCD" stays.
pub fn small(s: &str) -> String {
    let s = s.trim().trim_end_matches('.');
    let mut c = s.chars();
    match (c.next(), c.next()) {
        (Some(a), Some(b)) if a.is_uppercase() && b.is_lowercase() => {
            a.to_lowercase().chain(s.chars().skip(1)).collect()
        }
        _ => s.to_string(),
    }
}

/// What someone gave back, each with its line at the end: a whole loan by what it was for, with
/// its days; part of one still open, or one lent for nothing said, by what came back.
pub fn given_back(lang: Lang, b: &Borrower, today: &str) -> Vec<(Said, Said)> {
    let mut told: Vec<&str> = Vec::new();
    let mut rows = Vec::new();
    for m in &b.back {
        let id = m.loan.as_deref().unwrap_or_default();
        if told.contains(&id) {
            continue;
        }
        let whole = b.closed.iter().find(|c| c.id == id);
        if let Some((c, purpose)) = whole.and_then(|c| Some((c, c.purpose.as_deref()?))) {
            told.push(id);
            let all = |kind: Move| {
                let mut sum: Vec<Count> = Vec::new();
                let of = b.back.iter().rev();
                for i in of
                    .filter(|x| x.kind == kind && x.loan.as_deref() == Some(id))
                    .flat_map(|x| &x.items)
                {
                    match sum
                        .iter_mut()
                        .find(|s| (&s.item, &s.name) == (&i.item, &i.name))
                    {
                        Some(s) => s.n += i.n,
                        None => sum.push(i.clone()),
                    }
                }
                sum
            };
            let mut line = Said::default();
            let mut parts = Vec::new();
            let came = all(Move::Back);
            if !came.is_empty() {
                parts.push(line.list(came));
            }
            for (kind, key) in [
                (Move::WrittenOff, "ln-moved-broken"),
                (Move::Pardoned, "ln-moved-pardoned"),
            ] {
                let some = all(kind);
                if !some.is_empty() {
                    let mut a = FluentArgs::new();
                    a.set("items", inside(lang, line.list(some)));
                    parts.push(t(lang, key, Some(&a)));
                }
            }
            let (from, to) = (day(lang, &c.since, today), day(lang, &m.on, today));
            parts.push(if from == to {
                capital(&to)
            } else {
                let mut a = FluentArgs::new();
                a.set("from", from);
                a.set("to", to);
                t(lang, "ln-days", Some(&a))
            });
            line.words = sentences(parts);
            let title = Said {
                words: purpose.to_string(),
                lists: vec![],
            };
            rows.push((title, line));
            continue;
        }
        let mut title = Said::default();
        title.words = title.list(m.items.clone());
        let what = match m.kind {
            Move::Pardoned => Some(t(lang, "ln-pardoned", None)),
            Move::WrittenOff => Some(t(lang, "ln-broken-back", None)),
            _ => None,
        };
        let note = m.note.as_deref().map(own);
        let line = Said {
            words: sentences(
                what.into_iter()
                    .chain(note)
                    .chain([capital(&day(lang, &m.on, today))]),
            ),
            lists: vec![],
        };
        rows.push((title, line));
    }
    rows
}

/// "1 Arduino Uno and 2 IR line tracking".
pub fn list_of(lang: Lang, parts: &[(String, u32)]) -> String {
    let one = |(name, n): &(String, u32)| format!("{n} {}", own(name));
    let Some((last, before)) = parts.split_last() else {
        return String::new();
    };
    if before.is_empty() {
        return one(last);
    }
    let mut a = FluentArgs::new();
    a.set(
        "before",
        before.iter().map(one).collect::<Vec<_>>().join(comma(lang)),
    );
    a.set("last", one(last));
    t(lang, "ln-and", Some(&a))
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::loans::Closed;

    const TODAY: &str = "2026-12-09";

    fn bare(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}', '\u{2066}'], "")
    }
    fn loan() -> Loan {
        Loan {
            since: "2026-11-15".into(),
            back_by: Some("2026-11-30".into()),
            lent_by: Some("Ayoub Bensalem".into()),
            ..Default::default()
        }
    }

    #[test]
    fn arabic_joins_to_and_the_name() {
        assert_eq!(to_whom(Lang::Ar, "فريق Volt"), "لفريق Volt");
        assert_eq!(to_whom(Lang::Ar, "الفريق"), "للفريق");
        assert_eq!(to_whom(Lang::Ar, "Team Volt"), "لـ Team Volt");
        assert_eq!(to_whom(Lang::Fr, "Équipe Volt"), "l’équipe Volt");
        assert_eq!(to_whom(Lang::En, "Team Volt"), "Team Volt");
    }

    #[test]
    fn late_is_said_in_days() {
        let mut l = loan();
        assert_eq!(days_late(&l, TODAY), 9);
        assert_eq!(
            bare(back_by(Lang::En, &l, TODAY).unwrap()),
            "Back by Mon 30 Nov, 9 days late"
        );
        assert_eq!(
            bare(back_by(Lang::Fr, &l, TODAY).unwrap()),
            "Retour avant le lun. 30 nov., 9 jours de retard"
        );
        l.back_by = Some(TODAY.into());
        assert_eq!(days_late(&l, TODAY), 0, "the day itself is not late");
        l.back_by = Some("2026-12-08".into());
        assert_eq!(
            bare(back_by(Lang::En, &l, TODAY).unwrap()),
            "Back by Tue 8 Dec, 1 day late"
        );
        l.back_by = None;
        assert!(back_by(Lang::En, &l, TODAY).is_none());
    }

    #[test]
    fn a_day_says_its_year_only_when_it_could_be_another() {
        assert_eq!(day(Lang::En, "2027-01-23", TODAY), "Sat 23 Jan");
        assert_eq!(day(Lang::En, "2027-12-01", TODAY), "Wed 1 Dec 2027");
        assert_eq!(day(Lang::En, "2025-12-31", "2026-01-02"), "Wed 31 Dec 2025");
        assert_eq!(day(Lang::Fr, "2026-12-01", TODAY), "mar. 1er déc.");
        assert_eq!(day(Lang::Fr, "2026-12-11", TODAY), "ven. 11 déc.");
    }

    #[test]
    fn a_french_day_keeps_one_full_stop() {
        let l = loan();
        let s = sentences([
            since(Lang::Fr, &l, TODAY),
            by(Lang::Fr, "ln-lent-by", &l).unwrap(),
        ]);
        assert_eq!(bare(s), "Depuis le dim. 15 nov. Prêté par Ayoub");
        assert_eq!(sentences(["a".into(), String::new(), "b".into()]), "a. b");
    }

    #[test]
    fn names_fit_their_sentence() {
        assert_eq!(of(Lang::Fr, "Karim Bouzid"), "de Karim Bouzid");
        assert_eq!(of(Lang::Fr, "Ilyes Hamdi"), "d’Ilyes Hamdi");
        assert_eq!(of(Lang::Fr, "Yasmine Kaci"), "de Yasmine Kaci");
        assert_eq!(of(Lang::Fr, "Équipe Volt"), "de l’équipe Volt");
        assert_eq!(of(Lang::En, "Team Volt"), "Team Volt");
        assert_eq!(letters("Karim Bouzid"), "KB");
        assert_eq!(letters("كريم بوزيد"), "ك");
        assert_eq!(small("Burned. "), "burned");
        assert_eq!(small("LCD cracked"), "LCD cracked");
    }

    #[test]
    fn a_whole_loan_given_back_is_one_row() {
        let c = |name: &str, n| Count {
            name: name.into(),
            n,
            ..Default::default()
        };
        let m = |loan: &str, kind, items, on: &str, note: Option<&str>| Moved {
            kind,
            on: on.into(),
            items,
            borrower: None,
            who: None,
            note: note.map(Into::into),
            by: None,
            loan: Some(loan.into()),
            mv: None,
            of: None,
        };
        let b = Borrower {
            closed: vec![Closed {
                id: "a".into(),
                purpose: Some("Line follower".into()),
                since: "2026-11-21".into(),
            }],
            back: vec![
                m(
                    "b",
                    Move::Back,
                    vec![c("Uno", 1)],
                    "2026-11-29",
                    Some("One pin bent"),
                ),
                m("a", Move::Back, vec![c("Sensor", 1)], "2026-11-28", None),
                m(
                    "a",
                    Move::Pardoned,
                    vec![c("Driver", 1)],
                    "2026-11-27",
                    None,
                ),
                m("a", Move::Back, vec![c("Sensor", 1)], "2026-11-26", None),
                m(
                    "a",
                    Move::WrittenOff,
                    vec![c("Sensor", 1)],
                    "2026-11-26",
                    Some("Wire cut"),
                ),
            ],
            ..Default::default()
        };
        let rows = given_back(Lang::En, &b, TODAY);
        let text = |s: Said| bare(s.text(Lang::En));
        let rows: Vec<_> = rows.into_iter().map(|(a, b)| (text(a), text(b))).collect();
        assert_eq!(
            rows,
            [
                ("Uno 1".to_string(), "One pin bent. Sun 29 Nov".to_string()),
                (
                    "Line follower".to_string(),
                    "Sensor 2. Broken: Sensor 1. Pardoned Driver 1. Sat 21 Nov to Sat 28 Nov"
                        .to_string()
                ),
            ]
        );
    }

    #[test]
    fn a_correction_says_which_take_back() {
        let m = Moved {
            kind: Move::Corrected,
            on: TODAY.into(),
            items: vec![Count {
                name: "Ultrasonic sensor".into(),
                n: 1,
                ..Default::default()
            }],
            borrower: None,
            who: None,
            note: None,
            by: None,
            loan: None,
            mv: None,
            of: Some("2026-12-06".into()),
        };
        assert_eq!(
            bare(moved(Lang::En, &m, TODAY).text(Lang::En)),
            "Corrected the take back of Sun 6 Dec. Still out: Ultrasonic sensor 1"
        );
    }

    #[test]
    fn a_list_ends_with_and() {
        let p = |n: &str, c| (n.to_string(), c);
        let l = [p("Arduino Uno", 1), p("motor", 2), p("servo", 3)];
        assert_eq!(bare(list_of(Lang::En, &l[..1])), "1 Arduino Uno");
        assert_eq!(
            bare(list_of(Lang::En, &l)),
            "1 Arduino Uno, 2 motor and 3 servo"
        );
        assert_eq!(bare(list_of(Lang::Ar, &l[..2])), "1 Arduino Uno و2 motor");
    }
}
