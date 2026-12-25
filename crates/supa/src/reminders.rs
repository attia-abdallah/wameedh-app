//! Reminders of a session (P2.10): which go out by themselves, and one now; and the answer
//! of whoever is reminded (P2.11).

use crate::Supa;
use crate::auth::Session;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

/// The next session, and when its reminders still go: "2026-12-07T14:00".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct NextReminder {
    pub session: String,
    pub n: u32,
    pub day: String,
    pub starts: Option<String>,
    pub day_at: Option<String>,
    pub hour_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reminders {
    pub id: String,
    pub name: String,
    pub may_edit: bool,
    pub day: bool,
    pub hour: bool,
    /// How many one sent now reaches.
    pub reaches: u32,
    pub next: Option<NextReminder>,
}

/// What the sheet of a reminder shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyReminder {
    pub session: String,
    pub n: u32,
    pub name: String,
    pub slug: String,
    pub today: String,
    pub day: Option<String>,
    pub starts: Option<String>,
    pub room: Option<String>,
    /// It has started: too late to answer.
    pub over: bool,
    /// The answer given; none yet.
    pub coming: Option<bool>,
    pub note: Option<String>,
}

impl Supa {
    pub async fn workshop_reminders(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Reminders, ErrorCode> {
        let v = self
            .rpc(
                session,
                "workshop_reminders",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn set_reminders(
        &self,
        session: &Session,
        workshop: &str,
        day: bool,
        hour: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_reminders",
            json!({ "workshop": workshop, "day_before": day, "hour_before": hour }),
        )
        .await
        .map(|_| ())
    }

    /// Reminds everyone expected at the next session; how many.
    pub async fn remind_now(&self, session: &Session, workshop: &str) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(session, "remind_now", json!({ "workshop": workshop }))
            .await?;
        v["sent"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or(ErrorCode::D500)
    }

    /// `about` is the workshop's session the reminder was of.
    pub async fn my_reminder(
        &self,
        session: &Session,
        about: &str,
    ) -> Result<MyReminder, ErrorCode> {
        let v = self
            .rpc(session, "my_reminder", json!({ "session": about }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn answer_reminder(
        &self,
        session: &Session,
        about: &str,
        coming: bool,
        note: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "answer_reminder",
            json!({ "session": about, "coming": coming, "note": note }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_reminders() {
        let r: Reminders = serde_json::from_value(json!({
            "id": "w1", "name": "Embedded Systems", "may_edit": true, "day": true, "hour": false, "reaches": 24,
            "next": { "session": "s1", "n": 1, "day": "2026-12-08", "starts": "14:00", "hour_at": "2026-12-08T13:00" }
        }))
        .unwrap();
        let next = r.next.unwrap();
        assert_eq!((next.day_at, next.hour_at.is_some()), (None, true));
        let mine: MyReminder =
            serde_json::from_value(json!({ "session": "s1", "n": 1, "name": "E" })).unwrap();
        assert_eq!(mine.coming, None);
    }
}
