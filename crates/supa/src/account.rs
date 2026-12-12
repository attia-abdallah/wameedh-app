//! P0.21 Delete account, through the server function (server/api/account/delete.rs):
//! deleting a sign-in needs the service key, which only the server holds.

use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

impl Supa {
    /// Deletes the signed-in account for good once `confirm` matches its username (or
    /// its email without one). Ok(true) when the email copy was sent. Errors: D-500
    /// (nothing changed), D-503 (no connection), A-401 (signed out).
    pub async fn delete_account(
        &self,
        session: &Session,
        confirm: &str,
        lang: &str,
    ) -> Result<bool, ErrorCode> {
        let v = self
            .call(
                session,
                "account/delete",
                json!({ "confirm": confirm, "lang": lang }),
            )
            .await
            .map_err(|e| {
                if e == ErrorCode::F500 {
                    ErrorCode::D503
                } else {
                    e
                }
            })?;
        Ok(v["emailed"].as_bool().unwrap_or(false))
    }
}
