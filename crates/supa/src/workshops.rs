//! Phase 1, creating workshops: P1.22 Workshop management's list (`workshop_management`),
//! P1.11 New workshop (`create_workshop`), P1.12 the editor (`workshop_editor`) and P1.13
//! Basics (`save_workshop_basics`). A name already taken answers D-409.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::profile::{Choice, Words};
use crate::session_content::{Attached, Limits};
use crate::text::Block;

/// The editor's 9 parts, in P1.12's order.
pub const PARTS: [&str; 9] = [
    "basics",
    "artwork",
    "audience",
    "sessions",
    "seats",
    "form",
    "feedback",
    "content",
    "instructors",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Draft {
    pub id: String,
    pub name: String,
    /// The parts not filled yet, as `PARTS` names them.
    #[serde(default)]
    pub missing: Vec<String>,
    /// May send its missing parts as tickets, and delete it.
    #[serde(default)]
    pub can_send: bool,
    /// How many pictures and videos its album has.
    #[serde(default)]
    pub pictures: u32,
}

impl Draft {
    pub fn filled(&self) -> usize {
        PARTS.len() - self.missing.len().min(PARTS.len())
    }
    /// The one part left, when only one is: the row names it (P1.22).
    pub fn last_missing(&self) -> Option<&str> {
        match self.missing.as_slice() {
            [one] => Some(one.as_str()),
            _ => None,
        }
    }
}

/// A published workshop in Workshop management, or in its archive.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct PublishedRow {
    pub id: String,
    pub name: String,
    /// Its last session is over, or it never had a day.
    #[serde(default)]
    pub done: bool,
    /// Its last day.
    #[serde(default)]
    pub last: Option<String>,
    /// Its next session's day and time.
    #[serde(default)]
    pub next: Option<String>,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub applied: u32,
    #[serde(default)]
    pub pictures: u32,
    /// It's over and doesn't show in Workshops, under Past.
    #[serde(default)]
    pub hidden_from_past: bool,
    /// Edits it: may archive it once it's done, or bring it back.
    #[serde(default)]
    pub can_archive: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Management {
    /// Holds the workshops power (edit): New workshop shows.
    #[serde(default)]
    pub can_create: bool,
    #[serde(default)]
    pub drafts: Vec<Draft>,
    /// What comes next first, then what is done.
    #[serde(default)]
    pub published: Vec<PublishedRow>,
    /// Latest first.
    #[serde(default)]
    pub archive: Vec<PublishedRow>,
    /// The missing parts I was sent, latest first.
    #[serde(default)]
    pub tickets: Vec<MyTicket>,
}

/// P1.10: a session of the coming week, for those who work on its workshop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Coming {
    pub workshop: String,
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    /// Its number, when the workshop has several sessions.
    #[serde(default)]
    pub session: Option<u32>,
    pub day: String,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
    /// Applications are open.
    #[serde(default)]
    pub open: bool,
    /// They close tonight.
    #[serde(default)]
    pub tonight: bool,
    #[serde(default)]
    pub applied: u32,
    #[serde(default)]
    pub accepted: u32,
}

/// P1.10 Manage: the coming week, then the drafts and tickets waiting.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct ManageToday {
    /// Algeria's today, as 2026-12-07.
    #[serde(default)]
    pub today: Option<String>,
    #[serde(default)]
    pub coming: Vec<Coming>,
    #[serde(default)]
    pub drafts: Vec<Draft>,
    #[serde(default)]
    pub tickets: Vec<MyTicket>,
}

/// A missing part sent to me (P1.22).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct MyTicket {
    pub workshop: String,
    pub name: String,
    pub part: String,
    /// Who asked.
    #[serde(default)]
    pub by: Option<String>,
    pub at: String,
    /// The workshop's first day.
    #[serde(default)]
    pub starts: Option<String>,
}

/// Someone who can fill a part, with their first title.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Filler {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct TicketSent {
    pub id: String,
    pub name: String,
    pub at: String,
}

/// A missing part of a workshop: who can fill it and who has its ticket (P1.12).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PartTicket {
    pub part: String,
    #[serde(default)]
    pub people: Vec<Filler>,
    #[serde(default)]
    pub sent: Vec<TicketSent>,
}

