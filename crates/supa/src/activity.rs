//! What was done in a workshop and by whom (P2.17): its part of the audit log.

use crate::Supa;
use crate::auth::Session;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

/// One line: what one person did in one go.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Done {
    pub id: i64,
    pub kind: String,
    /// "2026-12-07 17:40".
    pub at: String,
    /// None: the app did it by itself.
    pub by: Option<String>,
    /// The one person it is about, by name.
    pub person: Option<String>,
    /// How many it is about.
    pub people: Option<u32>,
    /// The session's number.
    pub n: Option<u32>,
    pub day: Option<String>,
    pub starts: Option<String>,
    pub room: Option<String>,
    /// The parts of the workshop that changed: "name", "seats".
    pub parts: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Activity {
    pub id: String,
    pub name: String,
    pub today: String,
    pub entries: Vec<Done>,
    /// Older ones are read from here.
    pub next: Option<String>,
}

impl Supa {
    /// The newest ones, or the ones before `before`.
    pub async fn workshop_activity(
        &self,
        session: &Session,
        workshop: &str,
        before: Option<&str>,
    ) -> Result<Activity, ErrorCode> {
        let v = self
            .rpc(
                session,
                "workshop_activity",
                json!({ "workshop": workshop, "before": before }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}
