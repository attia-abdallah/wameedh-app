//! Forgot password (P0.14) through the server functions (server/src/recover.rs): the
//! account's email never reaches the app, only the account's id and the email as it may
//! be shown (partly hidden unless the person typed it).

use serde::Deserialize;
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::drive::server_url;

/// Step 1's answer.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Sent {
    /// No account uses this username, email or phone.
    Unknown,
    /// A code is on its way; `email` is as it may be shown.
    Sent { account: String, email: String },
}

/// Step 2's answer.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum Checked {
    Wrong,
    Expired,
    /// Five wrong codes (A-429): a new code starts again.
    Locked,
    Ok {
        session: Box<Session>,
    },
}

#[derive(Deserialize)]
struct Failed {
    error: String,
}

impl Supa {
    async fn recover_call(&self, path: &str, body: Value) -> Result<Value, ErrorCode> {
        let res = self
            .http
            .post(format!(
                "{}/api/recover/{path}",
                server_url().trim_end_matches('/')
            ))
            .json(&body)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(res
                .json::<Failed>()
                .await
                .ok()
                .and_then(|f| ErrorCode::parse(&f.error))
                .unwrap_or(ErrorCode::D500));
        }
        res.json().await.map_err(|_| ErrorCode::D500)
    }

    /// Step 1: sends a code to the email of the account behind `identifier`.
    pub async fn send_reset_code(&self, identifier: &str) -> Result<Sent, ErrorCode> {
        let v = self
            .recover_call("start", json!({ "identifier": identifier }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Step 2: checks the code; a right one opens a session for step 3.
    pub async fn check_reset_code(&self, account: &str, code: &str) -> Result<Checked, ErrorCode> {
        let v = self
            .recover_call("verify", json!({ "account": account, "code": code }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_server_answers() {
        let s: Sent = serde_json::from_value(
            json!({ "status": "sent", "account": "a", "email": "am…bk@gmail.com" }),
        )
        .unwrap();
        assert_eq!(
            s,
            Sent::Sent {
                account: "a".into(),
                email: "am…bk@gmail.com".into()
            }
        );
        let u: Sent = serde_json::from_value(json!({ "status": "unknown" })).unwrap();
        assert_eq!(u, Sent::Unknown);
        let l: Checked = serde_json::from_value(json!({ "status": "locked" })).unwrap();
        assert_eq!(l, Checked::Locked);
    }
}
