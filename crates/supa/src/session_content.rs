//! P1.15, P1.07: a session's text and what is attached to it. Files go straight to the club's
//! Drive (`server/src/sessions.rs`), and saving the session makes them its own; one that no
//! session has any more is tidied away.

use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::drive::{code_of, server_url};
use crate::text::Block;

/// Something attached: a file on the club's Drive, or a link.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Attached {
    #[serde(default)]
    pub file: Option<String>,
    #[serde(default)]
    pub link: Option<String>,
    /// The file's name, or what a link is called.
    #[serde(default)]
    pub name: Option<String>,
    /// How many pages a PDF has, when it says.
    #[serde(default)]
    pub pages: Option<u32>,
    #[serde(default)]
    pub mime: Option<String>,
    #[serde(default)]
    pub size: Option<u64>,
}

/// As the database keeps it: a file's name, kind and size are the file's own.
impl Serialize for Attached {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        let mut v = match (&self.file, &self.link) {
            (Some(f), _) => json!({ "file": f }),
            (None, l) => json!({ "link": l }),
        };
        match (&self.file, &self.name, self.pages) {
            (Some(_), _, Some(n)) if n > 0 => v["pages"] = json!(n),
            (None, Some(n), _) => v["name"] = json!(n),
            _ => {}
        }
        v.serialize(s)
    }
}

/// What the app admin allows, in bytes; none is no limit.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    #[serde(default)]
    pub pictures: Option<u64>,
    #[serde(default)]
    pub videos: Option<u64>,
}

/// Anything but a picture or a video; the server holds to it too.
pub const FILE_LIMIT: u64 = 100_000_000;
/// A picture in a text.
pub const PICTURE_LIMIT: u64 = 25_000_000;

impl Limits {
    /// The limit for this kind of file.
    pub fn of(&self, mime: &str, in_text: bool) -> Option<u64> {
        if mime.starts_with("image/") {
            if in_text {
                return Some(self.pictures.unwrap_or(PICTURE_LIMIT).min(PICTURE_LIMIT));
            }
            self.pictures
        } else if mime.starts_with("video/") {
            self.videos
        } else {
            Some(FILE_LIMIT)
        }
    }
}

/// A file about to be sent.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Sending {
    pub workshop: String,
    /// The session's number, for its folder.
    pub n: usize,
    pub name: String,
    pub mime: String,
    pub size: u64,
    pub in_text: bool,
}

fn url(of: &str) -> String {
    format!("{}/api/photo?{of}", server_url().trim_end_matches('/'))
}

impl Supa {
    /// A one-time link to send it to. Errors: F-413, F-415, A-403 (may not write it), F-502.
    pub async fn session_file_link(
        &self,
        session: &Session,
        f: &Sending,
    ) -> Result<String, ErrorCode> {
        let mut body = serde_json::to_value(f).map_err(|_| ErrorCode::D500)?;
        body["purpose"] = json!("session_file");
        let v = self.call(session, "drive/upload-session", body).await?;
        let url = v["upload_url"].as_str();
        url.map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Once it is sent: the server records it and gives its id.
    pub async fn finish_session_file(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        self.finish_file(session, "session_file", drive_id).await
    }

    /// A picture at a web address, brought to the club's Drive: its id, and whether it is a
    /// GIF. Errors: F-404 (nothing there), F-413, F-415.
    pub async fn session_picture_from(
        &self,
        session: &Session,
        workshop: &str,
        n: usize,
        from: &str,
    ) -> Result<(String, bool), ErrorCode> {
        let body =
            json!({ "purpose": "session_file_link", "workshop": workshop, "n": n, "url": from });
        let v = self.call(session, "drive/complete", body).await?;
        let id = v["file"].as_str().ok_or(ErrorCode::D500)?;
        Ok((id.to_string(), v["gif"] == Value::Bool(true)))
    }

    /// Those of `files` no session has any more go to the Drive's trash.
    pub async fn tidy_session_files(
        &self,
        session: &Session,
        workshop: &str,
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "session_files_tidy", "workshop": workshop, "files": files }),
        )
        .await
    }

    /// A picture in a text as bytes; `still`: a GIF that doesn't move.
    pub async fn session_picture(
        &self,
        session: &Session,
        file: &str,
        still: bool,
    ) -> Result<Vec<u8>, ErrorCode> {
        let size = if still { "still" } else { "text" };
        let res = self
            .http
            .get(url(&format!("session_file={file}&size={size}")))
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(code_of(res).await);
        }
        Ok(res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec())
    }

    /// An address that plays a video or saves a file, for a few hours.
    pub async fn session_file(&self, session: &Session, file: &str) -> Result<String, ErrorCode> {
        self.file_pass(session, &format!("session_file={file}"))
            .await
    }

    /// One session's text and files, for who was only asked for the content.
    pub async fn save_session_content(
        &self,
        session: &Session,
        workshop: &str,
        of: &str,
        body: &Option<Vec<Block>>,
        files: &Option<Vec<Attached>>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_session_content",
            json!({ "workshop": workshop, "session": of, "content": { "body": body, "files": files } }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_attached_is_kept_without_the_files_own_words() {
        let read: Attached = serde_json::from_value(json!({
            "file": "a", "pages": 31, "name": "slides.pdf", "mime": "application/pdf", "size": 5
        }))
        .unwrap();
        assert_eq!(read.name.as_deref(), Some("slides.pdf"));
        assert_eq!(
            serde_json::to_value(&read).unwrap(),
            json!({ "file": "a", "pages": 31 })
        );
        let link = Attached {
            link: Some("https://github.com/wameedh/i2c".into()),
            name: Some("i2c".into()),
            ..Attached::default()
        };
        assert_eq!(
            serde_json::to_value(&link).unwrap(),
            json!({ "link": "https://github.com/wameedh/i2c", "name": "i2c" })
        );
    }

    #[test]
    fn the_app_admins_limits_come_first() {
        let l = Limits {
            pictures: Some(5_000_000),
            videos: Some(100_000_000),
        };
        assert_eq!(l.of("image/png", true), Some(5_000_000));
        assert_eq!(l.of("video/quicktime", false), Some(100_000_000));
        assert_eq!(l.of("application/zip", false), Some(FILE_LIMIT));
        let none = Limits::default();
        assert_eq!(none.of("video/mp4", false), None);
        assert_eq!(none.of("image/png", false), None);
        assert_eq!(none.of("image/png", true), Some(PICTURE_LIMIT));
    }
}
