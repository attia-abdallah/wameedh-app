//! P0.46 Send a notification: the note goes into each person's Inbox
//! (`public.send_notification`), then, with "Also by email" on, the server emails the
//! batch (`POST /api/notify-email`). The text travels as pieces, never as HTML.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::drive::{code_of, server_url};

/// One stretch of text with its marks: bold, italic, underline, a link.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Piece {
    pub t: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub b: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub i: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub u: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub href: Option<String>,
}

/// What is sent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Draft {
    /// note or warning.
    pub tone: String,
    pub title: String,
    pub body: Vec<Piece>,
    pub by_email: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Sent {
    pub batch: String,
    pub sent: u32,
}

impl Supa {
    /// Into the Inbox of every open account in `people`. A-403 without the notify power.
    pub async fn send_notification(
        &self,
        session: &Session,
        people: &[String],
        draft: &Draft,
    ) -> Result<Sent, ErrorCode> {
        let v = self
            .rpc(
                session,
                "send_notification",
                json!({
                    "people": people, "tone": draft.tone, "title": draft.title,
                    "body": draft.body, "by_email": draft.by_email,
                }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Emails a batch just sent; N-500 when Gmail didn't take them all.
    pub async fn notify_email(
        &self,
        session: &Session,
        batch: &str,
        lang: &str,
    ) -> Result<(), ErrorCode> {
        let res = self
            .http
            .post(format!(
                "{}/api/notify-email",
                server_url().trim_end_matches('/')
            ))
            .bearer_auth(&session.access_token)
            .json(&json!({ "batch": batch, "lang": lang }))
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if res.status().is_success() {
            Ok(())
        } else {
            Err(code_of(res).await)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pieces_carry_only_their_marks() {
        let p = Piece {
            t: "One more".into(),
            b: true,
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&p).unwrap(),
            json!({ "t": "One more", "b": true })
        );
    }
}
