//! What the app says about a task or ticket (P7.01, P7.03, P7.12): who it is from and to, its
//! last line, its due date, and what happened in it, in the reader's language.

use fluent_bundle::{FluentArgs, FluentValue};
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::FoundPerson;
use wameedh_supa::tasks::{Entry, Row, Status, To, Who};

use crate::i18n::t;
use crate::screens::contacts::{capital, comma};
use crate::screens::people::title_name;

pub fn args<const N: usize>(
    list: [(&'static str, FluentValue<'static>); N],
) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in list {
        a.set(k, v);
    }
    a
}

/// "Yasmine Kaci" is "Yasmine" in a conversation.
pub fn first_name(name: &str) -> String {
    name.split_whitespace().next().unwrap_or(name).to_string()
}

/// The key of a title the app comes with, unless the app admin renamed it.
fn ours(builtin: Option<&str>, name: &str) -> Option<String> {
    let key = builtin?.replace('_', "-");
    let english = t(Lang::En, &format!("title-{key}"), None);
    english.eq_ignore_ascii_case(name.trim()).then_some(key)
}

/// A title as somewhere to send a ticket: the board, not "Board member".
pub fn target_name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    match ours(builtin, name).as_deref() {
        Some("board-member") => t(lang, "tkt-board", None),
        _ => title_name(lang, builtin, name),
    }
}

/// Under the name of someone found: their title in the club (285:32424), or "@amina.bk".
pub fn found_under(lang: Lang, p: &FoundPerson) -> Option<String> {
    match &p.title {
        Some(x) => Some(target_name(lang, p.builtin.as_deref(), x)),
        None => p.username.as_ref().map(|u| format!("\u{2066}@{u}\u{2069}")),
    }
}

/// "to the Media team", "à l’équipe médias": with its article for the titles the app comes
/// with, as written for others and for people.
fn to_one(lang: Lang, to: &To) -> String {
    match ours(to.builtin.as_deref(), &to.name) {
        Some(key) if to.title.is_some() => t(lang, &format!("tkt-to-{key}"), None),
        _ => t(
            lang,
            "tkt-to",
            Some(&args([("name", to.name.clone().into())])),
        ),
    }
}

/// Everyone it is to; none when it is only to who opened it.
pub fn to_phrase(lang: Lang, r: &Row) -> Option<String> {
    if is_note(r) {
        return None;
    }
    let all: Vec<_> = r.to.iter().map(|x| to_one(lang, x)).collect();
    (!all.is_empty()).then(|| all.join(comma(lang)))
}

/// To oneself alone.
pub fn is_note(r: &Row) -> bool {
    r.by.is_some()
        && !r.to.is_empty()
        && r.to
            .iter()
            .all(|x| x.id.is_some() && x.id == r.by.as_ref().map(|b| b.id.clone()))
}

/// Whoever opened it: a person, who wrote the letter, or the app.
pub fn opener(lang: Lang, r: &Row) -> String {
    match (&r.from, &r.by) {
        (Some(name), _) => name.clone(),
        (None, Some(by)) => by.name.clone(),
        (None, None) => t(lang, "app-name", None),
    }
}

/// "You took it", "Abdallah added Rami Ziani": what happened, without its time.
pub fn event(lang: Lang, me: &str, e: &Entry) -> String {
    let mine = e.by.as_ref().is_some_and(|b| b.id == me);
    let who =
        e.by.as_ref()
            .map_or_else(|| t(lang, "tkt-someone", None), |b| first_name(&b.name));
    let key = match (e.kind.as_str(), e.status) {
        ("took", _) => "tkt-took",
        ("left", _) => "tkt-left",
        ("joined", _) => "tkt-joined",
        ("offered", _) => "tkt-offered",
        ("added", _) => "tkt-added",
        ("status", Some(Status::Done)) => "tkt-did",
        ("status", Some(Status::Doing)) => "tkt-started",
        _ => "tkt-reopened",
    };
    let person = e.person.as_ref().map(|p: &Who| {
        if p.id == me {
            t(lang, "tkt-you-object", None)
        } else {
            p.name.clone()
        }
    });
    let mut a = args([("name", who.into())]);
    a.set("person", person.unwrap_or_default());
    let key = if mine {
        format!("{key}-you")
    } else {
        key.to_string()
    };
    t(lang, &key, Some(&a))
}

