//! Fonts (P0.44): the fonts the app admin uploaded and the font of each kind of text,
//! read by every app at launch (`public.font_settings`, also before signing in); applying
//! and resetting are the app admin's. Uploads go to the club Drive through the server
//! functions: the app gets a one-time link, sends the file itself (so it can show how
//! far it got), then has the server record it.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::drive::server_url;

/// The kinds of text, in the order the Fonts screen lists them.
pub const KINDS: [&str; 7] = [
    "club_name",
    "large_titles",
    "headings",
    "body",
    "buttons",
    "labels",
    "codes",
];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UploadedFont {
    pub id: String,
    pub family: String,
    pub format: String,
    /// The day it was uploaded, YYYY-MM-DD in Algeria time.
    pub added_on: String,
    /// The languages ticked on upload ("latin", "arabic"); empty reads as both.
    #[serde(default)]
    pub scripts: Vec<String>,
    /// The kinds of text ticked on upload; empty reads as all.
    #[serde(default)]
    pub kinds: Vec<String>,
}

impl UploadedFont {
    /// Whether the font is offered for this kind of text and script.
    pub fn offered(&self, kind: &str, script: &str) -> bool {
        (self.scripts.is_empty() || self.scripts.iter().any(|s| s == script))
            && (self.kinds.is_empty() || self.kinds.iter().any(|k| k == kind))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FontChoice {
    pub kind: String,
    /// "latin" or "arabic".
    pub script: String,
    /// "wordmark", "plex_sans", "plex_sans_arabic", "plex_mono", or an uploaded font's id.
    pub font: String,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct FontSettings {
    #[serde(default)]
    pub fonts: Vec<UploadedFont>,
    #[serde(default)]
    pub choices: Vec<FontChoice>,
}

/// The bundled font a kind of text uses when nothing else is picked.
pub fn default_font(kind: &str, script: &str) -> &'static str {
    match (kind, script) {
        ("club_name", _) => "wordmark",
        ("codes", _) => "plex_mono",
        (_, "arabic") => "plex_sans_arabic",
        _ => "plex_sans",
    }
}

impl FontSettings {
    /// The font picked for a kind of text and script, or its default.
    pub fn font_for(&self, kind: &str, script: &str) -> String {
        self.choices
            .iter()
            .find(|c| c.kind == kind && c.script == script)
            .map(|c| c.font.clone())
            .unwrap_or_else(|| default_font(kind, script).to_string())
    }

    pub fn uploaded(&self, id: &str) -> Option<&UploadedFont> {
        self.fonts.iter().find(|f| f.id == id)
    }
}

/// Where an uploaded font is served, to anyone (never a Drive link).
pub fn font_url(id: &str) -> String {
    format!("{}/api/font?id={id}", server_url().trim_end_matches('/'))
}

impl Supa {
    /// P0.44: the uploaded fonts and the choices, with no session needed.
    pub async fn font_settings(&self) -> Result<FontSettings, ErrorCode> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/font_settings", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&self.config.anon_key)
            .json(&json!({}))
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(ErrorCode::D500);
        }
        res.json().await.map_err(|_| ErrorCode::D500)
    }

    /// P0.44 Apply: the font of each kind of text, for everyone.
    pub async fn save_fonts(
        &self,
        session: &Session,
        choices: &[FontChoice],
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "save_fonts", json!({ "choices": choices }))
            .await?;
        Ok(())
    }

    /// P0.44 Reset all: IBM Plex everywhere and the drawn wordmark.
    pub async fn reset_fonts(&self, session: &Session) -> Result<(), ErrorCode> {
        self.rpc(session, "reset_fonts", json!({})).await?;
        Ok(())
    }

    /// P0.44 Upload a font file, step 1: a one-time link to send it to. Errors: F-413,
    /// F-415, A-403 (not the app admin), F-502.
    pub async fn font_upload_link(
        &self,
        session: &Session,
        name: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "font", "name": name, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Step 3, once the file is sent: the server records it; gives back its id and
    /// family name.
    pub async fn finish_font_upload(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<(String, String), ErrorCode> {
        let v = self
            .call(
                session,
                "drive/complete",
                json!({ "purpose": "font", "drive_id": drive_id }),
            )
            .await?;
        match (v["font"].as_str(), v["family"].as_str()) {
            (Some(id), Some(family)) => Ok((id.to_string(), family.to_string())),
            _ => Err(ErrorCode::D500),
        }
    }

    /// Step 4: the languages and kinds of text ticked in the upload dialog.
    pub async fn set_font_uses(
        &self,
        session: &Session,
        font: &str,
        scripts: &[String],
        kinds: &[String],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_font_uses",
            json!({ "font": font, "scripts": scripts, "kinds": kinds }),
        )
        .await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_font_is_offered_where_it_was_ticked() {
        let mut f: UploadedFont = serde_json::from_value(serde_json::json!({
            "id": "a", "family": "Amiri", "format": "truetype", "added_on": "2026-12-16"
        }))
        .unwrap();
        assert!(f.offered("codes", "latin"), "older fonts go everywhere");
        f.scripts = vec!["arabic".into()];
        f.kinds = vec!["headings".into(), "body".into()];
        assert!(f.offered("body", "arabic"));
        assert!(!f.offered("body", "latin"));
        assert!(!f.offered("labels", "arabic"));
    }

    #[test]
    fn defaults_are_plex_and_the_wordmark() {
        let s = FontSettings::default();
        assert_eq!(s.font_for("club_name", "arabic"), "wordmark");
        assert_eq!(s.font_for("body", "arabic"), "plex_sans_arabic");
        assert_eq!(s.font_for("codes", "latin"), "plex_mono");
        let s = FontSettings {
            choices: vec![FontChoice {
                kind: "body".into(),
                script: "latin".into(),
                font: "x".into(),
            }],
            ..Default::default()
        };
        assert_eq!(s.font_for("body", "latin"), "x");
    }
}
