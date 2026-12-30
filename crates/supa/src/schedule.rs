//! My schedule (P7.10, R105, R107): someone's week, their group's timetable with what they
//! changed for themselves over it, and who is busy at a time. What a time of one's own is
//! called only ever comes back to its person.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::timetables::{GroupWeek, Kind, PeriodKind};

/// What someone is at a time.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Away,
    Class,
    Free,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ScheduleWeek {
    /// Its Saturday, `YYYY-MM-DD`.
    pub week: String,
    /// None while the person didn't say.
    pub level: Option<String>,
    pub group: Option<String>,
    /// Whoever reads it may change it.
    pub edit: bool,
    /// Their group has a timetable.
    pub known: bool,
    /// What of the university's year is on that week.
    pub periods: Vec<WeekPeriod>,
    /// The days as they are, by day and time.
    pub pieces: Vec<Piece>,
    /// My own sessions at the club that week; never in somebody else's.
    pub club: Vec<ClubSession>,
    /// What the person wrote, whole, to change it.
    pub times: Vec<OwnTime>,
    /// The subjects of their group they don't take.
    pub out: Vec<OutSubject>,
    /// Those they take with another group.
    pub added: Vec<AddedSubject>,
}

/// A session of a workshop they are in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClubSession {
    pub day: u8,
    pub from: String,
    pub to: Option<String>,
    pub name: String,
    pub room: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeekPeriod {
    pub name: String,
    pub kind: PeriodKind,
    pub about: bool,
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OutSubject {
    pub id: String,
    pub subject: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AddedSubject {
    pub id: String,
    pub level: String,
    pub group: Option<String>,
    pub subject: String,
    pub kind: Option<Kind>,
}

/// A subject of a group's timetable: its lecture, tutorial or lab.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Subject {
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
}

/// A stretch of a day: a class, or a time of one's own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Piece {
    /// 0 is Saturday, 6 Friday.
    pub day: u8,
    /// "08:00".
    pub from: String,
    pub to: String,
    pub state: State,
    /// The group it is taken with, when it isn't their own.
    pub level: Option<String>,
    pub group: Option<String>,
    pub subject: Option<String>,
    pub kind: Option<Kind>,
    pub room: Option<String>,
    pub label: Option<String>,
    /// The time of one's own it is from.
    pub own: Option<String>,
    /// That time is there every week.
    pub every: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct OwnTime {
    /// Empty for a new one.
    pub id: String,
    pub day: u8,
    pub from: String,
    pub to: String,
    pub kind: State,
    /// Every week, or only the one it was written in.
    pub every: bool,
    pub label: Option<String>,
}

impl Supa {
    /// The week `day` is in; the reader's own without a `person`.
    /// A-403: someone else's, without the power to see availability.
    pub async fn schedule_week(
        &self,
        session: &Session,
        day: &str,
        person: Option<&str>,
    ) -> Result<ScheduleWeek, ErrorCode> {
        let body = json!({ "day": day, "person": person });
        let v = self.rpc(session, "schedule_week", body).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Writes a time (without an id) or changes it, on the date `day`, and answers its id.
    pub async fn save_own_time(
        &self,
        session: &Session,
        day: &str,
        own: &OwnTime,
    ) -> Result<String, ErrorCode> {
        let entry = sent(day, own);
        let v = self
            .rpc(session, "save_own_time", json!({ "entry": entry }))
            .await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Every group's default week, to take a subject from.
    pub async fn group_subjects(&self, session: &Session) -> Result<Vec<GroupWeek>, ErrorCode> {
        let v = self.rpc(session, "group_subjects", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// A subject of their group leaves their week for good; answers its id, to put it back.
    pub async fn take_out_subject(
        &self,
        session: &Session,
        subject: &str,
    ) -> Result<String, ErrorCode> {
        let body = json!({ "subject": subject });
        let v = self.rpc(session, "take_out_subject", body).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Subjects of another group come into their week.
    pub async fn add_subjects(
        &self,
        session: &Session,
        of: &crate::timetables::Group,
        subjects: &[Subject],
    ) -> Result<(), ErrorCode> {
        let body = json!({ "level": of.level, "grp": of.group, "subjects": subjects });
        self.rpc(session, "add_subjects", body).await.map(|_| ())
    }

    /// One taken out comes back, or one added goes.
    pub async fn undo_own_subject(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "undo_own_subject", json!({ "own": id }))
            .await
            .map(|_| ())
    }

    pub async fn delete_own_time(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "delete_own_time", json!({ "own": id }))
            .await
            .map(|_| ())
    }
}

fn sent(day: &str, own: &OwnTime) -> Value {
    let mut v = serde_json::to_value(own).unwrap_or_default();
    v["day"] = json!(day);
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_week_reads_as_the_database_says_it() {
        let w: ScheduleWeek = serde_json::from_value(json!({
            "week": "2026-12-12", "level": "L3", "group": "2", "edit": true, "known": true,
            "periods": [{ "name": "Exams", "kind": "exams", "about": false, "from": "2027-01-17", "to": "2027-01-28" }],
            "pieces": [
                { "day": 1, "from": "08:00", "to": "09:30", "state": "class", "subject": "Signals", "kind": "lecture" },
                { "day": 3, "from": "15:00", "to": "17:00", "state": "away", "label": "Driving lessons", "own": "a", "every": true }],
            "times": [{ "id": "a", "day": 3, "from": "15:00", "to": "17:00", "kind": "away", "every": true, "label": "Driving lessons" }]
        }))
        .unwrap();
        assert_eq!(w.pieces[0].kind, Some(Kind::Lecture));
        assert_eq!(w.pieces[1].state, State::Away);
        // It goes back with its date, not the number of its day.
        let v = sent("2026-12-15", &w.times[0]);
        assert_eq!(
            (v["day"].as_str(), v["kind"].as_str()),
            (Some("2026-12-15"), Some("away"))
        );
        assert_eq!(v["every"], true);
    }
}
