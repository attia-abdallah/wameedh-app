//! Phase 1, creating workshops: P1.22 Workshop management's list (`workshop_management`),
//! P1.11 New workshop (`create_workshop`), P1.12 the editor (`workshop_editor`) and P1.13
//! Basics (`save_workshop_basics`). A name already taken answers D-409.

use std::collections::HashMap;

use serde::Deserialize;
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// The editor's 8 parts, in P1.12's order.
pub const PARTS: [&str; 8] = [
    "basics",
    "artwork",
    "audience",
    "sessions",
    "seats",
    "form",
    "content",
    "instructors",
];

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Draft {
    pub id: String,
    pub name: String,
    /// The parts not filled yet, as `PARTS` names them.
    #[serde(default)]
    pub missing: Vec<String>,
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

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Management {
    /// Holds the workshops power (edit): New workshop shows.
    #[serde(default)]
    pub can_create: bool,
    #[serde(default)]
    pub drafts: Vec<Draft>,
}

/// One session, as the editor lists it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct WorkshopSession {
    pub id: String,
    #[serde(default)]
    pub title: Option<String>,
    /// As 2026-12-07.
    #[serde(default)]
    pub day: Option<String>,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub ends: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
}

/// One workshop's parts for the editor (P1.12).
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Editor {
    pub id: String,
    pub name: String,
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
    /// "date", "seats", "before_first", "by_hand" or "never".
    #[serde(default)]
    pub closes: Option<String>,
    /// As 2026-12-07T23:59, Algeria's time.
    #[serde(default)]
    pub closes_at: Option<String>,
    #[serde(default)]
    pub closes_hours: Option<u32>,
    #[serde(default)]
    pub published: bool,
    /// May change the parts (the workshops power, edit, or its creator).
    #[serde(default)]
    pub can_edit: bool,
    #[serde(default)]
    pub sessions: Vec<WorkshopSession>,
    /// Which of the parts the database checks are filled.
    #[serde(default)]
    pub filled: HashMap<String, bool>,
}

impl Editor {
    /// A part is filled when the database says so; the application form, session
    /// content and instructors come with their screens and count as missing until then.
    pub fn is_filled(&self, part: &str) -> bool {
        self.filled.get(part).copied().unwrap_or(false)
    }
    pub fn filled_count(&self) -> usize {
        PARTS.iter().filter(|p| self.is_filled(p)).count()
    }
}

impl Supa {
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
        assert_eq!(m.drafts[0].filled(), 7);
        assert_eq!(m.drafts[0].last_missing(), Some("artwork"));
        assert_eq!(m.drafts[1].filled(), 2);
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
        assert_eq!(e.filled_count(), 2);
        assert!(!e.is_filled("form"));
        assert_eq!(e.sessions.len(), 1);
    }
}