/// One session, as the editor lists it; saved back as it is (a new one has no id).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkshopSession {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
    /// As 2026-12-07.
    #[serde(default)]
    pub day: Option<String>,
    /// The last day, when the session lasts several (17 Dec); its end time is on that day.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends_day: Option<String>,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub ends: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
    #[serde(default)]
    pub prepare: Option<String>,
    /// Its text and what is attached; left out when saving, they stay as they are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body: Option<Vec<Block>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<Attached>>,
}

/// Who has a room then (P1.15 "A103 is taken on Sun 13 Dec from 14:00 to 16:00 by …").
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct RoomClash {
    pub name: String,
    /// The group that has it, when the workshop has groups.
    #[serde(default)]
    pub group: Option<String>,
    pub starts: String,
    pub ends: String,
}

/// A group's own version of one session (P1.17, rare): another day, time or room. What
/// it leaves empty stays the session's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupTime {
    pub session: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub starts: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ends: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
}

/// One group of a workshop (P1.17): its own room, a private seat limit, and rarely its
/// own times; saved back as it is (a new one has no id).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkshopGroup {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seats: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    #[serde(default)]
    pub times: Vec<GroupTime>,
    /// How many people are in it, and the group that takes them if it is deleted.
    #[serde(default, skip_serializing)]
    pub people: u32,
    #[serde(default, skip_serializing)]
    pub goes_to: Option<String>,
}

impl WorkshopGroup {
    /// The group's own version of a session, if it has one.
    pub fn time(&self, session: &str) -> Option<&GroupTime> {
        self.times.iter().find(|t| t.session == session)
    }
}

/// One question of a workshop's application form (P1.19, P1.20), saved back as it is (a
/// new one has no id).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FormQuestion {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub id: String,
    /// short, paragraph, number, phone, email, choice, checkboxes, dropdown, yes_no,
    /// scale, choice_grid, checkbox_grid, date, time, file, or picture (R136: shown
    /// between questions, nothing to answer).
    pub kind: String,
    /// The question in English, French and Arabic (abdallah, 16 Dec); a picture has none.
    #[serde(default)]
    pub label: Words,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub help: Option<Words>,
    #[serde(default)]
    pub required: bool,
    /// The auto-flag rule (vision 7.6): this answer sends the application to the bottom
    /// of the list with a quiet marker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flag: Option<Flag>,
    #[serde(default)]
    pub settings: QuestionSettings,
    /// How many applications answered it (P1.25), for the delete question.
    #[serde(default, skip_serializing)]
    pub answered: u32,
}

