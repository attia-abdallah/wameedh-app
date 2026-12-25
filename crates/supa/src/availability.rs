//! Who's free (P7.11, R105, R107): the people to ask about, who is busy at a time, and their
//! busy times over some days. For who sees availability; never why someone is away.

use serde::Deserialize;
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::people::FoundPerson;
use crate::schedule::State;
use crate::timetables::Kind;

/// Everyone with a title in the club, and the titles with who holds them.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Club {
    pub titles: Vec<Holders>,
    pub people: Vec<FoundPerson>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Holders {
    pub id: String,
    pub name: String,
    pub builtin: Option<String>,
    pub people: Vec<String>,
}

/// What someone is at the time asked about.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Then {
    Free,
    Class,
    Away,
    /// No timetable for their group, and they wrote nothing.
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct AtATime {
    pub person: String,
    pub state: Then,
    pub subject: Option<String>,
    pub kind: Option<Kind>,
    pub room: Option<String>,
    /// "18:30".
    pub until: Option<String>,
    /// Their exams on that day: nobody typed their times.
    pub exams: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct BusyTimes {
    /// By day and time.
    pub busy: Vec<Busy>,
    pub unknown: Vec<String>,
    pub exams: Vec<Exams>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Busy {
    pub person: String,
    /// `YYYY-MM-DD`.
    pub day: String,
    pub from: String,
    pub to: String,
    pub state: State,
    pub subject: Option<String>,
    pub kind: Option<Kind>,
    pub room: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Exams {
    pub name: String,
    pub from: String,
    pub to: String,
}

impl Supa {
    pub async fn schedule_people(&self, session: &Session) -> Result<Club, ErrorCode> {
        let v = self.rpc(session, "schedule_people", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// `day` is a date, `from` and `to` "18:00". 500 people at most.
    pub async fn who_is_busy(
        &self,
        session: &Session,
        people: &[String],
        day: &str,
        from: &str,
        to: &str,
    ) -> Result<Vec<AtATime>, ErrorCode> {
        let body = json!({ "people": people, "day": day, "from_time": from, "to_time": to });
        let v = self.rpc(session, "who_is_busy", body).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// From one date to another, five weeks at most. 500 people at most.
    pub async fn busy_times(
        &self,
        session: &Session,
        people: &[String],
        from_day: &str,
        to_day: &str,
    ) -> Result<BusyTimes, ErrorCode> {
        let body = json!({ "people": people, "from_day": from_day, "to_day": to_day });
        let v = self.rpc(session, "busy_times", body).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_answers_read_as_the_database_says_them() {
        let one: Vec<AtATime> = serde_json::from_value(json!([
            { "person": "a", "state": "class", "subject": "Signals", "kind": "lecture", "until": "09:30" },
            { "person": "b", "state": "unknown", "exams": "Exams, semester 1" }]))
        .unwrap();
        assert_eq!((one[0].state, one[1].state), (Then::Class, Then::Unknown));
        let some: BusyTimes = serde_json::from_value(json!({
            "busy": [{ "person": "a", "day": "2026-12-14", "from": "10:00", "to": "11:00", "state": "away" }],
            "unknown": ["b"], "exams": [{ "name": "Exams", "from": "2027-01-09", "to": "2027-01-21" }] }))
        .unwrap();
        assert_eq!(some.busy[0].state, State::Away);
        let club: Club = serde_json::from_value(json!({
            "titles": [{ "id": "t", "name": "Media team", "builtin": "media_team", "people": ["a"] }],
            "people": [{ "id": "a", "name": "Amina" }] }))
        .unwrap();
        assert_eq!(club.titles[0].people, ["a"]);
    }
}
