//! Phase 1, creating workshops: P1.22 Workshop management's list (`workshop_management`)
//! and P1.11 New workshop (`create_workshop`). A name already taken answers D-409.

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
}
