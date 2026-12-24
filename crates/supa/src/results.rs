//! P2.19 Results to send: the decided applicants (`results_to_send`), the messages they
//! read with their result (`save_result_message`), sending (`send_results`), and the queue
//! of emails the server works through (`POST /api/notify-email`, a few at a time).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::applications::Standing;
use crate::auth::Session;
use crate::drive::{code_of, server_url};

/// What someone reads with a result. `{first_name}`, `{full_name}` and `{place}` are filled
/// in for each person when it is sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub subject: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Decided {
    /// The application's id.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub status: Standing,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    /// On the waiting list, the first is 1.
    #[serde(default)]
    pub place: Option<u32>,
    #[serde(default)]
    pub told: bool,
    /// Written with a decline; it follows the group's message.
    #[serde(default)]
    pub message: Option<String>,
    /// Their own message instead of the group's.
    #[serde(default)]
    pub own: Option<Message>,
}

/// How the emails stand. `later` ones wait for the next morning.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Emails {
    pub waiting: u32,
    pub later: u32,
    pub sent: u32,
    pub failed: u32,
}

/// The first session, for the message to the accepted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstSession {
    pub day: String,
    #[serde(default)]
    pub starts: Option<String>,
    #[serde(default)]
    pub room: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Results {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub seats: Option<u32>,
    pub hold: bool,
    #[serde(default)]
    pub may_send: bool,
    #[serde(default)]
    pub applied: u32,
    #[serde(default)]
    pub first: Option<FirstSession>,
    #[serde(default)]
    pub emails: Emails,
    /// The groups' messages somebody changed, by [`Standing::key`].
    #[serde(default)]
    pub messages: HashMap<String, Message>,
    #[serde(default)]
    pub people: Vec<Decided>,
}

impl Results {
    /// Decided and not told yet.
    pub fn pending(&self) -> usize {
        self.people.iter().filter(|p| !p.told).count()
    }
    /// A group as listed: those still to tell, or everyone once all are told.
    pub fn group(&self, of: Standing) -> Vec<&Decided> {
        let all = self.pending() == 0;
        self.people
            .iter()
            .filter(|p| p.status == of && (all || !p.told))
            .collect()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Sent {
    pub sent: u32,
    pub emails: Emails,
}

/// One turn of the queue.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct Turn {
    pub taken: u32,
    pub sent: u32,
}

impl Supa {
    pub async fn results_to_send(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Results, ErrorCode> {
        let v = self
            .rpc(session, "results_to_send", json!({ "workshop": workshop }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn hold_results(
        &self,
        session: &Session,
        workshop: &str,
        hold: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "hold_results",
            json!({ "workshop": workshop, "hold": hold }),
        )
        .await
        .map(|_| ())
    }

    /// A group's message (`to` is its [`Standing::key`]).
    pub async fn save_group_message(
        &self,
        session: &Session,
        workshop: &str,
        to: Standing,
        m: &Message,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_result_message",
            json!({ "workshop": workshop, "outcome": to.key(), "application": null, "subject": m.subject, "body": m.body }),
        )
        .await
        .map(|_| ())
    }

    /// One person's own message; None goes back to the group's.
    pub async fn save_own_message(
        &self,
        session: &Session,
        workshop: &str,
        application: &str,
        m: Option<&Message>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_result_message",
            json!({ "workshop": workshop, "outcome": null, "application": application,
                    "subject": m.map(|m| &m.subject), "body": m.map(|m| &m.body) }),
        )
        .await
        .map(|_| ())
    }

    /// Tells the ones not told yet: all, one group, or the applications named.
    pub async fn send_results(
        &self,
        session: &Session,
        workshop: &str,
        messages: &HashMap<String, Message>,
        only: Option<Standing>,
        applications: Option<&[String]>,
        lang: &str,
    ) -> Result<Sent, ErrorCode> {
        let v = self
            .rpc(
                session,
                "send_results",
                json!({ "workshop": workshop, "messages": messages, "outcome": only.map(Standing::key),
                        "applications": applications, "lang": lang }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// The emails that weren't sent wait to be sent again.
    pub async fn retry_result_emails(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Emails, ErrorCode> {
        let v = self
            .rpc(
                session,
                "retry_result_emails",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// The server sends the next few emails this person left in the queue.
    pub async fn send_queued_emails(&self, session: &Session) -> Result<Turn, ErrorCode> {
        let res = self
            .http
            .post(format!(
                "{}/api/notify-email",
                server_url().trim_end_matches('/')
            ))
            .bearer_auth(&session.access_token)
            .json(&json!({ "queued": true }))
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(code_of(res).await);
        }
        let v: Value = res.json().await.map_err(|_| ErrorCode::D500)?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_is_still_to_tell() {
        let mut r: Results =
            serde_json::from_value(json!({ "id": "w", "name": "Embedded Systems", "hold": true,
            "people": [
                { "id": "a", "name": "Amina", "status": "accepted", "told": true },
                { "id": "b", "name": "Rayan", "status": "accepted", "told": false },
                { "id": "c", "name": "Karim", "status": "waiting", "place": 1, "told": false }] }))
            .unwrap();
        assert_eq!(r.pending(), 2);
        assert_eq!(r.group(Standing::Accepted).len(), 1);
        for p in &mut r.people {
            p.told = true;
        }
        assert_eq!(r.pending(), 0);
        assert_eq!(r.group(Standing::Accepted).len(), 2);
    }
}
