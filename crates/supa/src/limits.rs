//! Upload limits (P5.14, R130): one for pictures, one for videos, each off or a size in
//! MB or GB, for the media settings power; and how full the club Drive is, asked from the
//! server functions.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Limit {
    pub limited: bool,
    /// The last size saved, kept when the limit is off.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    /// "MB" or "GB".
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UploadLimits {
    pub pictures: Limit,
    pub videos: Limit,
}

/// The club Drive's space, in bytes; no total when Google gives none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct DriveSpace {
    pub used: u64,
    #[serde(default)]
    pub total: Option<u64>,
}

impl Supa {
    pub async fn upload_limits(&self, session: &Session) -> Result<UploadLimits, ErrorCode> {
        let v = self.rpc(session, "upload_limits", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn save_upload_limits(
        &self,
        session: &Session,
        limits: &UploadLimits,
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "save_upload_limits", json!({ "limits": limits }))
            .await
            .map(|_| ())
    }

    pub async fn drive_space(&self, session: &Session) -> Result<DriveSpace, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "storage" }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}
