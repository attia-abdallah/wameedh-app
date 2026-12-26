//! Messages to the people of a workshop (P2.09): to the accepted, to who is in, to the
//! accepted who aren't in yet, or to one person.

use crate::Supa;
use crate::auth::Session;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

/// Who a message goes to.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Audience {
    #[default]
    Accepted,
    Present,
    NotYet,
    Person,
    /// The applicants ticked in the applications.
    Picked,
}

impl Audience {
    pub fn key(self) -> &'static str {
        match self {
            Audience::Accepted => "accepted",
            Audience::Present => "present",
            Audience::NotYet => "not_yet",
            Audience::Person => "person",
            Audience::Picked => "picked",
        }
    }
}

/// The session "in" and "not in yet" are about.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    pub id: String,
    pub n: u32,
    pub day: Option<String>,
    pub starts: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Counts {
    pub accepted: u32,
    /// Accepted, and not told yet: no message reaches them.
    pub untold: u32,
    pub present: u32,
    pub not_yet: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Reader {
    pub id: String,
    pub name: String,
    pub status: String,
}

/// One that was sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentMessage {
    pub id: String,
    pub audience: Audience,
    pub body: String,
    pub reached: u32,
    /// "2026-12-07T18:00".
    pub at: String,
    /// The one person it went to.
    pub to: Option<String>,
    pub by: Option<String>,
    pub session: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Messages {
    pub id: String,
    pub name: String,
    pub may_send: bool,
    pub session: Option<About>,
    pub counts: Counts,
    pub people: Vec<Reader>,
    pub sent: Vec<SentMessage>,
}

impl Messages {
    /// How many people a choice of "To" reaches now.
    pub fn reaches(&self, to: Audience) -> u32 {
        match to {
            Audience::Accepted => self.counts.accepted,
            Audience::Present => self.counts.present,
            Audience::NotYet => self.counts.not_yet,
            Audience::Person => 1,
            // The page knows who was ticked.
            Audience::Picked => 0,
        }
    }
}

impl Supa {
    pub async fn workshop_messages(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Messages, ErrorCode> {
        let v = self
            .rpc(
                session,
                "workshop_messages",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Sends it; how many it reached. `about` is the session the page counted for.
    pub async fn send_workshop_message(
        &self,
        session: &Session,
        workshop: &str,
        to: Audience,
        person: Option<&str>,
        about: Option<&str>,
        body: &str,
    ) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(
                session,
                "send_workshop_message",
                json!({ "workshop": workshop, "audience": to.key(), "body": body,
                        "session": about, "person": person }),
            )
            .await?;
        reached(&v)
    }

    /// The same words to the applicants ticked; how many it reached.
    pub async fn message_picked(
        &self,
        session: &Session,
        workshop: &str,
        people: &[String],
        body: &str,
    ) -> Result<u32, ErrorCode> {
        let what = json!({ "workshop": workshop, "people": people, "body": body });
        reached(&self.rpc(session, "message_picked", what).await?)
    }
}

fn reached(v: &serde_json::Value) -> Result<u32, ErrorCode> {
    v["sent"]
        .as_u64()
        .and_then(|n| u32::try_from(n).ok())
        .ok_or(ErrorCode::D500)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_messages() {
        let m: Messages = serde_json::from_value(json!({
            "id": "w1", "name": "Embedded Systems", "may_send": true,
            "session": { "id": "s1", "n": 1, "day": "2026-12-08", "starts": "14:00" },
            "counts": { "accepted": 24, "present": 21, "not_yet": 3 },
            "people": [{ "id": "u1", "name": "Sara Meziane", "status": "accepted" }],
            "sent": [{ "id": "m1", "audience": "not_yet", "body": "Hi", "reached": 3, "at": "2026-12-07T18:00", "session": 1 }]
        }))
        .unwrap();
        assert_eq!(m.reaches(Audience::NotYet), 3);
        assert_eq!(m.reaches(Audience::Person), 1);
        assert_eq!(m.sent[0].audience, Audience::NotYet);
        assert!(serde_json::from_value::<Messages>(json!({ "sent": [] })).is_ok());
    }
}