/// The last thing in it, for a list: "Sofiane: Can we use the robot photo?".
pub fn last_line(lang: Lang, me: &str, r: &Row) -> String {
    let Some(e) = &r.last else {
        if is_note(r) {
            return t(lang, "tkt-note", None);
        }
        if let Some(from) = &r.from {
            let org = r.organisation.clone().filter(|o| !o.trim().is_empty());
            let who = match org {
                Some(o) => format!("{from}{}{o}", comma(lang)),
                None => from.clone(),
            };
            return t(lang, "tkt-letter-line", Some(&args([("name", who.into())])));
        }
        return match &r.by {
            Some(b) if b.id == me => t(lang, "tkt-opened-you", None),
            Some(b) => t(
                lang,
                "tkt-opened",
                Some(&args([("name", first_name(&b.name).into())])),
            ),
            None => t(lang, "tkt-opened-app", None),
        };
    };
    if e.kind != "reply" {
        return format!("{}.", event(lang, me, e));
    }
    let who = match &e.by {
        Some(b) if b.id == me => t(lang, "tkt-you", None),
        Some(b) => first_name(&b.name),
        None => t(lang, "tkt-someone", None),
    };
    let body = e.body.as_deref().unwrap_or_default();
    let said = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let said = match e.files.first() {
        Some(f) if said.is_empty() => f.name.clone(),
        None if said.is_empty() => e.album.as_ref().map(|a| a.name.clone()).unwrap_or(said),
        _ => said,
    };
    t(
        lang,
        "tkt-says",
        Some(&args([("name", who.into()), ("what", said.into())])),
    )
}

/// When something last happened: "09:30" today, "Mon" within the week, then "28 Nov".
pub fn when(lang: Lang, day: &str, time: &str, today: Day) -> String {
    let Some(d) = Day::parse(day) else {
        return String::new();
    };
    match today.days_since(d) {
        i32::MIN..=0 => time.to_string(),
        1..=6 => {
            let short = d.short_with_weekday(lang);
            capital(short.split_whitespace().next().unwrap_or_default())
        }
        _ => {
            let full = d.format(lang);
            if d.year == today.year {
                full.strip_suffix(&format!(" {}", d.year))
                    .unwrap_or(&full)
                    .to_string()
            } else {
                full
            }
        }
    }
}

/// "Sat 12 Dec", with its year when it isn't this one.
pub fn day_said(lang: Lang, day: &str, today: Day) -> String {
    Day::parse(day)
        .map(|d| {
            let s = d.short_with_weekday(lang);
            if d.year == today.year {
                s
            } else {
                format!("{s} {}", d.year)
            }
        })
        .unwrap_or_default()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Due {
    Late,
    ThisWeek,
    NextWeek,
    Later,
}

impl Due {
    pub fn key(self) -> &'static str {
        match self {
            Due::Late => "tkt-late",
            Due::ThisWeek => "tkt-this-week",
            Due::NextWeek => "tkt-next-week",
            Due::Later => "tkt-later",
        }
    }
}

/// The week starts on Saturday. One due today is late once its time has passed.
pub fn due(r: &Row, today: Day, now: &str) -> Option<Due> {
    let d = Day::parse(r.due.as_deref()?)?;
    let ahead = d.days_since(today);
    let passed = r.due_time.as_deref().is_some_and(|t| t < now);
    if ahead < 0 || ahead == 0 && passed {
        return Some(Due::Late);
    }
    // Days left until Friday, the week's last day.
    let left = 6 - since_saturday(today);
    Some(match ahead {
        a if a <= left => Due::ThisWeek,
        a if a <= left + 7 => Due::NextWeek,
        _ => Due::Later,
    })
}

fn since_saturday(d: Day) -> i32 {
    let saturday = Day {
        year: 2026,
        month: 12,
        day: 5,
    };
    d.days_since(saturday).rem_euclid(7)
}

