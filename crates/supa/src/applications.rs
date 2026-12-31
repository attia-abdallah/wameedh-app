//! Phase 2, reviewing applications: P2.02 the list (`workshop_applications_list`), P2.03
//! one applicant with the reviewers' notes (`save_application_note`), and P2.04 accept,
//! waiting list, decline (`decide_applications`). Nobody hears of a decision before the
//! results are sent (P2.19).

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::workshops::FormQuestion;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Standing {
    /// Applied, nobody decided yet.
    #[default]
    Sent,
    Waiting,
    Accepted,
    Declined,
}

impl Standing {
    pub fn key(self) -> &'static str {
        match self {
            Standing::Sent => "sent",
            Standing::Waiting => "waiting",
            Standing::Accepted => "accepted",
            Standing::Declined => "declined",
        }
    }
}

/// A reviewer's note about an applicant.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    pub by: String,
    #[serde(default)]
    pub mine: bool,
    pub body: String,
    /// `2026-12-06`.
    pub at: String,
}

/// A session still to come, and whether the applicant is free then.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FreeAt {
    /// `2026-12-08`.
    pub day: String,
    pub starts: String,
    /// `class` or `away`; empty when they are free.
    #[serde(default)]
    pub busy: Option<String>,
    #[serde(default)]
    pub until: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Applicant {
    /// The application's id.
    pub id: String,
    pub person: String,
    pub name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default)]
    pub status: Standing,
    /// An answer met the form's auto-flag rule: at the bottom, with a quiet marker.
    #[serde(default)]
    pub flagged: bool,
    /// What the organisers wrote to them with a decline.
    #[serde(default)]
    pub message: Option<String>,
    /// `2026-12-04T21:14`.
    pub sent_at: String,
    /// The result was sent to them.
    #[serde(default)]
    pub told: bool,
    /// The organiser who added them; empty when they applied themselves.
    #[serde(default)]
    pub added_by: Option<String>,
    /// Added without filling the form in.
    #[serde(default)]
    pub without_form: bool,
    /// Finished workshops they were accepted to, latest first.
    #[serde(default)]
    pub before: Vec<String>,
    /// The same, with whether they came. Empty from a server that doesn't say it yet.
    #[serde(default)]
    pub past: Vec<Past>,
    /// The sessions still to come, for a reviewer who sees when people are free.
    #[serde(default)]
    pub free: Vec<FreeAt>,
    /// The files among the answers: id, then name.
    #[serde(default)]
    pub files: HashMap<String, String>,
    #[serde(default)]
    pub notes: Vec<Note>,
    /// Question id, then the answer as the form saved it.
    #[serde(default)]
    pub answers: HashMap<String, Value>,
}

/// A finished workshop someone was accepted to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Past {
    pub name: String,
    pub year: Option<i32>,
    /// Sessions where attendance was taken; 0 when nobody can say if they came.
    pub held: u32,
    pub came: u32,
    /// Absent with a reason.
    pub justified: u32,
}

fn held() -> bool {
    true
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Applications {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub seats: Option<u32>,
    #[serde(default)]
    pub open: bool,
    /// `2026-12-06T23:59`, when they close on a date.
    #[serde(default)]
    pub closes_at: Option<String>,
    /// Decisions wait until they are sent (P2.19); off, each is told at once.
    #[serde(default = "held")]
    pub hold: bool,
    #[serde(default)]
    pub may_decide: bool,
    /// Holds "Message participants" for it.
    #[serde(default)]
    pub may_message: bool,
    #[serde(default)]
    pub questions: Vec<FormQuestion>,
    #[serde(default)]
    pub people: Vec<Applicant>,
}

impl Applications {
    pub fn count(&self, of: Standing) -> usize {
        self.people.iter().filter(|p| p.status == of).count()
    }

    /// How many were decided and don’t know yet: their results wait to be sent.
    pub fn to_send(&self) -> usize {
        self.people
            .iter()
            .filter(|p| p.status != Standing::Sent && !p.told)
            .count()
    }

    /// How many would be accepted if these were too; those already in don't count twice.
    pub fn accepted_with(&self, ids: &[String]) -> usize {
        self.people
            .iter()
            .filter(|p| p.status == Standing::Accepted || ids.contains(&p.id))
            .count()
    }

    /// Accepting these goes over the seats: how many that makes, for how many seats.
    pub fn over_seats(&self, ids: &[String]) -> Option<(usize, u32)> {
        let seats = self.seats?;
        let n = self.accepted_with(ids);
        (n > seats as usize).then_some((n, seats))
    }
}

impl Supa {
    pub async fn workshop_applications(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Applications, ErrorCode> {
        let v = self
            .rpc(
                session,
                "workshop_applications_list",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Decides for all of them or, when one is gone, for nobody (W-404). The message is
    /// for a decline only.
    pub async fn decide_applications(
        &self,
        session: &Session,
        workshop: &str,
        applications: &[String],
        decision: Standing,
        note: &str,
        message: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "decide_applications",
            json!({ "workshop": workshop, "applications": applications, "decision": decision.key(),
                    "note": note, "message": message }),
        )
        .await
        .map(|_| ())
    }

    /// Adds a person who didn't apply; without answers the form is skipped. D-409 when they
    /// are in the list already.
    pub async fn add_applicant(
        &self,
        session: &Session,
        workshop: &str,
        person: &str,
        answers: Option<&HashMap<String, Value>>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "add_applicant",
            json!({ "workshop": workshop, "person": person, "answers": answers }),
        )
        .await
        .map(|_| ())
    }

    /// P2.03: an address that saves this file, for a few hours. W-404: gone, or not one they
    /// review.
    pub async fn application_file(
        &self,
        session: &Session,
        file: &str,
    ) -> Result<String, ErrorCode> {
        self.file_pass(session, &format!("application_file={file}"))
            .await
    }

    /// The reader's own note; an empty one is removed.
    pub async fn save_application_note(
        &self,
        session: &Session,
        application: &str,
        body: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_application_note",
            json!({ "application": application, "body": body }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> Applications {
        serde_json::from_value(json!({ "id": "w", "name": "Embedded Systems", "seats": 2, "may_decide": true,
            "people": [
                { "id": "a", "person": "1", "name": "Amina", "status": "accepted", "sent_at": "2026-12-04T21:14" },
                { "id": "b", "person": "2", "name": "Rayan", "status": "sent", "sent_at": "2026-12-04T22:02",
                  "answers": { "q": ["x"] } },
                { "id": "c", "person": "3", "name": "Sara", "status": "waiting", "sent_at": "2026-12-05T09:30" }] }))
        .unwrap()
    }

    #[test]
    fn counts_by_standing() {
        let a = some();
        assert_eq!(a.count(Standing::Accepted), 1);
        assert_eq!(a.count(Standing::Waiting), 1);
        assert_eq!(a.count(Standing::Declined), 0);
    }

    #[test]
    fn who_was_decided_and_not_told_waits_for_a_result() {
        let mut a = some();
        assert_eq!(a.to_send(), 2);
        a.people[0].told = true;
        assert_eq!(a.to_send(), 1);
    }

    #[test]
    fn over_seats_counts_nobody_twice() {
        let a = some();
        assert_eq!(a.over_seats(&["a".into(), "b".into()]), None);
        assert_eq!(a.over_seats(&["b".into(), "c".into()]), Some((3, 2)));
        assert_eq!(
            Applications { seats: None, ..a }.over_seats(&["b".into(), "c".into()]),
            None
        );
    }
}
