//! A note of the Inbox (P2.14) as the database hands it over, and what it says in the
//! reader's language: the same words in Inbox and in the notification on a phone (P2.15).

use std::collections::BTreeMap;
use std::sync::RwLock;

use fluent_bundle::FluentArgs;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::date::Day;
use crate::{Lang, builtin_name, t};

/// One stretch of text with its marks: bold, italic, underline, a link.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Piece {
    pub t: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub b: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub i: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub u: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Note {
    pub id: String,
    /// What it is about: `title_given`, `message`, `result`...
    pub kind: String,
    pub read: bool,
    /// The day and time it came, in Algiers.
    pub day: String,
    pub time: String,
    /// Each kind has its own; a kind this version doesn't know still opens, so it is read
    /// field by field.
    pub data: Value,
}

/// A title given, by its name and, for the app's own, its key.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Given {
    pub name: String,
    pub builtin: Option<String>,
}

impl Note {
    pub fn get<T: DeserializeOwned>(&self, key: &str) -> Option<T> {
        serde_json::from_value(self.data.get(key)?.clone()).ok()
    }

    /// Words, none when empty.
    pub fn text(&self, key: &str) -> Option<String> {
        self.get::<String>(key).filter(|s| !s.trim().is_empty())
    }

    /// What someone wrote, as pieces or as plain text.
    pub fn body(&self) -> Vec<Piece> {
        self.get("body").unwrap_or_else(|| {
            self.text("body")
                .map(|t| Piece {
                    t,
                    ..Piece::default()
                })
                .into_iter()
                .collect()
        })
    }
}

/// Where a note leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Opens {
    Workshop(String),
    /// The reader's own application to it.
    Status(String),
    /// Whether the reader comes to a session (P2.11).
    Answer {
        workshop: String,
        session: String,
    },
    /// One of the reader's own certificates (P4.06).
    Certificate(String),
    /// A task or ticket (P7.03).
    Ticket(String),
    /// A meeting (P7.14).
    Meeting(String),
    /// A project, or the requests to join the reader's (P6.07, P6.08).
    Project(String),
    ProjectRequests,
    /// The project space, and a task of it (P6.19).
    ProjectSpace(String),
    ProjectTask {
        project: String,
        task: String,
    },
    /// The reader's own badges (P8.01).
    Badges,
    /// The pictures and videos the reader is on (P8.10).
    Pictures,
    /// The reader's recap of a year (P8.05).
    Recap(i32),
    /// A part of a draft that is theirs to fill.
    Part {
        workshop: String,
        part: String,
    },
    /// A task of the learning space (P3.02).
    Task {
        workshop: String,
        task: String,
    },
    /// The reader's team there, and its job (P3.03).
    Team {
        workshop: String,
        team: String,
    },
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
struct BadgeWhy {
    kind: String,
    n: u32,
    year: bool,
}

/// A badge the app came with is said in the reader's language, until the club renames it.
pub fn badge_name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    match builtin {
        Some(k @ ("came" | "regular" | "certified" | "helping")) => {
            t(lang, &format!("badge-{k}"), None)
        }
        _ => name.to_string(),
    }
}

/// "10 check-ins this year."
fn badge_why(lang: Lang, w: &BadgeWhy) -> String {
    let kind = match w.kind.as_str() {
        "scan" | "check_in" => "check_in",
        k @ ("certificate" | "helped" | "ticket" | "handed_in") => k,
        _ => return String::new(),
    };
    let mut a = FluentArgs::new();
    a.set("n", w.n.max(1));
    let year = if w.year { "-year" } else { "" };
    t(lang, &format!("badge-why-{kind}{year}"), Some(&a))
}

/// What a note says in the reader's language.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Said {
    pub title: String,
    /// In the list; the title, or who writes and what for a workshop's message.
    pub row: String,
    pub body: Vec<Piece>,
    pub from: Option<String>,
    pub warning: bool,
    pub opens: Option<Opens>,
}

