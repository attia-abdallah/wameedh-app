//! Official papers (P7.07, vision 13.2): what the club hands to the administration, followed
//! until it is answered, and papers only kept for the next boards; adding one, its scans and
//! what was answered (P7.08).

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::contacts::Part;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Papers {
    /// This person may add papers and change them.
    #[serde(default)]
    pub edit: bool,
    /// Edits without viewing: sees only what they added.
    #[serde(default)]
    pub limited: bool,
    /// The latest day first.
    #[serde(default)]
    pub papers: Vec<Paper>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Waiting,
    Accepted,
    Refused,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Paper {
    pub id: String,
    pub title: String,
    /// Who it was handed to, as written.
    pub recipient: Option<String>,
    /// The day it was handed in, or kept: `YYYY-MM-DD`.
    pub day: String,
    /// None for a paper that is only kept.
    pub status: Option<Status>,
    /// Who handed it in or kept it, and the title they held then.
    pub by: Option<String>,
    pub title_name: Option<String>,
    pub title_builtin: Option<String>,
    /// Added to it by whoever wrote it: a link, a date or a field.
    pub parts: Vec<Part>,
    pub scans: Vec<Scan>,
    /// The first first.
    pub updates: Vec<Step>,
}

/// A page, or a file with several, in the order it was given.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scan {
    pub id: String,
    pub name: String,
    pub mime: String,
}

impl Scan {
    /// A page taken with the camera or a picture, not a PDF.
    pub fn picture(&self) -> bool {
        self.mime.starts_with("image/")
    }
}

/// Something that happened to a paper: words, a new status, or both.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Step {
    pub by: Option<String>,
    /// `YYYY-MM-DD`, and the time in Algiers ("10:20").
    pub on: String,
    pub at: String,
    pub status: Option<Status>,
    pub body: Option<String>,
    /// The answer's own.
    pub scans: Vec<Scan>,
}

/// A paper as `save_paper` takes it.
fn said(p: &Paper) -> serde_json::Value {
    let scans: Vec<_> = p.scans.iter().map(|s| &s.id).collect();
    json!({ "paper": {
        "id": Some(&p.id).filter(|i| !i.is_empty()), "title": p.title,
        "followed": p.status.is_some(), "recipient": p.recipient, "day": p.day,
        "parts": p.parts, "scans": scans,
    } })
}

impl Supa {
    /// A-403: without the archive power.
    pub async fn papers(&self, session: &Session) -> Result<Papers, ErrorCode> {
        let v = self.rpc(session, "papers_book", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Adds a paper (without an id) or changes it, and answers its id. W-404: gone, or not
    /// theirs to change.
    pub async fn save_paper(&self, session: &Session, p: &Paper) -> Result<String, ErrorCode> {
        let v = self.rpc(session, "save_paper", said(p)).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// What was answered: the status, the words, and the ids of the answer's scans.
    pub async fn update_paper(
        &self,
        session: &Session,
        id: &str,
        status: Status,
        body: &str,
        scans: &[String],
    ) -> Result<(), ErrorCode> {
        let body = json!({ "paper": id, "status": status, "body": body, "scans": scans });
        self.rpc(session, "update_paper", body).await.map(|_| ())
    }

    /// Its scans go to the Drive's trash first.
    pub async fn delete_paper(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.with_files(session, json!({ "purpose": "paper_delete", "paper": id }))
            .await
    }

    /// A one-time link to send a scan to. Errors: F-413, A-403, F-502.
    pub async fn paper_scan_link(
        &self,
        session: &Session,
        name: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        self.file_link(session, "paper_scan", name, mime, size)
            .await
    }

    /// Once it is sent: its id for the paper.
    pub async fn finish_paper_scan(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        self.finish_file(session, "paper_scan", drive_id).await
    }

    /// Scans taken off a paper, or sent and not saved with one, go to the Drive's trash.
    pub async fn tidy_paper_scans(
        &self,
        session: &Session,
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "paper_scans_tidy", "files": files }),
        )
        .await
    }

    /// An address that saves this scan, for a few hours. W-404: gone, or not theirs to open.
    pub async fn paper_scan(&self, session: &Session, id: &str) -> Result<String, ErrorCode> {
        self.file_pass(session, &format!("paper_scan={id}")).await
    }

    /// The scan as a picture, a PDF's first page too; none while the Drive has drawn none.
    pub async fn paper_scan_picture(
        &self,
        session: &Session,
        id: &str,
        large: bool,
    ) -> Result<Option<Vec<u8>>, ErrorCode> {
        let size = if large { "large" } else { "small" };
        let url = format!(
            "{}/api/photo?paper_scan={id}&size={size}",
            crate::drive::server_url().trim_end_matches('/')
        );
        let res = self
            .http
            .get(url)
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if res.status().as_u16() == 404 {
            return Ok(None);
        }
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        let bytes = res.bytes().await.map_err(|_| ErrorCode::D503)?;
        Ok(Some(bytes.to_vec()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_kept_paper_has_no_status() {
        let p: Papers = serde_json::from_value(json!({
            "edit": true, "limited": false, "papers": [
                { "id": "a", "title": "Guests", "followed": true, "recipient": "The head of security",
                  "day": "2026-12-07", "status": "waiting", "by": "Amina", "title_builtin": "secretary",
                  "updates": [{ "by": "Amina", "on": "2026-12-07", "at": "10:20", "body": "Handed in." }] },
                { "id": "b", "title": "Material", "followed": false, "day": "2026-10-04" }]
        }))
        .unwrap();
        assert_eq!(p.papers[0].status, Some(Status::Waiting));
        assert_eq!(p.papers[0].updates[0].at, "10:20");
        assert_eq!(p.papers[1].status, None);
        assert!(p.papers[1].updates.is_empty());
        let new = said(&Paper {
            title: "Material".into(),
            scans: vec![Scan {
                id: "s1".into(),
                ..Scan::default()
            }],
            ..Paper::default()
        });
        assert_eq!(new["paper"]["id"], serde_json::Value::Null);
        assert_eq!(new["paper"]["followed"], false);
        assert_eq!(new["paper"]["scans"], json!(["s1"]));
    }
}
