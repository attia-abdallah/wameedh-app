//! Official papers (P7.07, vision 13.2): what the club hands to the administration, followed
//! until it is answered, and papers only kept for the next boards.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Papers {
    /// This person may add papers and change them.
    #[serde(default)]
    pub edit: bool,
    /// Edits without viewing: sees only what they added.
    #[serde(default)]
    pub limited: bool,
    /// The latest day first.
    #[serde(default)]
    pub papers: Vec<Paper>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Waiting,
    Accepted,
    Refused,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paper {
    pub id: String,
    pub title: String,
    /// Who it was handed to, as written.
    pub recipient: Option<String>,
    /// The day it was handed in, or kept: `YYYY-MM-DD`.
    pub day: String,
    /// None for a paper that is only kept.
    pub status: Option<Status>,
    /// Who handed it in or kept it, and the title they held then.
    pub by: Option<String>,
    pub title_name: Option<String>,
    pub title_builtin: Option<String>,
    /// The first first.
    pub updates: Vec<Step>,
}

/// Something that happened to a paper: words, a new status, or both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    pub by: Option<String>,
    /// `YYYY-MM-DD`, and the time in Algiers ("10:20").
    pub on: String,
    pub at: String,
    pub status: Option<Status>,
    pub body: Option<String>,
}

impl Supa {
    /// A-403: without the archive power.
    pub async fn papers(&self, session: &Session) -> Result<Papers, ErrorCode> {
        let v = self.rpc(session, "papers_book", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_paper_has_no_status() {
        let p: Papers = serde_json::from_value(json!({
            "edit": true, "limited": false, "papers": [
                { "id": "a", "title": "Guests", "followed": true, "recipient": "The head of security",
                  "day": "2026-12-07", "status": "waiting", "by": "Amina", "title_builtin": "secretary",
                  "updates": [{ "by": "Amina", "on": "2026-12-07", "at": "10:20", "body": "Handed in." }] },
                { "id": "b", "title": "Material", "followed": false, "day": "2026-10-04" }]
        }))
        .unwrap();
        assert_eq!(p.papers[0].status, Some(Status::Waiting));
        assert_eq!(p.papers[0].updates[0].at, "10:20");
        assert_eq!(p.papers[1].status, None);
        assert!(p.papers[1].updates.is_empty());
    }
}
