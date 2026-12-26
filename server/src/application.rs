//! Files answered in an application form (P1.04, vision 7.6).
//!
//! 1. `start`: the applicant asks to upload `name` for a file question; the database says
//!    whether they may apply and the question's limits (formats, size: F-415, F-413), and
//!    the server returns a one-time Drive link into the workshop's Applications folder.
//! 2. The app sends the file to that link; Drive answers with the file's id.
//! 3. `finish`: the server checks the file is this person's, for this question, within its
//!    limits, and records it; the app puts its id in the answers.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::contacts::Opened;
use crate::drive::Drive;
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE};

const PURPOSE: &str = "application_file";
/// Opened by whoever reviews the application, or sent it (P2.03).
pub const OPENED: Opened = Opened {
    purpose: PURPOSE,
    asks: "application_file_opens",
};

fn ending(name: &str) -> String {
    name.rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .filter(|e| (1..=5).contains(&e.len()) && e.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or_default()
}

/// Whether the file is one of the question's formats (none set: anything), as the app
/// checks it before sending.
pub fn accepts(formats: &[String], name: &str, mime: &str) -> bool {
    let ext = ending(name);
    let ext = ext.as_str();
    formats.is_empty()
        || formats.iter().any(|f| match f.as_str() {
            "pdf" => mime == "application/pdf" || ext == "pdf",
            "image" => mime.starts_with("image/"),
            "doc" => matches!(ext, "doc" | "docx" | "odt"),
            "sheet" => matches!(ext, "xls" | "xlsx" | "ods" | "csv"),
            "slides" => matches!(ext, "ppt" | "pptx" | "odp"),
            "zip" => ext == "zip",
            "video" => mime.starts_with("video/"),
            "audio" => mime.starts_with("audio/"),
            _ => false,
        })
}

/// "Lina Kaci - Your CV or a project you made.pdf", without what file names can't hold.
pub fn file_name(person: &str, question: &str, name: &str) -> String {
    let clean = |s: &str, most: usize| -> String {
        s.chars()
            .filter(|c| !c.is_control() && !"/\\:*?\"<>|".contains(*c))
            .take(most)
            .collect::<String>()
            .trim()
            .to_string()
    };
    let base = format!("{} - {}", clean(person, 80), clean(question, 100));
    match ending(name) {
        e if e.is_empty() => base,
        e => format!("{base}.{e}"),
    }
}

/// What the database knows of the question, when this person may answer it.
#[derive(Deserialize)]
struct Asked {
    workshop: String,
    workshop_name: String,
    #[serde(default)]
    person_name: Option<String>,
    #[serde(default)]
    question: Option<String>,
    #[serde(default)]
    formats: Vec<String>,
    size_mb: u64,
}

impl Asked {
    fn accepted(&self, name: &str, mime: &str, size: u64) -> Result<(), Fail> {
        if !accepts(&self.formats, name, mime) {
            return Err(WRONG_TYPE);
        }
        // The app counts a megabyte as 1,000,000 bytes, as phones show it.
        if size == 0 || size > self.size_mb * 1_000_000 {
            return Err(TOO_BIG);
        }
        Ok(())
    }
}

async fn asked(db: &Service, person: &str, question: &str) -> Result<Asked, Fail> {
    if !is_uuid(question) {
        return Err(BAD_REQUEST);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/application_upload")
                .json(&json!({ "viewer": person, "question": question })),
        )
        .await?;
    if v.is_null() {
        return Err(NOT_ALLOWED);
    }
    serde_json::from_value(v).map_err(|_| SERVER)
}

#[derive(Deserialize)]
pub struct Start {
    pub question: String,
    pub name: String,
    #[serde(default)]
    pub mime: String,
    pub size: u64,
}

pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    let q = asked(db, person, &s.question).await?;
    q.accepted(&s.name, &s.mime, s.size)?;
    let folder = drive.workshop_folder(&q.workshop, &q.workshop_name).await?;
    let parent = drive.folder_in(&folder, &["Applications"]).await?;
    let mime = if s.mime.is_empty() {
        "application/octet-stream"
    } else {
        &s.mime
    };
    let link = drive
        .upload_link(
            &file_name(
                q.person_name.as_deref().unwrap_or(person),
                q.question.as_deref().unwrap_or("File"),
                &s.name,
            ),
            mime,
            s.size,
            &parent,
            json!({ "person": person, "purpose": PURPOSE, "question": s.question }),
            origin,
        )
        .await?;
    Ok(json!({ "upload_url": link }))
}

pub async fn finish(
    drive: &Drive,
    db: &Service,
    person: &str,
    drive_id: &str,
) -> Result<Value, Fail> {
    let file = drive.describe(drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    let q = asked(db, person, file.prop("question").unwrap_or_default()).await?;
    q.accepted(&file.name, &file.mime_type, file.size())?;
    let row = db
        .json(
            db.request(reqwest::Method::POST, "files")
                .header("Prefer", "return=representation")
                .json(&json!({
                    "drive_id": file.id,
                    "name": file.name,
                    "mime": file.mime_type,
                    "size": file.size(),
                    "purpose": PURPOSE,
                    "owner": person,
                })),
        )
        .await?;
    Ok(json!({ "file": row[0]["id"].as_str().ok_or(SERVER)? }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn files_are_named_by_person_and_question() {
        assert_eq!(
            file_name("Lina Kaci", "Your CV or a project?", "line-follower.PDF"),
            "Lina Kaci - Your CV or a project.pdf"
        );
        assert_eq!(file_name("A/B", "CV", "noending"), "AB - CV");
    }

    #[test]
    fn only_the_questions_formats() {
        let f = vec!["pdf".to_string(), "image".to_string()];
        assert!(accepts(&f, "cv.pdf", ""));
        assert!(accepts(&f, "me.heic", "image/heic"));
        assert!(!accepts(&f, "cv.docx", "application/msword"));
        assert!(accepts(&[], "anything", ""));
    }

    #[test]
    fn over_the_limit_is_refused() {
        let q = Asked {
            workshop: String::new(),
            workshop_name: String::new(),
            person_name: None,
            question: None,
            formats: vec![],
            size_mb: 10,
        };
        assert!(q.accepted("a.pdf", "", 10_000_000).is_ok());
        assert_eq!(
            q.accepted("a.pdf", "", 10_000_001).unwrap_err().code,
            "F-413"
        );
    }
}
