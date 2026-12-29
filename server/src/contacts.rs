//! The files of contacts (P7.05, P7.06): Sponsoring's agreements, a speaker's CV.
//!
//! 1. `start`: whoever writes contacts asks to upload a file; the server returns a one-time
//!    Drive link into the Contacts folder. Any kind of file, 25 MB at most (F-413).
//! 2. The app sends the file to that link; Drive answers with the file's id.
//! 3. `finish`: the server checks the file is this person's and records it; saving the
//!    contact makes it the contact's (`save_contact`).
//!
//! `tidy` sends what no contact has any more to the Drive's trash, `delete` a contact's files
//! and then the contact, and `give_pass` and `open` hand a file to whoever sees its contact.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::photo::{PASS_SECONDS, is_uuid, now, pass_holds, sign_pass};
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, REFUSED, SERVER, Service, TOO_BIG, env};

const PURPOSE: &str = "contact_file";
/// The app counts a megabyte as 1,000,000 bytes, as phones show it.
pub const LIMIT: u64 = 25_000_000;
const GONE: Fail = Fail::new(404, "W-404");

/// The uploader's own name for it, without what file names can't hold: people look for
/// "Agreement 2026.pdf".
pub fn file_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .filter(|c| !c.is_control() && !"/\\:*?\"<>|".contains(*c))
        .collect();
    let clean = clean.trim();
    let (base, end) = match clean.rsplit_once('.') {
        Some((b, e)) if (1..=8).contains(&e.chars().count()) => (b, format!(".{e}")),
        _ => (clean, String::new()),
    };
    let base: String = base.chars().take(120).collect();
    match base.trim() {
        "" => format!("File{end}"),
        b => format!("{b}{end}"),
    }
}

pub(crate) fn accepted(size: u64) -> Result<(), Fail> {
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(())
}

pub(crate) async fn ask(db: &Service, what: &str, body: Value) -> Result<Value, Fail> {
    let path = format!("rpc/{what}");
    db.json(db.request(reqwest::Method::POST, &path).json(&body))
        .await
}