impl FormQuestion {
    /// Some of its words are only in English: the builder's note (Figma 818:203).
    pub fn missing_language(&self) -> bool {
        let s = &self.settings;
        let words = std::iter::once(&self.label)
            .filter(|_| self.kind != "picture")
            .chain(self.help.iter())
            .chain(s.choices.iter().map(|c| &c.words))
            .chain(s.low.iter())
            .chain(s.high.iter())
            .chain(s.rows.iter())
            .chain(s.columns.iter())
            .chain(s.caption.iter());
        words
            .filter(|w| !w.en.trim().is_empty())
            .any(|w| !w.in_all())
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flag {
    /// A choice's value, or `yes` / `no`.
    pub answer: String,
}

/// What a question's type needs; empty parts aren't stored.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuestionSettings {
    /// Choices, checkboxes, dropdown: each keeps its value when its words change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<Choice>,
    /// Linear scale: from, to, and the words at each end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub low: Option<Words>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub high: Option<Words>,
    /// Grids.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rows: Vec<Words>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub columns: Vec<Words>,
    /// File: formats (pdf, image, doc, sheet, slides, zip, video, audio), the largest
    /// size in MB, how many files.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub formats: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size_mb: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<u32>,
    /// Paragraph: flag answers that look machine-written (R25), a hint for reviewers.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub machine: bool,
    /// Picture: its id among the form's pictures, and its caption.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub picture: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<Words>,
}

/// One workshop's parts for the editor (P1.12).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Editor {
    pub id: String,
    pub name: String,
    /// Its picture's id (P1.13), when it has one.
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub audience: Option<crate::audience::AudienceRule>,
    #[serde(default)]
    pub default_room: Option<String>,
    #[serde(default)]
    pub seats: Option<u32>,
    #[serde(default)]
    pub seats_public: bool,
    /// "date", "seats", "before_first", "by_hand" or "last" (the last session starts).
    #[serde(default)]
    pub closes: Option<String>,
    /// As 2026-12-07T23:59, Algeria's time.
    #[serde(default)]
    pub closes_at: Option<String>,
    #[serde(default)]
    pub closes_hours: Option<u32>,
    #[serde(default)]
    pub published: bool,
    /// How many applied, and how many pictures and videos its album has.
    #[serde(default)]
    pub applied: u32,
    #[serde(default)]
    pub pictures: u32,
    /// Published, its last session is over; archived; hidden from Past.
    #[serde(default)]
    pub done: bool,
    #[serde(default)]
    pub archived: bool,
    #[serde(default)]
    pub hidden_from_past: bool,
    /// May change the parts (the workshops power, edit, or its creator).
    #[serde(default)]
    pub can_edit: bool,
    /// The parts I may change; a ticket gives its own (23 Dec).
    #[serde(default)]
    pub edits: Vec<String>,
    /// How many people were accepted and know it: who gets a note when something goes.
    #[serde(default)]
    pub told: u32,
    #[serde(default)]
    pub sessions: Vec<WorkshopSession>,
    /// How big a session's pictures and videos may be.
    #[serde(default)]
    pub limits: Limits,
    #[serde(default)]
    pub groups: Vec<WorkshopGroup>,
    /// P1.19: one-tap apply, or the form's questions in order.
    #[serde(default)]
    pub no_questions: bool,
    #[serde(default)]
    pub questions: Vec<FormQuestion>,
    /// P4.11: what is asked before its certificates open.
    #[serde(default)]
    pub feedback: crate::feedback::Setup,
    /// Which of the parts the database checks are filled.
    #[serde(default)]
    pub filled: HashMap<String, bool>,
}

impl Editor {
    /// May change this part: the whole workshop, or this part's ticket.
    pub fn may_edit(&self, part: &str) -> bool {
        self.can_edit || self.edits.iter().any(|p| p == part)
    }
    /// A part is filled when the database says so. Feedback always is: off is an answer.
    pub fn is_filled(&self, part: &str) -> bool {
        self.filled.get(part).copied().unwrap_or(part == "feedback")
    }
    pub fn filled_count(&self) -> usize {
        PARTS.iter().filter(|p| self.is_filled(p)).count()
    }
}

/// P1.01: one session in the week.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct WeekItem {
    pub workshop: String,
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    /// Its number, when the workshop has several sessions.
    #[serde(default)]
    pub session: Option<u32>,
    #[serde(default)]
    pub title: Option<String>,
    /// As 2026-12-08.
    pub day: String,
    /// The last day, when it lasts several: drawn as one bar across them.
    #[serde(default)]
    pub ends_day: Option<String>,
    /// As 14:00.
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
    /// in (you're in, with applications), open, tonight (closes tonight), members, chosen
    /// (only chosen people apply), closed.
    pub status: String,
}

/// "Next: Tue 8, Embedded Systems at 14:00", after the week.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct WeekNext {
    pub name: String,
    pub day: String,
    #[serde(default)]
    pub starts: Option<String>,
}

/// P1.01: a week of workshops, from its Saturday.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Week {
    pub first: String,
    pub today: String,
    #[serde(default)]
    pub items: Vec<WeekItem>,
    #[serde(default)]
    pub next: Option<WeekNext>,
}

/// P1.01 month: the weeks (from Saturday) that hold the month's days.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Month {
    /// Its first day, as 2026-12-01.
    pub month: String,
    /// The Saturday the grid starts on, and the Friday it ends on.
    pub first: String,
    pub last: String,
    pub today: String,
    #[serde(default)]
    pub items: Vec<WeekItem>,
}

