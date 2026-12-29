//! What the tasks' pages say of a task, a team and a date (P3.01 to P3.07).

use fluent_bundle::FluentArgs;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::learning::{Named, SessionLine, State, TaskLine, TeamWords};
use wameedh_words::note::comma;
pub use wameedh_words::note::moment as said_at;

use crate::i18n::{Sentences, t};

pub fn say<const N: usize>(lang: Lang, key: &str, pairs: [(&'static str, String); N]) -> String {
    let mut a = FluentArgs::new();
    for (k, v) in pairs {
        a.set(k, v);
    }
    t(lang, key, Some(&a))
}

/// A sentence that counts: "9 hand-ins to check".
pub fn count(lang: Lang, key: &str, n: u32) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, key, Some(&a))
}

pub fn sentences(parts: impl IntoIterator<Item = String>) -> String {
    parts.into_iter().collect::<Vec<_>>().sentences()
}

pub fn listed(lang: Lang, parts: impl IntoIterator<Item = String>) -> String {
    parts.into_iter().collect::<Vec<_>>().join(comma(lang))
}

/// "Sat 12 Dec, 23:59"; nothing when it isn't a date.
pub fn moment(lang: Lang, at: &str) -> String {
    said_at(lang, at).unwrap_or_default()
}

/// "Sat 12 Dec".
pub fn day(lang: Lang, at: &str) -> String {
    moment(lang, at.split('T').next().unwrap_or_default())
}

fn when(lang: Lang, key: &str, at: &str) -> String {
    say(lang, key, [("when", moment(lang, at))])
}

/// "Task 3. Read the TMP102", or the title alone.
pub fn named(lang: Lang, n: Option<u32>, title: &str) -> String {
    match n {
        Some(n) => say(
            lang,
            "ls-task-title",
            [("n", n.to_string()), ("title", title.to_string())],
        ),
        None => title.to_string(),
    }
}

/// "Task 3", or the title when it has no number.
pub fn short(lang: Lang, n: Option<u32>, title: &str) -> String {
    match n {
        Some(n) => say(lang, "ls-task-n", [("n", n.to_string())]),
        None => title.to_string(),
    }
}

/// Its name, or "Team 4".
pub fn team_name(lang: Lang, m: &TeamWords) -> String {
    m.name
        .clone()
        .unwrap_or_else(|| say(lang, "gr-team", [("name", m.n.to_string())]))
}

/// A title inside a sentence: an article loses its capital, a name keeps it.
fn inside(title: &str) -> String {
    let articles = ["The", "A", "An", "Le", "La", "Les", "Un", "Une", "Des"];
    match title.split_once(' ') {
        Some((a, rest)) if articles.contains(&a) => format!("{} {rest}", a.to_lowercase()),
        _ => title.to_string(),
    }
}

/// "Team 4, the alert system".
pub fn team_line(lang: Lang, m: &TeamWords) -> String {
    listed(
        lang,
        [team_name(lang, m)]
            .into_iter()
            .chain(m.job.as_deref().map(inside)),
    )
}

pub fn group_named(lang: Lang, name: &str) -> String {
    say(lang, "gr-group", [("name", name.to_string())])
}

/// "Due Sat 12 Dec, 23:59", "Was due…" once it is over, or that it has no end.
pub fn due(lang: Lang, l: &TaskLine) -> String {
    let until = l.until.as_deref().filter(|_| l.state == State::Reopened);
    match until.or(l.due.as_deref()) {
        Some(at) => {
            let over = matches!(l.state, State::Overdue | State::Closed);
            when(lang, if over { "ls-was-due" } else { "ls-due" }, at)
        }
        None if l.state == State::Closed => t(lang, "ls-closed", None),
        None => t(lang, "ls-no-end", None),
    }
}

/// How it stands, under its title in the trace, and whether it waits for the reader.
/// `runs`: for who runs the workshop, who hands nothing in.
pub fn standing(lang: Lang, l: &TaskLine, runs: bool) -> (String, bool) {
    let tr = |k| t(lang, k, None);
    match l.state {
        State::Done => (tr("ls-done"), false),
        State::Handed => (tr("ls-handed"), false),
        State::Closed => (tr(if runs { "ls-closed" } else { "ls-not-handed" }), false),
        State::Reopened => (tr("ls-reopened-you"), true),
        State::Open | State::Overdue => (due(lang, l), l.due.is_some()),
    }
}

/// The same for somebody else's work: "Handed in Thu 10 Dec, 19:02".
pub fn standing_of(lang: Lang, l: &TaskLine) -> String {
    match l.state {
        State::Done => t(lang, "ls-done", None),
        State::Handed => handed(lang, l.at.as_deref(), l.late),
        State::Reopened => when(
            lang,
            "ls-reopened-until",
            l.until.as_deref().unwrap_or_default(),
        ),
        _ => t(lang, "ls-not-handed", None),
    }
}

/// "Handed in Fri 11 Dec, 21:05", or late.
pub fn handed(lang: Lang, at: Option<&str>, late: bool) -> String {
    match at {
        Some(at) => when(lang, if late { "ls-late-at" } else { "ls-handed-at" }, at),
        None => t(lang, "ls-handed", None),
    }
}

/// "Done, Sat 12 Dec, 10:02".
pub fn done(lang: Lang, at: Option<&str>) -> String {
    match at {
        Some(at) => when(lang, "ls-done-at", at),
        None => t(lang, "ls-done", None),
    }
}

/// "Closed by Lina Kaci, Fri 11 Dec, 18:00".
pub fn closed(lang: Lang, at: Option<&str>, by: Option<&str>) -> String {
    match (at, by) {
        (Some(at), Some(by)) => say(
            lang,
            "ls-closed-by",
            [("name", by.to_string()), ("when", moment(lang, at))],
        ),
        (Some(at), None) => when(lang, "ls-closed-at", at),
        _ => t(lang, "ls-closed", None),
    }
}

