//! The file that goes with an email to several people (P2.18), sent and tidied as contacts'
//! files are (`contacts`): any kind, 5 MB at most, into the Emails folder. It is attached to
//! each email when the queue is sent (`notify::send_queued`).

use serde::Deserialize;
use serde_json::{Value, json};

use crate::contacts::{Of, Start, Tidy, ask, file_name, trash};
use crate::drive::Drive;
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG};

const PURPOSE: &str = "email_file";
/// Everyone gets a copy in their mailbox, and it is read again for each few emails.
pub const LIMIT: u64 = 5_000_000;

fn accepted(size: u64) -> Result<(), Fail> {
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(())
}

pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    if ask(db, "email_file_may", json!({ "viewer": person })).await? != Value::Bool(true) {
        return Err(NOT_ALLOWED);
    }
    accepted(s.size)?;
    let folder = drive.folder(&["Wameedh app", "Emails"]).await?;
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

#[derive(Deserialize)]
struct Sent {
    drive_id: String,
}

/// What `complete` is asked: a file that was sent, or those no email went with.
pub async fn complete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    purpose: &str,
    rest: Value,
) -> Result<Value, Fail> {
    match purpose {
        PURPOSE => {
            let sent: Sent = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            let drive = Drive::connect(client).await?;
            let v = finish(&drive, db, person, &sent.drive_id).await;
            // Trying again sends it again: this one isn't left on the Drive.
            if v.is_err() {
                drive.discard(db, person, &sent.drive_id).await;
            }
            v
        }
        "email_files_tidy" => {
            let t: Tidy = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            tidy(client, db, person, &t).await
        }
        _ => Err(BAD_REQUEST),
    }
}

async fn finish(drive: &Drive, db: &Service, person: &str, drive_id: &str) -> Result<Value, Fail> {
    let file = drive.describe(drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    accepted(file.size())?;
    let v = ask(
        db,
        "email_file_add",
        json!({ "viewer": person, "file": { "drive_id": file.id, "name": file.name,
            "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "file": v.as_str().ok_or(NOT_ALLOWED)? }))
}

async fn tidy(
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
        "email_files_unused",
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
        "email_files_unused",
        json!({ "viewer": person, "files": went, "gone": true }),
    )
    .await?;
    Ok(json!({ "tidy": all }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn five_megabytes_at_most() {
        assert_eq!(accepted(0), Err(TOO_BIG));
        assert!(accepted(LIMIT).is_ok());
        assert_eq!(accepted(LIMIT + 1), Err(TOO_BIG));
    }
}
