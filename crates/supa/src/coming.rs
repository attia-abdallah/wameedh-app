//! Who's coming to the next session (P2.12): who can't, the seats that are freed, and the
//! waiting list they go to.

use crate::Supa;
use crate::auth::Session;
use crate::results::{Emails, Message};
use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asked {
    pub id: String,
    pub n: u32,
    pub day: String,
    pub starts: Option<String>,
    /// A reminder of it went out.
    pub reminded: bool,
    /// When the next one goes: "2026-12-07T14:00".
    pub reminds_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CantCome {
    pub application: String,
    pub name: String,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WaitsFor {
    pub application: String,
    pub name: String,
    pub place: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answers {
    pub id: String,
    pub name: String,
    pub today: String,
    pub seats: Option<u32>,
    pub may_edit: bool,
    pub sessions: u32,
    pub accepted: u32,
    /// The next session; none is left without it.
    pub session: Option<Asked>,
    pub coming: u32,
    pub silent: u32,
    pub cant: Vec<CantCome>,
    pub waiting: Vec<WaitsFor>,
}

/// Someone from the waiting list is in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct LetIn {
    /// How many are accepted now, and for how many seats.
    pub accepted: u32,
    pub seats: Option<u32>,
    /// How the workshop's result emails stand, theirs with them.
    pub emails: Emails,
}

impl Supa {
    pub async fn workshop_answers(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Answers, ErrorCode> {
        let v = self
            .rpc(session, "workshop_answers", json!({ "workshop": workshop }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Frees the seat; whether somebody is on the waiting list.
    pub async fn free_seat(
        &self,
        session: &Session,
        workshop: &str,
        application: &str,
    ) -> Result<bool, ErrorCode> {
        let v = self
            .rpc(
                session,
                "free_seat",
                json!({ "workshop": workshop, "application": application }),
            )
            .await?;
        v["waiting"].as_bool().ok_or(ErrorCode::D500)
    }

    /// Accepts someone from the waiting list and tells them right away, with the message the
    /// accepted get.
    pub async fn let_in(
        &self,
        session: &Session,
        workshop: &str,
        application: &str,
        message: &Message,
        lang: &str,
    ) -> Result<LetIn, ErrorCode> {
        let v = self
            .rpc(
                session,
                "let_in",
                json!({ "workshop": workshop, "application": application, "message": message, "lang": lang }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_answers() {
        let a: Answers = serde_json::from_value(json!({
            "id": "w", "name": "E", "today": "2026-12-07", "may_edit": true, "sessions": 4, "accepted": 24,
            "session": { "id": "s", "n": 1, "day": "2026-12-08", "starts": "14:00", "reminded": true },
            "coming": 19, "silent": 3, "cant": [{ "application": "a", "name": "M" }],
            "waiting": [{ "application": "b", "name": "S", "place": 1 }]
        }))
        .unwrap();
        assert_eq!((a.seats, a.cant[0].note.clone()), (None, None));
        assert_eq!(a.waiting[0].place, 1);
        let i: LetIn = serde_json::from_value(json!({
            "accepted": 25, "seats": 24, "emails": { "waiting": 1, "later": 0, "sent": 3, "failed": 0 }
        }))
        .unwrap();
        assert_eq!((i.accepted, i.seats, i.emails.waiting), (25, Some(24), 1));
    }
}