#[derive(Deserialize)]
pub struct Start {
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
    if ask(db, "contact_file_may", json!({ "viewer": person })).await? != Value::Bool(true) {
        return Err(NOT_ALLOWED);
    }
    accepted(s.size)?;
    let folder = drive.folder(&["Wameedh app", "Contacts"]).await?;
    let mime = match s.mime.as_str() {
        "" => "application/octet-stream",
        m => m,
    };
    let link = drive
        .upload_link(
            &file_name(&s.name),
            mime,
            s.size,
            &folder,
            json!({ "person": person, "purpose": PURPOSE }),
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
    accepted(file.size())?;
    let v = ask(
        db,
        "contact_file_add",
        json!({ "viewer": person, "file": { "drive_id": file.id, "name": file.name,
            "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "file": v.as_str().ok_or(NOT_ALLOWED)? }))
}

#[derive(Deserialize)]
pub(crate) struct Of {
    pub id: String,
    pub file: String,
}

/// Sends these to the Drive's trash: the ids of those that went, and whether all did.
pub(crate) async fn trash(drive: &Drive, files: &[Of]) -> (Vec<String>, bool) {
    let mut went = Vec::new();
    for some in files.chunks(10) {
        let sent = some
            .iter()
            .map(async |f| drive.trash(&f.file).await.then(|| f.id.clone()));
        let sent = futures_util::future::join_all(sent).await;
        went.extend(sent.into_iter().flatten());
    }
    let all = went.len() == files.len();
    (went, all)
}

#[derive(Deserialize)]
pub struct Tidy {
    /// Sent by this person and not saved with a contact.
    #[serde(default)]
    pub files: Vec<String>,
}

/// What was taken off contacts, and what was sent and never saved. One the Drive doesn't take
/// now goes the next time.
pub async fn tidy(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    t: &Tidy,
) -> Result<Value, Fail> {
    if t.files.len() > 100 || !t.files.iter().all(|f| is_uuid(f)) {
        return Err(BAD_REQUEST);
    }
    let v = ask(
        db,
        "contact_files_unused",
        json!({ "viewer": person, "files": t.files }),
    )
    .await?;
    let unused: Vec<Of> = serde_json::from_value(v).map_err(|_| SERVER)?;
    if unused.is_empty() {
        return Ok(json!({ "tidy": true }));
    }
    let drive = Drive::connect(client).await?;
    let (went, all) = trash(&drive, &unused).await;
    ask(
        db,
        "contact_files_unused",
        json!({ "viewer": person, "files": went, "gone": true }),
    )
    .await?;
    Ok(json!({ "tidy": all }))
}

#[derive(Deserialize)]
pub struct Delete {
    pub contact: String,
}

/// The contact's files to the trash first; one the Drive didn't take keeps the contact, to
/// try again.
pub async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    d: &Delete,
) -> Result<Value, Fail> {
    if !is_uuid(&d.contact) {
        return Err(BAD_REQUEST);
    }
    let step = async |trashed: Option<Vec<String>>| {
        let v = ask(
            db,
            "contact_delete",
            json!({ "viewer": person, "contact": d.contact, "trashed": trashed }),
        )
        .await?;
        if v.is_null() { Err(GONE) } else { Ok(v) }
    };
    let files: Vec<Of> = serde_json::from_value(step(None).await?).map_err(|_| SERVER)?;
    let mut went = Vec::new();
    if !files.is_empty() {
        let drive = Drive::connect(client).await?;
        let (sent, all) = trash(&drive, &files).await;
        if !all {
            return Err(REFUSED);
        }
        went = sent;
    }
    step(Some(went)).await?;
    Ok(json!({ "deleted": true }))
}

/// A kind of file that is opened with a pass, and what the database is asked first.
pub struct Opened {
    pub purpose: &'static str,
    pub asks: &'static str,
}
pub const CONTACT: Opened = Opened {
    purpose: PURPOSE,
    asks: "contact_file_opens",
};

/// What a pass is signed for: never the same as a picture's.
fn signed_for(kind: &Opened, file: &str) -> String {
    format!("{} {file}", kind.purpose)
}

/// A pass to the file, for a download, which can't send who is asking: given to whoever may
/// open it now (sees its contact, reviews its application), for this one file, for a few hours.
pub async fn give_pass(
    db: &Service,
    kind: &Opened,
    person: &str,
    file: &str,
) -> Result<Value, Fail> {
    if !is_uuid(file) {
        return Err(BAD_REQUEST);
    }
    let opens = ask(db, kind.asks, json!({ "viewer": person, "file": file })).await?;
    if opens != Value::Bool(true) {
        return Err(GONE);
    }
    let secret = env("SUPABASE_SERVICE_KEY")?;
    Ok(json!({ "pass": sign_pass(&secret, &signed_for(kind, file), now() + PASS_SECONDS) }))
}

/// The file with a pass, and its name to save it under. It is only ever saved, never shown
/// inside the app's own address, where a page someone sent could act as the app.
pub async fn open(
    client: &reqwest::Client,
    db: &Service,
    kind: &Opened,
    file: &str,
    pass: &str,
    range: Option<&str>,
) -> Result<(reqwest::Response, String), Fail> {
    let secret = env("SUPABASE_SERVICE_KEY")?;
    if !is_uuid(file) || !pass_holds(&secret, &signed_for(kind, file), pass, now()) {
        return Err(NOT_ALLOWED);
    }
    let v = db
        .json(db.request(
            reqwest::Method::GET,
            &format!(
                "files?id=eq.{file}&purpose=eq.{}&select=drive_id,name",
                kind.purpose
            ),
        ))
        .await?;
    let id = v[0]["drive_id"].as_str().ok_or(GONE)?;
    let name = v[0]["name"].as_str().unwrap_or("File").to_string();
    let drive = Drive::connect(client).await?;
    Ok((drive.open(id, range).await?, name))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_keeps_its_name() {
        assert_eq!(file_name("Agreement 2026.pdf"), "Agreement 2026.pdf");
        assert_eq!(file_name("../a:b?.PDF"), "..ab.PDF");
        assert_eq!(file_name("عقد الرعاية.docx"), "عقد الرعاية.docx");
        assert_eq!(file_name(" / "), "File");
        assert_eq!(file_name(&format!("{}.pdf", "a".repeat(300))).len(), 124);
    }

    #[test]
    fn a_contacts_file_is_25_mb_at_most() {
        assert!(accepted(25_000_000).is_ok());
        assert_eq!(accepted(25_000_001), Err(TOO_BIG));
        assert_eq!(accepted(0), Err(TOO_BIG));
    }

    #[test]
    fn a_pictures_pass_opens_no_contacts_file() {
        let pass = sign_pass("key", "a", 100);
        assert!(!pass_holds("key", &signed_for(&CONTACT, "a"), &pass, 50));
    }
}