/// P1.02: a workshop the search found.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct FoundWorkshop {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub slug: Option<String>,
    /// Its first and last days, as 2026-12-08.
    #[serde(default)]
    pub first: Option<String>,
    #[serde(default)]
    pub last: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
    #[serde(default)]
    pub past: bool,
    /// The reader's own (applied, waiting, in), or the week's (open, tonight, members,
    /// chosen, closed).
    #[serde(default)]
    pub status: Option<String>,
    /// Over: how many people came, once somebody was checked in.
    #[serde(default)]
    pub came: Option<u32>,
}

/// P1.03: one session as the workshop page lists it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct PageSession {
    pub day: Option<String>,
    #[serde(default)]
    pub ends_day: Option<String>,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
}

/// A condition on a profile question that somebody doesn't meet: what it asks for and what
/// they answered (nothing yet: empty). A choice is its value, its words are in `options`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Missed {
    pub key: String,
    pub label: Words,
    pub op: String,
    pub options: Vec<Choice>,
    pub want: Vec<serde_json::Value>,
    pub mine: Vec<serde_json::Value>,
}

/// P1.03: a published workshop as its audience sees it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct WorkshopPage {
    pub id: String,
    pub name: String,
    /// Its picture's id (P1.13), when it has one.
    #[serde(default)]
    pub picture: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub summary: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
    /// Who teaches it, the lead first (P2.13).
    #[serde(default)]
    pub instructors: Vec<String>,
    /// Only when the organisers show it.
    #[serde(default)]
    pub seats: Option<u32>,
    /// How many of them nobody has yet.
    #[serde(default)]
    pub left: Option<u32>,
    #[serde(default)]
    pub closes: Option<String>,
    /// As 2026-12-07T23:59, Algiers time.
    #[serde(default)]
    pub closes_at: Option<String>,
    #[serde(default)]
    pub closes_hours: Option<u32>,
    /// The day applications closed (by hand, or on their date).
    #[serde(default)]
    pub closed_on: Option<String>,
    #[serde(default)]
    pub first_day: Option<String>,
    #[serde(default)]
    pub last_day: Option<String>,
    pub today: String,
    #[serde(default)]
    pub sessions: Vec<PageSession>,
    /// open, tonight, members, chosen, full (its seats filled), closed, past.
    pub status: String,
    /// Over: how many people came, once somebody was checked in.
    #[serde(default)]
    pub came: Option<u32>,
    /// How many are on the waiting list, when the seats show.
    #[serde(default)]
    pub waiting: Option<u32>,
    /// A set list: how many people the organisers picked (status "set").
    #[serde(default)]
    pub picked: Option<u32>,
    /// The answer of the reader's profile that keeps them from applying (55:2088).
    #[serde(default)]
    pub missed: Option<Missed>,
    /// The reader applied: "sent" or "waiting", and the day.
    #[serde(default)]
    pub applied: Option<String>,
    #[serde(default)]
    pub applied_on: Option<String>,
    /// Its pictures and videos this reader may see; none when there are none.
    #[serde(default)]
    pub pictures: Option<PagePictures>,
    /// The reader takes part or helps to run it: its learning space opens from here.
    #[serde(default)]
    pub learning: Option<Learning>,
}

/// The next task due in the learning space (P3.01); nothing in it when nothing is due.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Learning {
    /// "Task 3": only those for everyone are numbered.
    pub n: Option<u32>,
    pub title: Option<String>,
    pub due: Option<String>,
}

/// The pictures of a workshop on its page: how many, and the newest six.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct PagePictures {
    /// Videos too.
    pub n: u32,
    #[serde(default)]
    pub videos: u32,
    #[serde(default)]
    pub strip: Vec<crate::media::Tile>,
}