/// The rows with a due date, soonest first in each group.
pub fn by_due(rows: &[Row], today: Day, now: &str) -> Vec<(Due, Vec<Row>)> {
    let mut all: Vec<(Due, &Row)> = rows
        .iter()
        .filter(|r| r.status != Status::Done)
        .filter_map(|r| Some((due(r, today, now)?, r)))
        .collect();
    all.sort_by(|(a, x), (b, y)| {
        (a, &x.due, x.due_time.is_none(), &x.due_time).cmp(&(
            b,
            &y.due,
            y.due_time.is_none(),
            &y.due_time,
        ))
    });
    let mut out: Vec<(Due, Vec<Row>)> = Vec::new();
    for (d, r) in all {
        match out.last_mut() {
            Some((last, rows)) if *last == d => rows.push(r.clone()),
            _ => out.push((d, vec![r.clone()])),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TODAY: Day = Day {
        year: 2026,
        month: 12,
        day: 8,
    };
    fn bare(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }
    fn who(id: &str, name: &str) -> Option<Who> {
        Some(Who {
            id: id.into(),
            name: name.into(),
        })
    }
    fn media() -> To {
        To {
            title: Some("t".into()),
            name: "Media team".into(),
            builtin: Some("media_team".into()),
            ..To::default()
        }
    }

    #[test]
    fn says_who_it_is_to() {
        let mut r = Row {
            by: who("a", "Abdallah Attia"),
            to: vec![media()],
            ..Row::default()
        };
        let said = |l, r: &Row| bare(to_phrase(l, r).unwrap());
        assert_eq!(said(Lang::En, &r), "to the Media team");
        assert_eq!(said(Lang::Fr, &r), "à l’équipe médias");
        assert_eq!(said(Lang::Ar, &r), "إلى فريق الإعلام");
        // Renamed by the app admin.
        r.to[0].name = "Press team".into();
        assert_eq!(said(Lang::Fr, &r), "à Press team");
        r.to[0] = To {
            id: Some("b".into()),
            name: "Ayoub Bensalem".into(),
            ..To::default()
        };
        assert_eq!(said(Lang::En, &r), "to Ayoub Bensalem");
        r.to[0].id = Some("a".into());
        assert!(is_note(&r) && to_phrase(Lang::En, &r).is_none());
    }

    #[test]
    fn every_title_has_its_phrase() {
        for lang in [Lang::En, Lang::Fr, Lang::Ar] {
            for b in [
                "president",
                "vice-president",
                "secretary",
                "head-of-projects",
                "project-head",
                "head-of-media",
                "media-team",
                "head-of-logistics",
                "logistics",
                "external-relations",
                "sponsoring",
                "events",
                "learning",
                "board-member",
                "mentor",
                "teacher",
                "chairman",
                "member",
            ] {
                let key = format!("tkt-to-{b}");
                assert_ne!(t(lang, &key, None), key, "{lang:?}");
            }
            for e in [
                "took", "left", "joined", "offered", "added", "did", "started", "reopened",
            ] {
                for key in [format!("tkt-{e}"), format!("tkt-{e}-you")] {
                    assert_ne!(t(lang, &key, None), key, "{lang:?}");
                }
            }
        }
    }

    #[test]
    fn the_last_line() {
        let mut r = Row {
            by: who("a", "Nour Hamidi"),
            to: vec![media()],
            ..Row::default()
        };
        assert_eq!(bare(last_line(Lang::En, "me", &r)), "Nour opened it.");
        r.last = Some(Entry {
            kind: "reply".into(),
            by: who("me", "Amina Belkacem"),
            body: Some("Sending them\ntonight.".into()),
            ..Entry::default()
        });
        assert_eq!(
            bare(last_line(Lang::En, "me", &r)),
            "You: Sending them tonight."
        );
        r.last = Some(Entry {
            kind: "added".into(),
            by: who("a", "Abdallah Attia"),
            person: who("b", "Rami Ziani"),
            ..Entry::default()
        });
        assert_eq!(
            bare(last_line(Lang::En, "me", &r)),
            "Abdallah added Rami Ziani."
        );
    }

    #[test]
    fn due_by_the_clubs_week() {
        let on = |d: &str| Row {
            id: d.into(),
            due: Some(d.into()),
            ..Row::default()
        };
        let at = |d: &str| due(&on(d), TODAY, "10:00");
        assert_eq!(at("2026-12-07"), Some(Due::Late));
        assert_eq!(at("2026-12-08"), Some(Due::ThisWeek));
        assert_eq!(
            at("2026-12-11"),
            Some(Due::ThisWeek),
            "Friday ends the week"
        );
        assert_eq!(at("2026-12-12"), Some(Due::NextWeek));
        assert_eq!(at("2026-12-19"), Some(Due::Later));
        let mut today = on("2026-12-08");
        today.due_time = Some("09:00".into());
        assert_eq!(due(&today, TODAY, "10:00"), Some(Due::Late));
        let groups = by_due(
            &[
                on("2026-12-12"),
                on("2026-12-10"),
                on("2026-12-09"),
                Row::default(),
            ],
            TODAY,
            "10:00",
        );
        let ids: Vec<Vec<_>> = groups
            .iter()
            .map(|(_, r)| r.iter().map(|r| r.id.as_str()).collect())
            .collect();
        assert_eq!(ids, [vec!["2026-12-09", "2026-12-10"], vec!["2026-12-12"]]);
    }

    #[test]
    fn when_it_moved() {
        let w = |d| when(Lang::En, d, "09:30", TODAY);
        assert_eq!(w("2026-12-08"), "09:30");
        assert_eq!(w("2026-12-07"), "Mon");
        assert_eq!(w("2026-11-28"), "28 Nov");
        assert_eq!(w("2025-11-28"), "28 Nov 2025");
    }
}
