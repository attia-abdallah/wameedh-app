//! Timetables (P7.09, vision 6.4): the default week of each level and group, and the
//! university year's calendar. Nothing here says who is in a group.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Timetables {
    /// This person may change all of them.
    pub edit: bool,
    /// Only the timetables they were given are here.
    pub limited: bool,
    /// The Saturday of an odd week: the others are counted from it.
    pub odd_from: String,
    /// Every level and group, in the profile questions' order.
    pub groups: Vec<GroupWeek>,
    /// The first first.
    pub periods: Vec<Period>,
}

/// A level and its group; no group when the level has none.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Group {
    pub level: String,
    pub group: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GroupWeek {
    #[serde(flatten)]
    pub of: Group,
    /// Taken out of the profile questions since.
    pub gone: bool,
    /// This person may change it.
    pub edit: bool,
    /// How many people are in it; none for whoever can't change them all.
    pub people: Option<u32>,
    /// The day it last changed; none while it has no sessions.
    pub changed: Option<String>,
    pub sessions: Vec<Class>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Lecture,
    Tutorial,
    Lab,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Weeks {
    #[default]
    Every,
    Odd,
    Even,
}

/// A session of a default week.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Class {
    /// Empty for a new one.
    pub id: String,
    /// 0 is Saturday, 6 Friday.
    pub day: u8,
    /// "08:00".
    pub from: String,
    pub to: String,
    pub subject: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub room: Option<String>,
    pub weeks: Weeks,
}

/// Someone who may change a group's timetable, or a level's, without the schedules power.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Editor {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    /// They have its whole level.
    pub level: bool,
}

/// A group of a level as it is being saved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupName {
    /// What it is called now; none for a new one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub was: Option<String>,
    pub name: String,
}

/// What a period does to classes.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PeriodKind {
    /// There are none.
    None,
    /// Exams or tests take their place.
    Exams,
    /// They go on.
    #[default]
    Mark,
}

/// A stretch of the university year: holidays, exams, Ramadan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Period {
    pub id: String,
    pub name: String,
    /// `YYYY-MM-DD`, both days in it.
    pub from: String,
    pub to: String,
    pub kind: PeriodKind,
    /// The dates may still move.
    pub about: bool,
    /// Who it is for: everyone, a level, or a group of it.
    pub level: Option<String>,
    pub group: Option<String>,
}

impl Supa {
    /// A-403: without the schedules power.
    pub async fn timetables(&self, session: &Session) -> Result<Timetables, ErrorCode> {
        let v = self.rpc(session, "timetables_book", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Adds a session (without an id) or changes it, and answers its id.
    pub async fn save_class(
        &self,
        session: &Session,
        of: &Group,
        c: &Class,
    ) -> Result<String, ErrorCode> {
        let body = json!({ "level": of.level, "grp": of.group, "session": c });
        let v = self.rpc(session, "save_timetable_session", body).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    pub async fn delete_class(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        let body = json!({ "session": id });
        self.rpc(session, "delete_timetable_session", body)
            .await
            .map(|_| ())
    }

    /// `to` becomes a copy of `from`; without one it is emptied.
    pub async fn copy_timetable(
        &self,
        session: &Session,
        from: Option<&Group>,
        to: &Group,
    ) -> Result<(), ErrorCode> {
        let body = json!({
            "from_level": from.map(|g| &g.level), "from_grp": from.and_then(|g| g.group.as_ref()),
            "to_level": to.level, "to_grp": to.group,
        });
        self.rpc(session, "copy_timetable", body).await.map(|_| ())
    }

    /// Adds a period (without an id) or changes it, and answers its id.
    pub async fn save_period(&self, session: &Session, p: &Period) -> Result<String, ErrorCode> {
        let body = json!({ "period": p });
        let v = self.rpc(session, "save_year_period", body).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    pub async fn delete_period(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        let body = json!({ "period": id });
        self.rpc(session, "delete_year_period", body)
            .await
            .map(|_| ())
    }

    /// The level's groups, whole and in order. One left out goes, with its timetable; when it
    /// has people or sessions, only if it is among `sure`. D-409: a name taken.
    pub async fn save_groups(
        &self,
        session: &Session,
        level: &str,
        groups: &[GroupName],
        sure: &[String],
    ) -> Result<(), ErrorCode> {
        let body = json!({ "level": level, "groups": groups, "sure": sure });
        self.rpc(session, "save_level_groups", body)
            .await
            .map(|_| ())
    }

    /// Who may change it beside those with the power; a level without a group is all of it.
    pub async fn timetable_editors(
        &self,
        session: &Session,
        of: &Group,
    ) -> Result<Vec<Editor>, ErrorCode> {
        let body = json!({ "level": of.level, "grp": of.group });
        let v = self.rpc(session, "timetable_editors_of", body).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// These people, and nobody else, may change it.
    pub async fn set_timetable_editors(
        &self,
        session: &Session,
        of: &Group,
        people: &[String],
    ) -> Result<(), ErrorCode> {
        let body = json!({ "level": of.level, "grp": of.group, "people": people });
        self.rpc(session, "set_timetable_editors", body)
            .await
            .map(|_| ())
    }

    /// This week is an odd one, or an even one.
    pub async fn set_week_odd(&self, session: &Session, odd: bool) -> Result<(), ErrorCode> {
        self.rpc(session, "set_week_odd", json!({ "odd": odd }))
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_book_reads_as_the_database_says_it() {
        let b: Timetables = serde_json::from_value(json!({
            "edit": true, "odd_from": "2026-08-29",
            "groups": [
                { "level": "L3", "group": "2", "changed": "2026-10-04", "sessions": [
                    { "id": "a", "day": 1, "from": "08:00", "to": "09:30", "subject": "Signals",
                      "kind": "tutorial", "room": "A12", "weeks": "odd" }] },
                { "level": "M1", "edit": true, "people": 3 }],
            "periods": [{ "id": "p", "name": "Ramadan", "from": "2027-02-08", "to": "2027-03-09",
                          "kind": "mark", "about": true }]
        }))
        .unwrap();
        assert_eq!(b.groups[0].of.group.as_deref(), Some("2"));
        assert_eq!(b.groups[0].sessions[0].kind, Some(Kind::Tutorial));
        assert_eq!(b.groups[0].sessions[0].weeks, Weeks::Odd);
        assert!(b.groups[1].sessions.is_empty() && b.groups[1].of.group.is_none());
        assert!(b.groups[1].edit && b.groups[1].people == Some(3) && !b.groups[0].edit);
        assert!(b.periods[0].about);
        // A new group says nothing of what it was.
        let new = GroupName {
            was: None,
            name: "3".into(),
        };
        assert_eq!(serde_json::to_value(new).unwrap(), json!({ "name": "3" }));
        // A new one goes without an id the database would take for one.
        let new = serde_json::to_value(Class::default()).unwrap();
        assert_eq!(new["id"], "");
        assert!(new.get("kind").is_none());
    }
}
