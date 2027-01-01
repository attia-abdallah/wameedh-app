//! The club's own pages: About Wameedh (P6.02) and the first-year guide (P6.17). Everyone
//! reads them, visitors too; whoever has the club's pages writes them, a language at a time.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::text::Block;

/// The guide's parts, in order.
pub const PARTS: [&str; 4] = ["what", "why", "when", "videos"];

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Words {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(default)]
    pub body: Vec<Block>,
}

/// What the club wrote, by language ("en", "fr", "ar").
pub type Written = BTreeMap<String, Words>;

/// Somebody on the board now.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seat {
    pub id: String,
    pub name: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin: Option<String>,
    /// The title's own French and Arabic names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ar: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct About {
    #[serde(default)]
    pub edits: bool,
    #[serde(default)]
    pub text: Written,
    /// The mandate's first year.
    pub year: i32,
    /// Out of Media, in order.
    #[serde(default)]
    pub pictures: Vec<String>,
    #[serde(default)]
    pub board: Vec<Seat>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guide {
    #[serde(default)]
    pub edits: bool,
    #[serde(default)]
    pub parts: BTreeMap<String, Written>,
}

impl Supa {
    pub async fn about_page(&self, session: Option<&Session>) -> Result<About, ErrorCode> {
        let v = self.rpc_as(session, "about_page", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn club_guide(&self, session: Option<&Session>) -> Result<Guide, ErrorCode> {
        let v = self.rpc_as(session, "club_guide", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// `page`: "about", or a part of the guide.
    pub async fn save_club_text(
        &self,
        session: &Session,
        page: &str,
        lang: &str,
        words: &Words,
    ) -> Result<(), ErrorCode> {
        let args: Value =
            json!({ "page": page, "lang": lang, "title": words.title, "body": words.body });
        self.rpc(session, "save_club_text", args).await.map(|_| ())
    }

    pub async fn save_about_pictures(
        &self,
        session: &Session,
        items: &[String],
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "save_about_pictures", json!({ "items": items }))
            .await
            .map(|_| ())
    }

    /// The small copy of a picture on About, for a visitor too.
    pub async fn about_picture(
        &self,
        session: Option<&Session>,
        item: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.media_bytes(session, crate::drive::media_url(item))
            .await
    }
}
