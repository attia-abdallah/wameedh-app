//! Who did nothing for a while and whose titles were taken off (P8.02, P8.03), and how often
//! someone came where they had a place (P8.04).

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// A title, by the name the club gave it; `builtin` is the app's own word for it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Held {
    pub id: String,
    pub name: String,
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inactive {
    pub id: String,
    pub name: String,
    pub titles: Vec<Held>,
    /// The last check-in and the last task done, `2026-05-12`.
    pub checked: Option<String>,
    pub task: Option<String>,
    /// The reader may take their titles off.
    pub may: bool,
}

/// What brought someone back.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Did {
    #[default]
    CheckIn,
    HandedIn,
    TaskDone,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Again {
    pub id: String,
    pub name: String,
    /// What was taken off, and when.
    pub titles: Vec<Held>,
    pub taken: String,
    pub did: Did,
    pub day: String,
    /// The workshop; a club task's title is only for its people.
    pub place: Option<String>,
    pub may: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct InactiveMembers {
    /// 3, 6 (one semester) or 12.
    pub months: u32,
    /// The reader gives and takes titles.
    pub may: bool,
    pub inactive: Vec<Inactive>,
    pub again: Vec<Again>,
}

/// The titles to take off one person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TakeOff {
    pub person: String,
    pub titles: Vec<String>,
}

/// One session they had a place in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Came {
    pub session: String,
    /// The workshop, and which of its sessions.
    pub name: String,
    pub n: u32,
    pub day: String,
    /// "present", "justified", "absent"; none when nobody marked it.
    pub status: Option<String>,
    pub reason: Option<String>,
    /// "18:04".
    pub at: Option<String>,
    /// The reader may correct it.
    pub may: bool,
}

/// This year's counts, and every session, the latest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Attendance {
    pub accepted: u32,
    pub came: u32,
    pub justified: u32,
    pub absent: u32,
    pub late: u32,
    pub events: Vec<Came>,
}

impl Supa {
    pub async fn inactive_members(&self, session: &Session) -> Result<InactiveMembers, ErrorCode> {
        let v = self.rpc(session, "inactive_members", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn set_inactive_after(
        &self,
        session: &Session,
        months: u32,
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "set_inactive_after", json!({ "months": months }))
            .await
            .map(|_| ())
    }

    /// Gives what `undo_inactive_titles` needs.
    pub async fn take_inactive_titles(
        &self,
        session: &Session,
        people: &[TakeOff],
    ) -> Result<String, ErrorCode> {
        let v = self
            .rpc(session, "take_inactive_titles", json!({ "people": people }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn undo_inactive_titles(
        &self,
        session: &Session,
        batch: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "undo_inactive_titles", json!({ "batch": batch }))
            .await
            .map(|_| ())
    }

    pub async fn give_titles_back(
        &self,
        session: &Session,
        person: &str,
        titles: &[String],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "give_titles_back",
            json!({ "person": person, "titles": titles }),
        )
        .await
        .map(|_| ())
    }

    pub async fn person_attendance(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<Attendance, ErrorCode> {
        let v = self
            .rpc(session, "person_attendance", json!({ "person": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_database_leaves_out() {
        let l: InactiveMembers = serde_json::from_value(json!({
            "months": 6, "may": true,
            "inactive": [{ "id": "a", "name": "Anis Ferhat", "titles": [{ "id": "t", "name": "Member", "builtin": "member" }], "may": true }],
            "again": [{ "id": "b", "name": "Selma Hamdi", "titles": [], "taken": "2026-11-01", "did": "handed_in", "day": "2026-12-07", "may": false }]
        }))
        .unwrap();
        assert_eq!(l.inactive[0].checked, None);
        assert_eq!(l.again[0].did, Did::HandedIn);
        assert_eq!(l.again[0].place, None);
    }
}