/// A session in the trace: "Thu 10 Dec" once it has begun, "Sun 13 Dec, 14:00, Lab B12"
/// before; over its own page, the room always.
pub fn session_when(lang: Lang, s: &SessionLine, page: bool) -> String {
    let short = |d: &Option<String>| {
        d.as_deref()
            .and_then(Day::parse)
            .map(|d| d.short_with_weekday(lang))
    };
    let days = match (short(&s.day), short(&s.ends_day)) {
        (Some(a), Some(b)) if a != b => Some(say(lang, "wh-span", [("from", a), ("to", b)])),
        (a, _) => a,
    };
    let time = s.starts.clone().filter(|_| !s.begun);
    let room = s.room.clone().filter(|_| page || !s.begun);
    listed(lang, [days, time, room].into_iter().flatten())
}

/// Its title, or "Session 2".
pub fn session_name(lang: Lang, s: &SessionLine) -> String {
    s.title
        .clone()
        .unwrap_or_else(|| say(lang, "ls-session-n", [("n", s.n.to_string())]))
}

/// "Amina Belkacem, Sara Meziane and Imane Cherif".
pub fn names(lang: Lang, people: &[Named]) -> String {
    let all: Vec<String> = people.iter().map(|p| p.name.clone()).collect();
    match all.split_last() {
        Some((last, rest)) if !rest.is_empty() => say(
            lang,
            "ls-and",
            [("names", rest.join(comma(lang))), ("last", last.clone())],
        ),
        Some((last, _)) => last.clone(),
        None => String::new(),
    }
}

/// "missed session 2", "missed sessions 2 and 3".
pub fn missed(lang: Lang, all: &[u32]) -> Option<String> {
    let (last, rest) = all.split_last()?;
    Some(if rest.is_empty() {
        say(lang, "ls-missed", [("n", last.to_string())])
    } else {
        let rest: Vec<String> = rest.iter().map(u32::to_string).collect();
        say(
            lang,
            "ls-missed-more",
            [
                ("names", rest.join(comma(lang))),
                ("last", last.to_string()),
            ],
        )
    })
}

/// "3 of 4 tasks, missed session 2"; nothing when there is nothing to say.
pub fn follows(lang: Lang, did: u32, of: u32, not_there: &[u32]) -> String {
    let tasks = (of > 0).then(|| {
        let mut a = FluentArgs::new();
        a.set("n", did.to_string());
        a.set("of", of);
        t(lang, "ls-n-of-tasks", Some(&a))
    });
    listed(lang, tasks.into_iter().chain(missed(lang, not_there)))
}

/// "2 of 3 handed in".
pub fn n_of(lang: Lang, key: &str, n: u32, of: u32) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n.to_string());
    a.set("of", of);
    t(lang, key, Some(&a))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bare(s: &str) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    fn line(state: State) -> TaskLine {
        TaskLine {
            n: Some(3),
            title: "Read the TMP102".into(),
            due: Some("2026-12-12T23:59".into()),
            state,
            ..TaskLine::default()
        }
    }

    #[test]
    fn a_task_says_how_it_stands() {
        let on = |s, runs| {
            let (w, strong) = standing(Lang::En, &line(s), runs);
            (bare(&w), strong)
        };
        assert_eq!(
            on(State::Open, false),
            ("Due Sat 12 Dec, 23:59".into(), true)
        );
        assert_eq!(
            on(State::Overdue, false),
            ("Was due Sat 12 Dec, 23:59".into(), true)
        );
        assert_eq!(on(State::Closed, false), ("Not handed in".into(), false));
        assert_eq!(on(State::Closed, true), ("Closed".into(), false));
        assert_eq!(
            on(State::Reopened, false),
            ("Reopened for you".into(), true)
        );
        assert_eq!(
            bare(&named(Lang::En, Some(3), "Read the TMP102")),
            "Task 3. Read the TMP102"
        );
    }

    #[test]
    fn a_team_and_its_job() {
        let mut m = TeamWords {
            n: 4,
            job: Some("The alert system".into()),
            ..TeamWords::default()
        };
        assert_eq!(bare(&team_line(Lang::En, &m)), "Team 4, the alert system");
        m.name = Some("Volta".into());
        m.job = Some("Arduino robot".into());
        assert_eq!(bare(&team_line(Lang::En, &m)), "Volta, Arduino robot");
    }

    #[test]
    fn what_someone_missed() {
        assert_eq!(bare(&follows(Lang::En, 3, 4, &[])), "3 of 4 tasks");
        assert_eq!(
            bare(&follows(Lang::En, 2, 4, &[2])),
            "2 of 4 tasks, missed session 2"
        );
        assert_eq!(
            bare(&follows(Lang::En, 0, 0, &[1, 2, 3])),
            "missed sessions 1, 2 and 3"
        );
        assert_eq!(follows(Lang::En, 0, 0, &[]), "");
    }

    #[test]
    fn a_session_says_its_time_until_it_begins() {
        let mut s = SessionLine {
            day: Some("2026-12-13".into()),
            starts: Some("14:00".into()),
            room: Some("Lab B12".into()),
            ..SessionLine::default()
        };
        assert_eq!(
            session_when(Lang::En, &s, false),
            "Sun 13 Dec, 14:00, Lab B12"
        );
        s.begun = true;
        assert_eq!(session_when(Lang::En, &s, false), "Sun 13 Dec");
        assert_eq!(session_when(Lang::En, &s, true), "Sun 13 Dec, Lab B12");
    }
}