/// P1.05: the reader's own application.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct MyApplication {
    /// sent, waiting, accepted, declined, withdrawn.
    pub status: String,
    /// 2026-12-04T21:14, as the others.
    pub sent_at: String,
    /// `2026-12-07`: the organisers decided, and the result isn't sent yet.
    #[serde(default)]
    pub reviewed_on: Option<String>,
    #[serde(default)]
    pub answered_at: Option<String>,
    #[serde(default)]
    pub withdrawn_at: Option<String>,
    /// On the waiting list, from 1.
    #[serde(default)]
    pub place: Option<u32>,
    /// Accepted: their group and team.
    #[serde(default)]
    pub place_in: crate::tickets::OwnPlace,
    /// Their own seat went to someone else, since they couldn't come.
    #[serde(default)]
    pub freed: bool,
    /// Declined, when the organisers show the seats: how many, for how many applications.
    #[serde(default)]
    pub seats: Option<u32>,
    #[serde(default)]
    pub applications: Option<u32>,
    /// Applications are open.
    #[serde(default)]
    pub open: bool,
    #[serde(default)]
    pub closes_on: Option<String>,
}

/// P1.04: how sending went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Sent {
    Sent,
    Waiting,
    /// It closed meanwhile (at 18:00); nothing was sent.
    Closed(String),
}

/// P1.23: what publishing gives back.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Published {
    /// The web address's end: app.wameedh.tech/w/<slug>.
    pub slug: String,
    /// How many accounts can see it now.
    pub see: u32,
}

/// P2.01: a published workshop, for whoever manages something in it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ManagedWorkshop {
    pub id: String,
    pub name: String,
    /// `2026-12-07`, Algeria time.
    pub today: String,
    #[serde(default)]
    pub next: Option<NextSession>,
    /// Its last day.
    #[serde(default)]
    pub last: Option<String>,
    /// None without the power to see them.
    #[serde(default)]
    pub applications: Option<Applied>,
    /// Who came last time; none without the power to see it.
    #[serde(default)]
    pub attendance: Option<Came>,
    /// The person may read its messages and its reminders.
    #[serde(default)]
    pub messages: bool,
    #[serde(default)]
    pub reminders: Option<Reminds>,
    /// The person may see who comes (P2.12).
    #[serde(default)]
    pub answers: bool,
    /// How many groups it has (P2.05), and how many teach it.
    #[serde(default)]
    pub groups: u32,
    #[serde(default)]
    pub instructors: u32,
    /// How many run it (P2.13).
    #[serde(default)]
    pub team: Option<u32>,
    /// The person may read what was done in it (P2.17).
    #[serde(default)]
    pub activity: bool,
    /// The person may edit the workshop.
    #[serde(default)]
    pub edits: bool,
    /// Its tasks (P3.04), for who makes some for everyone.
    #[serde(default)]
    pub tasks: Option<TaskCount>,
    /// The teams the person mentors, and the groups they teach (P3.06).
    #[serde(default)]
    pub my_teams: Vec<crate::learning::TeamWords>,
    #[serde(default)]
    pub my_groups: Vec<MyGroup>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct TaskCount {
    pub all: u32,
    pub to_check: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct MyGroup {
    pub id: String,
    pub name: String,
    pub people: u32,
}

/// The reminders that go by themselves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Reminds {
    pub day: bool,
    pub hour: bool,
}

