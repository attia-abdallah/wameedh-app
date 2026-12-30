//! P1.06 My tickets and P1.07 Ticket: `public.my_tickets()`.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TicketSession {
    /// Session 1, 2, 3.
    pub n: u32,
    /// YYYY-MM-DD.
    #[serde(default)]
    pub day: Option<String>,
    /// Its last day, when it runs over several.
    #[serde(default)]
    pub ends_day: Option<String>,
    /// 14:00.
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
    /// 13:56, once checked in at the door.
    #[serde(default)]
    pub checked_in: Option<String>,
}

/// The reader's own group (vision 7.3).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnGroup {
    pub name: String,
    #[serde(default)]
    pub room: Option<String>,
    #[serde(default)]
    pub instructors: Vec<String>,
}

/// The reader's own team; without a name it goes by its number.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnTeam {
    pub n: u32,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub mentor: Option<String>,
}

/// Where the organisers put the reader, once accepted and told.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OwnPlace {
    #[serde(default)]
    pub group: Option<OwnGroup>,
    #[serde(default)]
    pub team: Option<OwnTeam>,
}

/// One workshop the reader was accepted to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ticket {
    pub workshop: String,
    pub name: String,
    #[serde(default)]
    pub place: OwnPlace,
    #[serde(default)]
    pub sessions: Vec<TicketSession>,
    /// How many of its sessions they came to; nothing when none.
    #[serde(default)]
    pub came: Option<u32>,
    /// Their certificate is there.
    #[serde(default)]
    pub certificate: bool,
}

impl TicketSession {
    /// Its last day is before `today` (both YYYY-MM-DD).
    pub fn past(&self, today: &str) -> bool {
        self.ends_day
            .as_deref()
            .or(self.day.as_deref())
            .is_some_and(|d| d < today)
    }
}

impl Ticket {
    pub fn past(&self, today: &str) -> bool {
        !self.sessions.is_empty() && self.sessions.iter().all(|s| s.past(today))
    }
}

/// The sessions still to come, soonest first (a workshop without sessions yet comes last),
/// then the workshops that are over, latest first.
#[allow(clippy::type_complexity)]
pub fn sort_tickets(
    tickets: &[Ticket],
    today: &str,
) -> (Vec<(Ticket, Option<TicketSession>)>, Vec<Ticket>) {
    let mut next = Vec::new();
    let mut over = Vec::new();
    for t in tickets {
        if t.past(today) {
            over.push(t.clone());
        } else if t.sessions.is_empty() {
            next.push((t.clone(), None));
        } else {
            for s in t.sessions.iter().filter(|s| !s.past(today)) {
                next.push((t.clone(), Some(s.clone())));
            }
        }
    }
    next.sort_by_key(|(_, s)| {
        let day = s.as_ref().and_then(|s| s.day.clone());
        (
            day.is_none(),
            day,
            s.as_ref().and_then(|s| s.starts.clone()),
        )
    });
    over.sort_by_key(|t| std::cmp::Reverse(t.sessions.iter().filter_map(|s| s.day.clone()).max()));
    (next, over)
}

impl Supa {
    pub async fn my_tickets(&self, session: &Session) -> Result<Vec<Ticket>, ErrorCode> {
        let v = self.rpc(session, "my_tickets", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn upcoming_and_past() {
        let list: Vec<Ticket> = serde_json::from_value(json!([
            { "workshop": "a", "name": "A", "sessions": [
                { "n": 1, "day": "2026-12-08", "starts": "14:00" },
                { "n": 2, "day": "2026-12-20", "starts": "14:00" }] },
            { "workshop": "b", "name": "B", "sessions": [{ "n": 1, "day": "2026-11-01" }] },
            { "workshop": "c", "name": "C" },
            { "workshop": "d", "name": "D", "sessions": [
                { "n": 1, "day": "2026-12-09", "ends_day": "2026-12-11" }] }
        ]))
        .unwrap();
        let (next, over) = sort_tickets(&list, "2026-12-10");
        let names: Vec<_> = next
            .iter()
            .map(|(t, s)| (t.name.as_str(), s.as_ref().map(|s| s.n)))
            .collect();
        assert_eq!(names, [("D", Some(1)), ("A", Some(2)), ("C", None)]);
        assert_eq!(over.len(), 1);
    }
}
