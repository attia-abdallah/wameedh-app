//! P0.48 Handover: next year's holder of each board title, handed over on a date
//! (`public.handover`, `choose_handover`, `set_handover`, `cancel_handover`). At 00:00
//! that day the database moves the titles itself (pg_cron).

use serde::Deserialize;
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// Someone on the trace: who holds a title, or who comes next.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct HandoverPerson {
    pub id: String,
    pub full_name: String,
    /// The day their account was closed ("left the club"), as 2027-06-15.
    #[serde(default)]
    pub left_on: Option<String>,
}

/// One board title.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct HandoverTitle {
    pub title: String,
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
    #[serde(default)]
    pub all_powers: bool,
    /// Who holds it now (once done: who held it).
    #[serde(default)]
    pub now: Vec<HandoverPerson>,
    #[serde(default)]
    pub next: Option<HandoverPerson>,
}

impl HandoverTitle {
    /// Chosen: someone comes next and is still in the club.
    pub fn chosen(&self) -> bool {
        self.next.as_ref().is_some_and(|n| n.left_on.is_none())
    }
}

/// This year's handover.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Handover {
    /// The year it happens: 2027 ends 2026–2027.
    pub year: i32,
    /// As 2027-07-01.
    pub on_day: String,
    #[serde(default)]
    pub set: bool,
    #[serde(default)]
    pub done_at: Option<String>,
    #[serde(default)]
    pub titles: Vec<HandoverTitle>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HandoverSet {
    pub on_day: String,
    pub told: u32,
}

impl Supa {
    /// This year's handover. A-403 without the handover power.
    pub async fn handover(&self, session: &Session) -> Result<Handover, ErrorCode> {
        let v = self.rpc(session, "handover", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Next year's holder of one board title, saved at once.
    pub async fn choose_handover(
        &self,
        session: &Session,
        title: &str,
        person: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "choose_handover",
            json!({ "title": title, "person": person }),
        )
        .await
        .map(|_| ())
    }

    /// Hands over on the day; the people concerned get a note.
    pub async fn set_handover(&self, session: &Session) -> Result<HandoverSet, ErrorCode> {
        let v = self.rpc(session, "set_handover", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Not on that day after all; the choices stay.
    pub async fn cancel_handover(&self, session: &Session) -> Result<(), ErrorCode> {
        self.rpc(session, "cancel_handover", json!({}))
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_handover() {
        let h: Handover = serde_json::from_value(json!({
            "year": 2027, "on_day": "2027-07-01", "set": false,
            "titles": [
                { "title": "t1", "name": "President", "builtin": "president", "all_powers": true,
                  "now": [{ "id": "a", "full_name": "Abdallah Attia" }],
                  "next": { "id": "b", "full_name": "Meriem Kaci" } },
                { "title": "t2", "name": "Vice president",
                  "next": { "id": "c", "full_name": "Hana Bouzid", "left_on": "2027-06-15" } },
                { "title": "t3", "name": "Treasurer" }
            ]
        }))
        .unwrap();
        assert!(h.titles[0].chosen());
        assert!(!h.titles[1].chosen());
        assert!(!h.titles[2].chosen());
        assert!(h.titles[2].now.is_empty());
    }
}