/// The last session someone was marked in, and how many came.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct Came {
    /// 0: nothing yet.
    pub n: u32,
    pub present: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct NextSession {
    /// The first is 1.
    pub n: u32,
    pub day: String,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
pub struct Applied {
    pub all: u32,
    pub accepted: u32,
    pub waiting: u32,
    /// Decided, and not told yet (P2.19).
    #[serde(default)]
    pub to_send: u32,
}

impl Supa {
    pub async fn workshop_manage(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<ManagedWorkshop, ErrorCode> {
        let v = self
            .rpc(session, "workshop_manage", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.01: the week around `day` (2026-12-08), signed in or as a visitor.
    pub async fn workshops_week(
        &self,
        session: Option<&Session>,
        day: &str,
    ) -> Result<Week, ErrorCode> {
        let v = self
            .rpc_as(session, "workshops_week", json!({ "around": day }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.01: the month around `day`, signed in or as a visitor.
    pub async fn workshops_month(
        &self,
        session: Option<&Session>,
        day: &str,
    ) -> Result<Month, ErrorCode> {
        let v = self
            .rpc_as(session, "workshops_month", json!({ "around": day }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.01: every workshop the reader can see, what comes next first and what is over last.
    pub async fn workshops_all(
        &self,
        session: Option<&Session>,
    ) -> Result<Vec<WorkshopPage>, ErrorCode> {
        let v = self.rpc_as(session, "workshops_all", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.02: the workshops that hold every word; `when` is "", "week", "month" or "past".
    pub async fn search_workshops(
        &self,
        session: Option<&Session>,
        words: &str,
        when: &str,
        open_only: bool,
    ) -> Result<Vec<FoundWorkshop>, ErrorCode> {
        let v = self
            .rpc_as(
                session,
                "search_workshops",
                json!({ "words": words, "moment": when, "open_only": open_only }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.03: the workshop page by its address's end or its id; W-404 when it isn't there
    /// for this reader.
    pub async fn workshop_page(
        &self,
        session: Option<&Session>,
        workshop: &str,
    ) -> Result<WorkshopPage, ErrorCode> {
        let v = self
            .rpc_as(session, "workshop_page", json!({ "workshop": workshop }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.23: publishes the draft, missing parts and all (vision 7: never blocking).
    pub async fn publish_workshop(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<Published, ErrorCode> {
        let v = self
            .rpc(session, "publish_workshop", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.10: Manage's coming week and what waits.
    pub async fn manage_today(&self, session: &Session) -> Result<ManageToday, ErrorCode> {
        let v = self.rpc(session, "manage_today", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn workshop_management(&self, session: &Session) -> Result<Management, ErrorCode> {
        let v = self.rpc(session, "workshop_management", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Creates the draft from its name and gives back its id.
    pub async fn create_workshop(
        &self,
        session: &Session,
        name: &str,
    ) -> Result<String, ErrorCode> {
        let v = self
            .rpc(session, "create_workshop", json!({ "name": name }))
            .await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// P1.04: the questions an applicant answers.
    pub async fn application_form(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<Vec<FormQuestion>, ErrorCode> {
        let v = self
            .rpc(session, "application_form", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v["questions"].clone()).map_err(|_| ErrorCode::D500)
    }

    /// P1.04: sends the answers (by question id), or joins the waiting list.
    pub async fn send_application(
        &self,
        session: &Session,
        id: &str,
        answers: &HashMap<String, serde_json::Value>,
        waiting: bool,
    ) -> Result<Sent, ErrorCode> {
        let v = self
            .rpc(
                session,
                "send_application",
                json!({ "workshop": id, "answers": answers, "waiting": waiting }),
            )
            .await?;
        if let Some(at) = v["closed"].as_str() {
            return Ok(Sent::Closed(at.to_string()));
        }
        match v["status"].as_str() {
            Some("waiting") => Ok(Sent::Waiting),
            Some(_) => Ok(Sent::Sent),
            None => Err(ErrorCode::D500),
        }
    }

    /// P1.05: where the reader's application stands.
    pub async fn my_application(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<MyApplication, ErrorCode> {
        let v = self
            .rpc(session, "my_application", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.05: withdraws it, and says where it stands now.
    pub async fn withdraw_application(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<MyApplication, ErrorCode> {
        let v = self
            .rpc(session, "withdraw_application", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.13: a one-time link to send a workshop's picture to. Errors: F-413, F-415, A-403,
    /// F-502.
    pub async fn workshop_picture_link(
        &self,
        session: &Session,
        workshop: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "workshop_artwork", "workshop": workshop, "mime": mime, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once sent: the server records it, in place of the one before.
    pub async fn finish_workshop_picture(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "workshop_artwork", "drive_id": drive_id }),
        )
        .await
        .map(|_| ())
    }

    pub async fn remove_workshop_picture(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "workshop_artwork_remove", "workshop": workshop }),
        )
        .await
        .map(|_| ())
    }

    /// A workshop's picture as bytes, through the server; a visitor has no session.
    pub async fn workshop_picture(
        &self,
        session: Option<&Session>,
        workshop: &str,
        picture: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        let mut b = self
            .http
            .get(crate::drive::workshop_picture_url(workshop, picture));
        if let Some(s) = session {
            b = b.bearer_auth(&s.access_token);
        }
        let res = b.send().await.map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        Ok(res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec())
    }

    /// P1.20: a one-time link to send the picture of a question to. Errors: F-413, F-415,
    /// A-403, F-502.
    pub async fn question_picture_link(
        &self,
        session: &Session,
        workshop: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "question_picture", "workshop": workshop, "mime": mime, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once sent: its id, for the question's settings.
    pub async fn finish_question_picture(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/complete",
                json!({ "purpose": "question_picture", "drive_id": drive_id }),
            )
            .await?;
        v["picture"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Those of `pictures` no question shows any more go to the Drive's trash.
    pub async fn tidy_question_pictures(
        &self,
        session: &Session,
        workshop: &str,
        pictures: &[String],
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "question_pictures_tidy", "workshop": workshop, "pictures": pictures }),
        )
        .await
        .map(|_| ())
    }

    /// The picture of a question as bytes, through the server.
    pub async fn question_picture(
        &self,
        session: &Session,
        picture: &str,
        still: bool,
    ) -> Result<Vec<u8>, ErrorCode> {
        let res = self
            .http
            .get(crate::drive::question_picture_url(picture, still))
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        Ok(res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec())
    }

    /// P1.04, a file question: a one-time link to send the file to. Errors: F-413, F-415,
    /// A-403 (can't apply), F-502.
    pub async fn application_file_link(
        &self,
        session: &Session,
        question: &str,
        name: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "application_file", "question": question, "name": name,
                    "mime": mime, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once the file is sent: the server records it and gives its id for the answers.
    pub async fn finish_application_file(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/complete",
                json!({ "purpose": "application_file", "drive_id": drive_id }),
            )
            .await?;
        v["file"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Deletes a draft and its parts; a published workshop answers W-404.
    /// P1.12: the missing parts with who can fill them and who was asked.
    pub async fn workshop_tickets(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<Vec<PartTicket>, ErrorCode> {
        let v = self
            .rpc(session, "workshop_tickets", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Sends parts to people; they replace whoever had the part.
    pub async fn send_workshop_tickets(
        &self,
        session: &Session,
        id: &str,
        tickets: &[(String, Vec<String>)],
    ) -> Result<Vec<PartTicket>, ErrorCode> {
        let list: Vec<_> = tickets
            .iter()
            .map(|(part, people)| json!({ "part": part, "people": people }))
            .collect();
        let v = self
            .rpc(
                session,
                "send_workshop_tickets",
                json!({ "workshop": id, "tickets": list }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.12: deletes a workshop, a draft or a posted one, through the server: what
    /// applicants sent goes to the club Drive's trash. Its pictures stay in Media.
    pub async fn delete_workshop(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "workshop_delete", "workshop": id }),
        )
        .await
        .map(|_| ())
    }

    /// Archives a published workshop that is done, or brings it back.
    pub async fn archive_workshop(
        &self,
        session: &Session,
        id: &str,
        archived: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "archive_workshop",
            json!({ "workshop": id, "archived": archived }),
        )
        .await
        .map(|_| ())
    }

    /// Whether a workshop that is over still shows in Workshops, under Past.
    pub async fn show_in_past(
        &self,
        session: &Session,
        id: &str,
        shown: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "show_in_past",
            json!({ "workshop": id, "shown": shown }),
        )
        .await
        .map(|_| ())
    }

    pub async fn workshop_editor(&self, session: &Session, id: &str) -> Result<Editor, ErrorCode> {
        let v = self
            .rpc(session, "workshop_editor", json!({ "workshop": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.13: empty summary or description clear them.
    pub async fn save_workshop_basics(
        &self,
        session: &Session,
        id: &str,
        name: &str,
        summary: &str,
        description: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_workshop_basics",
            json!({ "workshop": id, "name": name, "summary": summary, "description": description }),
        )
        .await
        .map(|_| ())
    }

    /// P1.15: the default room and the sessions in order; a session left out is deleted.
    pub async fn save_workshop_sessions(
        &self,
        session: &Session,
        id: &str,
        default_room: &str,
        sessions: &[WorkshopSession],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_workshop_sessions",
            json!({ "workshop": id, "default_room": default_room, "sessions": sessions }),
        )
        .await
        .map(|_| ())
    }

    /// P1.15, P1.17: who has this room that day at that time, if anyone. `group` is the
    /// group whose session it is, or None for the session itself.
    #[allow(clippy::too_many_arguments)]
    pub async fn room_taken(
        &self,
        session: &Session,
        id: &str,
        group: Option<&str>,
        room: &str,
        day: &str,
        starts: &str,
        ends: &str,
    ) -> Result<Option<RoomClash>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "room_taken",
                json!({ "workshop": id, "grp": group, "room": room, "day": day, "starts": starts, "ends": ends }),
            )
            .await?;
        if v.is_null() {
            return Ok(None);
        }
        serde_json::from_value(v)
            .map(Some)
            .map_err(|_| ErrorCode::D500)
    }

    /// P1.17: the groups in order, each with its own times; a group left out is deleted.
    pub async fn save_workshop_groups(
        &self,
        session: &Session,
        id: &str,
        groups: &[WorkshopGroup],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_workshop_groups",
            json!({ "workshop": id, "groups": groups }),
        )
        .await
        .map(|_| ())
    }

    /// P1.18: the seats and when applications close. `closes_at` is Algeria's time, as
    /// 2026-12-07T23:59 (UTC+1 all year).
    #[allow(clippy::too_many_arguments)]
    pub async fn save_workshop_seats(
        &self,
        session: &Session,
        id: &str,
        seats: u32,
        seats_public: bool,
        closes: &str,
        closes_at: Option<&str>,
        closes_hours: Option<u32>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_workshop_seats",
            json!({
                "workshop": id,
                "seats": seats,
                "seats_public": seats_public,
                "closes": closes,
                "closes_at": closes_at.map(|t| format!("{t}:00+01:00")),
                "closes_hours": closes_hours,
            }),
        )
        .await
        .map(|_| ())
    }

    /// P1.19: the whole application form.
    pub async fn save_workshop_form(
        &self,
        session: &Session,
        id: &str,
        no_questions: bool,
        questions: &[FormQuestion],
    ) -> Result<Vec<String>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "save_workshop_form",
                json!({ "workshop": id, "no_questions": no_questions, "questions": questions }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.15: the rooms already used, for the Room box.
    pub async fn known_rooms(&self, session: &Session) -> Result<Vec<String>, ErrorCode> {
        let v = self.rpc(session, "known_rooms", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P1.14: who can see the workshop and who can apply (a P0.43 rule).
    pub async fn save_workshop_audience(
        &self,
        session: &Session,
        id: &str,
        rule: &crate::audience::AudienceRule,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_workshop_audience",
            json!({ "workshop": id, "rule": rule }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_counts_its_parts_and_names_the_last_one() {
        let m: Management = serde_json::from_value(json!({
            "can_create": true,
            "drafts": [
                { "id": "a", "name": "Python for engineers", "missing": ["artwork"] },
                { "id": "b", "name": "Git and the terminal",
                  "missing": ["basics", "artwork", "audience", "sessions", "seats", "form"] }
            ]
        }))
        .unwrap();
        assert!(m.can_create);
        // Feedback counts as there: a workshop may ask for none.
        assert_eq!(m.drafts[0].filled(), 8);
        assert_eq!(m.drafts[0].last_missing(), Some("artwork"));
        assert_eq!(m.drafts[1].filled(), 3);
        assert_eq!(m.drafts[1].last_missing(), None);
    }

    #[test]
    fn reads_the_editor() {
        let e: Editor = serde_json::from_value(json!({
            "id": "w", "name": "Embedded Systems", "summary": "Program an STM32",
            "default_room": "A103", "seats": 24, "seats_public": false, "closes": "date",
            "closes_at": "2026-12-07T23:59", "published": false, "can_edit": true,
            "sessions": [{ "id": "s1", "day": "2026-12-08", "starts": "14:00", "ends": "16:00" }],
            "groups": [],
            "filled": { "basics": false, "artwork": false, "audience": false, "sessions": true, "seats": true }
        }))
        .unwrap();
        assert_eq!(e.filled_count(), 3);
        assert!(e.is_filled("feedback"), "asking for none is fine");
        assert!(!e.is_filled("form"));
        assert_eq!(e.sessions.len(), 1);
    }
}
