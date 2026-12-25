//! One email to each person of a list, from the club's Gmail (P2.18, R27).

use crate::Supa;
use crate::auth::Session;
use crate::results::Emails;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

/// What is sent, and to whom.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Letter {
    /// The workshop whose applicants they are.
    pub workshop: Option<String>,
    pub people: Vec<String>,
    /// "accepted, group A": the list as its sender saw it.
    pub told: String,
    pub subject: String,
    pub body: String,
    /// "Hello Amina," instead of "Hello,".
    pub first_name: bool,
    /// en, fr or ar.
    pub lang: String,
    /// The file that goes with it, sent before.
    pub file: Option<String>,
}

/// One that was sent, and how its emails stand.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SentEmail {
    pub id: String,
    pub subject: String,
    pub body: String,
    pub told: String,
    pub people: u32,
    pub by: Option<String>,
    /// "2026-12-07 18:20".
    pub at: String,
    pub today: bool,
    /// The name of the file that went with it.
    pub file: Option<String>,
    pub emails: Emails,
}

#[derive(Deserialize)]
struct Made {
    people: u32,
}

impl Supa {
    /// They wait in the queue; `send_queued_emails` sends them. Answers how many.
    pub async fn email_people(&self, session: &Session, letter: &Letter) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(
                session,
                "email_people",
                json!({
                    "workshop": letter.workshop,
                    "people": letter.people,
                    "subject": letter.subject,
                    "body": letter.body,
                    "told": letter.told,
                    "first_name": letter.first_name,
                    "lang": letter.lang,
                    "file": letter.file,
                }),
            )
            .await?;
        serde_json::from_value::<Made>(v)
            .map(|m| m.people)
            .map_err(|_| ErrorCode::D500)
    }

    pub async fn people_emails_sent(
        &self,
        session: &Session,
        workshop: Option<&str>,
    ) -> Result<Vec<SentEmail>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "people_emails_sent",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// A one-time link to send the email's file to. Errors: F-413, A-403, F-502.
    pub async fn email_file_link(
        &self,
        session: &Session,
        name: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        self.file_link(session, "email_file", name, mime, size)
            .await
    }

    /// Once it is sent: its id for the email.
    pub async fn finish_email_file(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        self.finish_file(session, "email_file", drive_id).await
    }

    /// Files taken off, or sent for an email that wasn't, go to the Drive's trash.
    pub async fn tidy_email_files(
        &self,
        session: &Session,
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "email_files_tidy", "files": files }),
        )
        .await
    }

    /// The ones Gmail refused wait again.
    pub async fn retry_people_email(
        &self,
        session: &Session,
        email: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "retry_people_email", json!({ "email": email }))
            .await
            .map(|_| ())
    }
}
