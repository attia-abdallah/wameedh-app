//! Inbox (P2.14): the notes the app leaves for a person, newest first, and marking one
//! read. Only the person they are for reads them.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;
pub use wameedh_words::note::{Given, Note};

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Inbox {
    /// In all, not only on this page.
    pub unread: u32,
    /// There are notes before the last of these.
    pub older: bool,
    pub notes: Vec<Note>,
}

impl Supa {
    /// The newest 50, or the 50 before the note `before`.
    pub async fn my_inbox(
        &self,
        session: &Session,
        before: Option<&str>,
    ) -> Result<Inbox, ErrorCode> {
        let v = self
            .rpc(session, "my_inbox", json!({ "before": before }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// The bell's count.
    pub async fn inbox_unread(&self, session: &Session) -> Result<u32, ErrorCode> {
        let v = self.rpc(session, "inbox_unread", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Marks it read and answers how many are left unread.
    pub async fn read_note(&self, session: &Session, id: &str) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(session, "read_note", json!({ "note": id }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kind_of_later_doesnt_break_the_list() {
        let i: Inbox = serde_json::from_value(json!({ "unread": 2, "older": false, "notes": [
            { "id": "a", "kind": "message", "read": false, "day": "2026-12-08", "time": "09:12",
              "data": { "title": "Bring a laptop", "body": [{ "t": "With ", "b": true }, { "t": "KiCad" }] } },
            { "id": "b", "kind": "seat_offered", "read": true, "day": "2026-12-07", "time": "18:00",
              "data": { "title": 3, "body": "Plain", "workshop": { "odd": true } } },
            { "id": "c", "kind": "nothing", "data": null }] }))
        .unwrap();
        assert_eq!(i.notes.len(), 3);
        assert_eq!(i.notes[0].body().len(), 2);
        assert_eq!(i.notes[1].text("title"), None);
        assert_eq!(i.notes[1].text("workshop"), None);
        assert_eq!(i.notes[1].body()[0].t, "Plain");
        assert_eq!(i.notes[2].body(), vec![]);
    }
}
