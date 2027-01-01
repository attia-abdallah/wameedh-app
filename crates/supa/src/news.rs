//! News (P6.23): what the club posts, for its members or for everyone.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::session_content::Limits;
use crate::text::Block;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Post {
    pub id: String,
    pub title: String,
    /// YYYY-MM-DD.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub day: String,
    #[serde(default)]
    pub body: Vec<Block>,
    /// The one on top.
    #[serde(default)]
    pub picture: Option<String>,
    /// "members" or "anyone"; only whoever posts is told.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub see: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct News {
    #[serde(default)]
    pub edits: bool,
    #[serde(default, skip_serializing)]
    pub limits: Limits,
    /// The latest first.
    #[serde(default)]
    pub posts: Vec<Post>,
}

impl Supa {
    pub async fn news_page(&self, session: Option<&Session>) -> Result<News, ErrorCode> {
        let v = self.rpc_as(session, "news_page", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Its id is made on the device: sent again, it is the same post.
    pub async fn save_news(&self, session: &Session, post: &Post) -> Result<(), ErrorCode> {
        let entry = serde_json::to_value(post).map_err(|_| ErrorCode::D500)?;
        self.rpc(session, "save_news", json!({ "entry": entry }))
            .await
            .map(|_| ())
    }

    /// With all its files.
    pub async fn delete_news(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        let body = json!({ "purpose": "news_delete", "task": id });
        self.with_files(session, body).await
    }

    /// A picture of a post, or a video's first frame, for a visitor too.
    pub async fn news_picture(
        &self,
        session: Option<&Session>,
        file: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        let url = format!(
            "{}/api/photo?news_file={file}&size=large",
            crate::drive::server_url().trim_end_matches('/')
        );
        self.media_bytes(session, url).await
    }

    /// A picture at a web address, brought to the club's Drive: its id, and whether it is a
    /// GIF. Errors: F-404 (nothing there), F-413, F-415.
    pub async fn news_picture_from(
        &self,
        session: &Session,
        post: &str,
        from: &str,
    ) -> Result<(String, bool), ErrorCode> {
        let body = json!({ "purpose": "news_file_link", "news": post, "url": from });
        let v = self.call(session, "drive/complete", body).await?;
        let id = v["file"].as_str().ok_or(ErrorCode::D500)?;
        Ok((id.to_string(), v["gif"] == Value::Bool(true)))
    }
}
