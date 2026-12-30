//! P0.46 Send a notification: the note goes into each person's Inbox
//! (`public.send_notification`), then, with "Also by email" on, the server emails the
//! batch (`POST /api/notify-email`). The text travels as pieces, never as HTML.

use serde::Deserialize;
use serde_json::json;
use wameedh_core::ErrorCode;
pub use wameedh_words::note::Piece;

use crate::Supa;
use crate::auth::Session;
use crate::drive::{code_of, server_url};

/// P0.20 the three switches of Settings, by the names the database has for them.
pub const SWITCHES: [&str; 3] = ["applied", "new", "news"];

/// Where a browser is sent its notifications, and its two keys (P2.15).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Browser {
    pub address: String,
    pub p256dh: String,
    pub auth: String,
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
    /// The notifications this person switched off, of `SWITCHES`.
    pub async fn my_notify_off(&self, session: &Session) -> Result<Vec<String>, ErrorCode> {
        let v = self.rpc(session, "my_notify_off", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn set_notify(
        &self,
        session: &Session,
        which: &str,
        wanted: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_notify",
            json!({ "type": which, "wanted": wanted }),
        )
        .await
        .map(|_| ())
    }

    /// The key a browser subscribes with.
    pub async fn push_key(&self) -> Result<String, ErrorCode> {
        #[derive(Deserialize)]
        struct Key {
            key: String,
        }
        let res = self
            .http
            .get(format!("{}/api/push", server_url().trim_end_matches('/')))
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(code_of(res).await);
        }
        Ok(res.json::<Key>().await.map_err(|_| ErrorCode::D500)?.key)
    }

    /// My notifications come to this phone too (the Android app), in this language.
    pub async fn register_phone(
        &self,
        session: &Session,
        address: &str,
        lang: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "register_device",
            json!({ "kind": "android", "address": address, "lang": lang }),
        )
        .await
        .map(|_| ())
    }

    /// My notifications come to this browser too, in this language.
    pub async fn register_device(
        &self,
        session: &Session,
        browser: &Browser,
        lang: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "register_device",
            json!({
                "kind": "web", "address": browser.address,
                "keys": { "p256dh": browser.p256dh, "auth": browser.auth }, "lang": lang,
            }),
        )
        .await
        .map(|_| ())
    }

    pub async fn forget_device(&self, session: &Session, address: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "forget_device", json!({ "address": address }))
            .await
            .map(|_| ())
    }

    /// How many of these people get no notification on a device.
    pub async fn without_push(
        &self,
        session: &Session,
        people: &[String],
    ) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(session, "without_push", json!({ "people": people }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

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
