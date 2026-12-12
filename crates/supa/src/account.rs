//! P0.21 Delete account, through the server functions (server/api/account/): deleting
//! a sign-in needs the service key, which only the server holds. Step 1 emails a code
//! once the typed username matches; step 2 deletes when the code is right (abdallah,
//! 12 Dec).

use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::drive::server_url;

/// Why the code step refused, shown on the code field as P0.12 does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteRefused {
    Wrong,
    Expired,
    /// Five wrong codes, or a new code asked within a minute (A-429).
    TooMany,
    /// D-500 (nothing changed), D-503 (no connection), N-500 (Gmail refused), A-401.
    Failed(ErrorCode),
}

impl Supa {
    async fn account_call(
        &self,
        session: &Session,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, DeleteRefused> {
        let res = self
            .http
            .post(format!("{}/api/{path}", server_url().trim_end_matches('/')))
            .bearer_auth(&session.access_token)
            .json(&body)
            .send()
            .await
            .map_err(|_| DeleteRefused::Failed(ErrorCode::D503))?;
        if res.status().is_success() {
            return res
                .json()
                .await
                .map_err(|_| DeleteRefused::Failed(ErrorCode::D500));
        }
        let v: serde_json::Value = res.json().await.unwrap_or_default();
        Err(refusal(v["error"].as_str().unwrap_or_default()))
    }

    /// Step 1: emails the code. Ok(the email as the screen shows it, "am…k@gmail.com").
    pub async fn send_delete_code(
        &self,
        session: &Session,
        confirm: &str,
        lang: &str,
    ) -> Result<String, DeleteRefused> {
        let v = self
            .account_call(
                session,
                "account/delete-code",
                json!({ "confirm": confirm, "lang": lang }),
            )
            .await?;
        Ok(v["to"].as_str().unwrap_or_default().to_string())
    }

    /// Step 2: deletes the account for good. Ok(true) when the email copy was sent.
    pub async fn delete_account(
        &self,
        session: &Session,
        confirm: &str,
        code: &str,
        lang: &str,
    ) -> Result<bool, DeleteRefused> {
        let v = self
            .account_call(
                session,
                "account/delete",
                json!({ "confirm": confirm, "code": code, "lang": lang }),
            )
            .await?;
        Ok(v["emailed"].as_bool().unwrap_or(false))
    }
}

fn refusal(error: &str) -> DeleteRefused {
    match error {
        "code-wrong" => DeleteRefused::Wrong,
        "code-expired" => DeleteRefused::Expired,
        "A-429" => DeleteRefused::TooMany,
        other => DeleteRefused::Failed(ErrorCode::parse(other).unwrap_or(ErrorCode::D500)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refusals_are_read() {
        assert_eq!(refusal("code-wrong"), DeleteRefused::Wrong);
        assert_eq!(refusal("A-429"), DeleteRefused::TooMany);
        assert_eq!(refusal("N-500"), DeleteRefused::Failed(ErrorCode::N500));
        assert_eq!(refusal("???"), DeleteRefused::Failed(ErrorCode::D500));
    }
}
