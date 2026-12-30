//! What a certificate's check page shows (P4.07), and the page that sets it (P4.08).

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::drive::server_url;
use crate::given::Member;
use crate::session_content::Attached;

/// A file of a check page. `theirs`: the person handed it in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShownFile {
    #[serde(flatten)]
    pub of: Attached,
    pub theirs: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Project {
    pub text: Option<String>,
    pub repo: Option<String>,
    pub files: Vec<ShownFile>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShownTask {
    pub n: Option<u32>,
    pub title: String,
    pub files: Vec<ShownFile>,
}

/// What is under the facts. A part with nothing in it isn't there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct CheckParts {
    pub covered: Vec<String>,
    pub repo: Option<String>,
    pub project: Option<Project>,
    pub tasks: Vec<ShownTask>,
}

impl CheckParts {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SetupWorkshop {
    pub id: String,
    pub name: String,
}

/// The whole workshop's part, as it is read and as it is saved.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Whole {
    pub covered: bool,
    pub repo: bool,
    pub text: String,
    pub hand_ins: bool,
    pub repos: bool,
    pub files: Vec<Attached>,
    pub tasks: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SetupTask {
    pub id: String,
    pub n: Option<u32>,
    pub title: String,
    /// The final project.
    pub project: bool,
}

/// Something they handed in, and for which task.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct HandedIn {
    #[serde(flatten)]
    pub of: Attached,
    pub task: String,
}

/// One person's part. None follows the workshop, an empty one hides it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct SetupOne {
    pub id: String,
    pub name: String,
    pub side: String,
    pub about: String,
    pub month: String,
    pub student_id: Option<String>,
    /// The team it is for.
    pub members: Vec<Member>,
    pub text: Option<String>,
    pub repo: Option<String>,
    pub picked: Option<Vec<String>>,
    pub files: Vec<Attached>,
    pub sent: Vec<HandedIn>,
}

/// What is saved of one person's.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Own {
    pub text: Option<String>,
    pub repo: Option<String>,
    pub picked: Option<Vec<String>>,
    pub files: Vec<Attached>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub may_edit: bool,
    /// None: for no event.
    pub workshop: Option<SetupWorkshop>,
    /// The titles of its sessions.
    pub covered: Vec<String>,
    pub repo: Option<String>,
    pub whole: Option<Whole>,
    pub tasks: Vec<SetupTask>,
    pub one: Option<SetupOne>,
}

/// A file to send for a check page. No workshop: for a certificate of no event.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CheckFile {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workshop: Option<String>,
    pub name: String,
    pub mime: String,
    pub size: u64,
}

/// Where anyone opens a file the check page of this certificate shows.
pub fn check_file_url(code: &str, file: &str) -> String {
    format!(
        "{}/api/photo?check_page_file={file}&of={code}",
        server_url().trim_end_matches('/')
    )
}

impl Supa {
    pub async fn check_page_setup(
        &self,
        session: &Session,
        certificate: &str,
    ) -> Result<Setup, ErrorCode> {
        let of = json!({ "certificate": certificate });
        let v = self.rpc(session, "check_page_setup", of).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn save_check_page(
        &self,
        session: &Session,
        workshop: &str,
        page: &Whole,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "workshop": workshop, "page": page });
        self.rpc(session, "save_check_page", of).await.map(|_| ())
    }

    pub async fn save_certificate_check(
        &self,
        session: &Session,
        certificate: &str,
        page: &Own,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "certificate": certificate, "page": page });
        self.rpc(session, "save_certificate_check", of)
            .await
            .map(|_| ())
    }

    /// A one-time link to send it to. Errors: F-413, A-403, F-502.
    pub async fn check_file_link(
        &self,
        session: &Session,
        f: &CheckFile,
    ) -> Result<String, ErrorCode> {
        let mut body = serde_json::to_value(f).map_err(|_| ErrorCode::D500)?;
        body["purpose"] = json!("check_page_file");
        let v = self.call(session, "drive/upload-session", body).await?;
        let url = v["upload_url"].as_str();
        url.map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Once it is sent: the server records it and gives its id.
    pub async fn finish_check_file(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        self.finish_file(session, "check_page_file", drive_id).await
    }

    /// Those of `files` no check page has go to the Drive's trash.
    pub async fn tidy_check_files(
        &self,
        session: &Session,
        workshop: Option<&str>,
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "check_page_files_tidy", "workshop": workshop, "files": files }),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_read_with_whose_files_they_are() {
        let p: CheckParts = serde_json::from_value(json!({
            "covered": ["Blink"],
            "project": { "text": "An alarm", "files": [
                { "file": "f", "name": "main.c", "size": 4000, "theirs": true },
                { "file": "r", "name": "README.pdf", "pages": 1 }] }
        }))
        .unwrap();
        let files = p.project.unwrap().files;
        assert!(files[0].theirs && !files[1].theirs);
        assert_eq!(files[0].of.name.as_deref(), Some("main.c"));
    }

    #[test]
    fn one_persons_part_says_what_follows_the_workshop() {
        let own = Own {
            repo: Some(String::new()),
            ..Own::default()
        };
        assert_eq!(
            serde_json::to_value(&own).unwrap(),
            json!({ "text": null, "repo": "", "picked": null, "files": [] })
        );
    }
}