pub fn args<const N: usize>(list: [(&'static str, String); N]) -> FluentArgs<'static> {
    let mut a = FluentArgs::new();
    for (k, v) in list {
        a.set(k, v);
    }
    a
}

/// The words alone, on one line.
pub fn plain(pieces: &[Piece]) -> String {
    let all: String = pieces.iter().map(|p| p.t.as_str()).collect();
    all.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Its first words, whole ones, up to `most` letters.
pub fn short(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_string();
    }
    let cut: String = text.chars().take(most).collect();
    let whole = cut.rsplit_once(' ').map_or(cut.as_str(), |(w, _)| w);
    format!(
        "{}…",
        whole.trim_end_matches(|c: char| c.is_ascii_punctuation() || c == '،')
    )
}

/// "I’ll be there" and "I can’t come", the two answers to a reminder.
pub fn answers(lang: Lang) -> [String; 2] {
    ["rm-coming", "rm-cant"].map(|k| t(lang, k, None))
}

pub fn said(lang: Lang, n: &Note) -> Said {
    let tr = |k: &str| t(lang, k, None);
    let with = |k: &str, a: FluentArgs| t(lang, k, Some(&a));
    let text = |s: String| {
        vec![Piece {
            t: s,
            ..Piece::default()
        }]
    };
    let workshop = n.text("workshop");
    let name = n.text("workshop_name");
    let from = n.text("by_name").or_else(|| n.text("from_name"));
    let day = n
        .text("on_day")
        .and_then(|d| Day::parse(&d))
        .map(|d| d.format_with_weekday(lang));
    let years = |y: i32| format!("{y}/{}", y + 1);
    let year = n.get::<i32>("year").map(years).unwrap_or_default();
    let mut s = Said {
        from,
        warning: n.text("tone").as_deref() == Some("warning"),
        opens: workshop.clone().map(Opens::Workshop),
        ..Said::default()
    };
    match n.kind.as_str() {
        "title_given" => {
            let titles = n
                .get::<Vec<Given>>("titles")
                .unwrap_or_default()
                .iter()
                .map(|g| title_name(lang, g.builtin.as_deref(), &g.name))
                .collect::<Vec<_>>()
                .join(comma(lang));
            s.title = match name {
                Some(w) => with(
                    "inbox-title-in",
                    args([("titles", titles), ("workshop", w)]),
                ),
                None => with("inbox-title", args([("titles", titles)])),
            };
        }
        "powers_given" => {
            s.title = match name {
                Some(w) => with("inbox-powers-in", args([("workshop", w)])),
                None => tr("inbox-powers"),
            };
            s.body = text(tr("inbox-powers-body"));
        }
        "star_given" => {
            let mut a = FluentArgs::new();
            a.set("n", n.get::<u32>("count").unwrap_or(1));
            s.title = with("inbox-stars", a);
            s.body = text(tr("inbox-stars-body"));
        }
        "badge" => {
            let badge = badge_name(
                lang,
                n.text("builtin").as_deref(),
                &n.text("name").unwrap_or_default(),
            );
            s.title = with("inbox-badge", args([("badge", badge)]));
            // What met its rule; one given by hand says what the badge is for.
            s.body = text(
                n.get::<BadgeWhy>("why")
                    .map(|w| badge_why(lang, &w))
                    .or_else(|| n.text("about"))
                    .unwrap_or_default(),
            );
            s.opens = Some(Opens::Badges);
        }
        "tagged" => {
            let of = |key| n.get::<u32>(key).unwrap_or(0);
            let (key, count) = match (of("pictures"), of("videos")) {
                (0 | 1, 0) => ("inbox-tagged", 1),
                (n, 0) => ("inbox-tagged", n),
                (0, n) => ("inbox-tagged-videos", n),
                (a, b) => ("inbox-tagged-both", a + b),
            };
            let mut a = FluentArgs::new();
            a.set("n", count);
            s.title = with(key, a);
            s.body = text(n.text("name").unwrap_or_default());
            s.opens = Some(Opens::Pictures);
        }
        "recap" => {
            let year = n.get::<i32>("year").unwrap_or_default();
            s.title = tr("inbox-recap");
            if year > 0 {
                let years = format!("{year}\u{2013}{}", year + 1);
                s.body = text(with("inbox-recap-body", args([("years", years)])));
                s.opens = Some(Opens::Recap(year));
            }
        }
        "workshop_ticket" => {
            let part = n.text("part").unwrap_or_default();
            s.title = with(
                "inbox-ticket",
                args([("workshop", name.unwrap_or_default())]),
            );
            s.body = text(tr(&format!("wm-missing-{part}")));
            s.opens = workshop.map(|workshop| Opens::Part { workshop, part });
        }
        "certificate" | "certificate_again" => {
            let again = n.kind == "certificate_again";
            let about = args([("workshop", n.text("name").unwrap_or_default())]);
            s.title = with(
                if again {
                    "inbox-certificate-again"
                } else {
                    "inbox-certificate"
                },
                about,
            );
            s.body = text(tr(if again {
                "inbox-certificate-again-body"
            } else {
                "inbox-certificate-body"
            }));
            s.opens = n.text("certificate").map(Opens::Certificate);
        }
        "certificate_withdrawn" => {
            let about = args([("workshop", n.text("name").unwrap_or_default())]);
            s.title = with("inbox-certificate-withdrawn", about);
            s.body = text(tr("inbox-certificate-withdrawn-body"));
        }
        "handover_set" => {
            s.title = match day {
                Some(day) => with("inbox-handover-on", args([("day", day)])),
                None => with("inbox-handover", args([("year", year)])),
            };
            s.body = text(tr("inbox-handover-body"));
        }
        "handover_cancelled" => {
            s.title = tr("inbox-handover-cancelled");
            s.body = text(tr("inbox-handover-cancelled-body"));
        }
        "handover_done" => {
            s.title = with("inbox-handover-done", args([("year", year)]));
            s.body = text(tr("inbox-handover-done-body"));
        }
        "reminder" if n.text("session").is_some() => {
            let what = session_name(lang, n, name);
            s.title = with("inbox-reminder", args([("what", what)]));
            let day = n.text("day").and_then(|d| Day::parse(&d));
            let line = [
                day.map(|d| capital(&d.short_with_weekday(lang))),
                n.text("starts"),
                n.text("room"),
            ];
            let line = line.into_iter().flatten().collect::<Vec<_>>();
            if !line.is_empty() {
                s.body = text(line.join(comma(lang)));
            }
            if let (Some(workshop), Some(session)) = (workshop, n.text("session")) {
                s.opens = Some(Opens::Answer { workshop, session });
            }
        }
        "seat"
            if n.text("what").as_deref() == Some("freed")
                && n.text("title").or(name.clone()).is_some() =>
        {
            let name = n.text("title").or(name).unwrap_or_default();
            s.title = with("inbox-seat-freed", args([("workshop", name)]));
            s.opens = workshop.map(Opens::Status);
        }
        "session_gone" => {
            let what = session_name(lang, n, name);
            s.title = with("inbox-session-gone", args([("what", what)]));
            let day = n.text("day").and_then(|d| Day::parse(&d));
            if let Some(day) = day {
                let at = [Some(day.short_with_weekday(lang)), n.text("starts")];
                let when = at.into_iter().flatten().collect::<Vec<_>>();
                let when = when.join(comma(lang));
                s.body = text(with("inbox-session-was", args([("when", when)])));
            }
        }
        "group_gone" => {
            let name = n.text("title").or(name).unwrap_or_default();
            match n.text("group") {
                Some(group) => {
                    let a = args([("workshop", name), ("group", group)]);
                    s.title = with("inbox-group-moved", a);
                    if let Some(room) = n.text("room") {
                        s.body = text(with("inbox-group-room", args([("room", room)])));
                    }
                }
                None => {
                    s.title = with("inbox-group-none", args([("workshop", name)]));
                    s.body = text(tr("inbox-group-none-body"));
                }
            }
            s.opens = workshop.map(Opens::Status);
        }
        "task" if n.text("title").is_some() => {
            let title = n.text("title").unwrap_or_default();
            let task = match n.get::<u32>("n") {
                Some(k) => with(
                    "inbox-task-n",
                    args([("n", k.to_string()), ("title", title)]),
                ),
                None => title,
            };
            let at = |key| n.text(key).and_then(|at| moment(lang, &at));
            let what = n.text("what").unwrap_or_default();
            s.title = match what.as_str() {
                "job" => with("inbox-team-job", args([("title", task)])),
                "done" => with("inbox-task-done", args([("task", task)])),
                "reopened" => with("inbox-task-reopened", args([("task", task)])),
                _ => with("inbox-task-new", args([("task", task)])),
            };
            s.body = match what.as_str() {
                "done" => n.text("comment"),
                "reopened" => at("until").map(|at| with("inbox-task-until", args([("when", at)]))),
                "new" => at("due").map(|at| with("inbox-task-due", args([("when", at)]))),
                _ => None,
            }
            .map(text)
            .unwrap_or_default();
            s.opens = match (workshop, n.text("task"), n.text("team")) {
                (Some(workshop), _, Some(team)) if what == "job" => {
                    Some(Opens::Team { workshop, team })
                }
                (Some(workshop), Some(task), _) => Some(Opens::Task { workshop, task }),
                (workshop, ..) => workshop.map(Opens::Workshop),
            };
        }
        "ticket" if n.text("title").is_some() && ticket_words(n).is_some() => {
            let title = n.text("title").unwrap_or_default();
            let what = ticket_words(n).unwrap_or_default();
            let who = s.from.clone().unwrap_or_else(|| tr("inbox-tkt-app"));
            s.title = with(what, args([("name", who), ("title", title.clone())]));
            s.body = match n.text("line") {
                Some(l) => text(l),
                // "opened a ticket for you" doesn't say which.
                None if what == "inbox-tkt-new" => text(title),
                None => Vec::new(),
            };
            s.opens = n.text("task").map(Opens::Ticket);
        }
        "meeting" if n.text("title").is_some() && meeting_words(n).is_some() => {
            let title = n.text("title").unwrap_or_default();
            let what = meeting_words(n).unwrap_or_default();
            let who = s.from.clone().unwrap_or_else(|| tr("inbox-tkt-app"));
            s.title = with(what, args([("name", who), ("title", title.clone())]));
            // "Board meeting, Sun 14 Dec, 18:00, Club room".
            let when = n.text("on_day").and_then(|d| Day::parse(&d));
            let line: Vec<String> = [
                (what == "inbox-mee-invited").then_some(title),
                when.map(|d| d.short_with_weekday(lang)),
                n.text("at"),
                n.text("place"),
            ]
            .into_iter()
            .flatten()
            .collect();
            if what != "inbox-mee-added" {
                s.body = text(line.join(comma(lang)));
            }
            s.opens = n
                .text("meeting")
                .filter(|_| what != "inbox-mee-cancelled")
                .map(Opens::Meeting);
        }
        "project" if n.text("name").is_some() && project_words(n).is_some() => {
            let project = n.text("name").unwrap_or_default();
            let what = project_words(n).unwrap_or_default();
            let mut a = args([("project", project.clone())]);
            if let Some(title) = n.text("title") {
                a.set("task", title);
            }
            let many = n.get::<u32>("n").filter(|n| *n > 1);
            a.set(
                "name",
                s.from.clone().unwrap_or_else(|| tr("inbox-tkt-app")),
            );
            s.title = match many.filter(|_| what == "inbox-prj-asked") {
                Some(n) => {
                    a.set("n", n);
                    with("inbox-prj-asked-n", a)
                }
                None => with(what, a),
            };
            s.body = match what {
                "inbox-prj-mentor" => text(tr("inbox-prj-mentor-body")),
                "inbox-prj-refused" => n.body(),
                "inbox-prj-task" => {
                    let due = n.text("due").and_then(|at| moment(lang, &at));
                    let due = due.map(|w| with("inbox-prj-due", args([("when", w)])));
                    text(
                        [Some(project), due]
                            .into_iter()
                            .flatten()
                            .collect::<Vec<_>>()
                            .join(". "),
                    )
                }
                "inbox-prj-handed" => text(project),
                "inbox-prj-validated" | "inbox-prj-reopened" => match n.body() {
                    said if said.is_empty() => text(project),
                    said => said,
                },
                _ => Vec::new(),
            };
            s.opens = match what {
                "inbox-prj-asked" => Some(Opens::ProjectRequests),
                "inbox-prj-gone" | "inbox-prj-off" => None,
                "inbox-prj-task"
                | "inbox-prj-handed"
                | "inbox-prj-validated"
                | "inbox-prj-reopened" => match (n.text("project"), n.text("task")) {
                    (Some(project), Some(task)) => Some(Opens::ProjectTask { project, task }),
                    _ => None,
                },
                "inbox-prj-accepted" | "inbox-prj-added" | "inbox-prj-left"
                | "inbox-prj-mentor" => n.text("project").map(Opens::ProjectSpace),
                _ => n.text("project").map(Opens::Project),
            };
        }
        kind => {
            s.title = n.text("title").or(name).unwrap_or_default();
            s.body = n.body();
            if kind == "result" {
                s.opens = workshop.map(Opens::Status);
            }
            if s.title.is_empty() {
                // What it is about came with a later version.
                s.title = tr("inbox-unknown");
                if s.body.is_empty() {
                    s.body = text(tr("inbox-unknown-body"));
                }
            }
            if kind == "workshop_message"
                && let Some(who) = &s.from
            {
                s.row = with(
                    "inbox-says",
                    args([("name", who.clone()), ("what", short(&plain(&s.body), 90))]),
                );
            }
        }
    }
    if s.row.is_empty() {
        s.row = s.title.clone();
    }
    s
}

/// "Embedded Systems, session 3"; the name alone without a number.
fn session_name(lang: Lang, n: &Note, name: Option<String>) -> String {
    let name = n.text("title").or(name).unwrap_or_default();
    match n.get::<u32>("n") {
        Some(k) => {
            let mut a = FluentArgs::new();
            a.set("name", name);
            a.set("n", k);
            t(lang, "tk-row", Some(&a))
        }
        None => name,
    }
}

/// "Sat 12 Dec, 23:59", from the club's clock ("2026-12-12T23:59").
pub fn moment(lang: Lang, at: &str) -> Option<String> {
    let (day, time) = at.split_once('T').unwrap_or((at, ""));
    let day = Day::parse(day)?.short_with_weekday(lang);
    let time: String = time.chars().take(5).collect();
    Some(if time.is_empty() {
        day
    } else {
        format!("{day}{}{time}", comma(lang))
    })
}

/// What happened to a project, or to somebody's request to join it.
fn project_words(n: &Note) -> Option<&'static str> {
    Some(match n.text("what")?.as_str() {
        "asked" => "inbox-prj-asked",
        "accepted" => "inbox-prj-accepted",
        "refused" => "inbox-prj-refused",
        "mentor" => "inbox-prj-mentor",
        "gone" => "inbox-prj-gone",
        "task" => "inbox-prj-task",
        "handed" => "inbox-prj-handed",
        "validated" => "inbox-prj-validated",
        "reopened" => "inbox-prj-reopened",
        "left" => "inbox-prj-left",
        "off" => "inbox-prj-off",
        "added" => "inbox-prj-added",
        _ => return None,
    })
}

/// What happened to a meeting.
fn meeting_words(n: &Note) -> Option<&'static str> {
    Some(match n.text("what")?.as_str() {
        "invited" => "inbox-mee-invited",
        "moved" => "inbox-mee-moved",
        "added" => "inbox-mee-added",
        "cancelled" => "inbox-mee-cancelled",
        _ => return None,
    })
}

/// What happened to a ticket, as Inbox says it.
fn ticket_words(n: &Note) -> Option<&'static str> {
    Some(match n.text("what")?.as_str() {
        "new" => "inbox-tkt-new",
        "reply" => "inbox-tkt-reply",
        "took" => "inbox-tkt-took",
        "offer" => "inbox-tkt-offer",
        "done" => "inbox-tkt-done",
        "added" => "inbox-tkt-added",
        _ => return None,
    })
}

pub fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// The names the app admin gave titles in French and Arabic, by their English name (unique).
static TITLE_NAMES: RwLock<BTreeMap<String, [Option<String>; 2]>> = RwLock::new(BTreeMap::new());

/// Keeps what the club's titles are called in French and in Arabic.
pub fn keep_title_names(names: BTreeMap<String, [Option<String>; 2]>) {
    if let Ok(mut kept) = TITLE_NAMES.write() {
        *kept = names;
    }
}

/// A title in the reader's language: as the admin wrote it there, else the app's own word for a
/// builtin one, else its English name.
pub fn title_name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    let own = TITLE_NAMES.read().ok().and_then(|kept| {
        let [fr, ar] = kept.get(name)?;
        match lang {
            Lang::Fr => fr.clone(),
            Lang::Ar => ar.clone(),
            Lang::En => None,
        }
    });
    if let Some(own) = own {
        return own;
    }
    builtin_name(|l, key| t(l, key, None), lang, "title", builtin, name)
}

/// A first letter as a line starts with.
pub fn capital(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().chain(c).collect())
        .unwrap_or_default()
}
