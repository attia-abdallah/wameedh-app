//! The files of tasks and tickets (P7.02, P7.03), sent, kept and deleted as contacts' files
//! are (`contacts`): any kind, 25 MB at most, into the Tickets folder; what no ticket has any
//! more goes to the Drive's trash. A file is only ever saved, never shown inside the app's own
//! address, and only by whoever reads its ticket.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::{Of, Start, Tidy, accepted, ask, file_name, trash};
use crate::drive::Drive;
use crate::photo::{PASS_SECONDS, is_uuid, now, pass_holds, sign_pass};
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, env, json_response, origin_of, query_param,
    signed_in, stream_response,
};

const PURPOSE: &str = "task_file";
const GONE: Fail = Fail::new(404, "W-404");

pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    if ask(db, "task_file_may", json!({ "viewer": person })).await? != Value::Bool(true) {
        return Err(NOT_ALLOWED);
    }
    accepted(s.size)?;
    let folder = drive.folder(&["Wameedh app", "Tickets"]).await?;
    let link = drive
        .upload_link(
            &file_name(&s.name),
            &s.mime,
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

/// What `complete` is asked about tickets: a file that was sent, or those no ticket has.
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
        "task_files_tidy" => {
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
        "task_file_add",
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
        "task_files_unused",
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
        "task_files_unused",
        json!({ "viewer": person, "files": went, "gone": true }),
    )
    .await?;
    Ok(json!({ "tidy": all }))
}

/// What a pass is signed for: never the same as another file's.
fn signed_for(file: &str) -> String {
    format!("{PURPOSE} {file}")
}

/// The file's id on the Drive, and its name.
async fn on_drive(db: &Service, file: &str) -> Result<(String, String), Fail> {
    let v = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("files?id=eq.{file}&purpose=eq.{PURPOSE}&select=drive_id,name"),
        ))
        .await?;
    let id = v[0]["drive_id"].as_str().ok_or(GONE)?.to_string();
    Ok((id, v[0]["name"].as_str().unwrap_or("File").to_string()))
}

/// `/api/photo?task_file=<id>`: a pass, then `&pass=...` the file itself.
pub async fn show(
    req: &Request,
    client: &reqwest::Client,
    db: &Service,
    file: &str,
) -> Result<Response<ResponseBody>, Fail> {
    if !is_uuid(file) {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(req);
    let key = env("SUPABASE_SERVICE_KEY")?;
    if let Some(pass) = query_param(req, "pass") {
        if !pass_holds(&key, &signed_for(file), &pass, now()) {
            return Err(NOT_ALLOWED);
        }
        let range = req.headers().get("range").and_then(|v| v.to_str().ok());
        let (id, name) = on_drive(db, file).await?;
        let from = Drive::connect(client).await?.open(&id, range).await?;
        return stream_response(from, Some(&name), origin.as_deref()).map_err(|_| SERVER);
    }
    let person = signed_in(req, client).await?;
    let opens = ask(
        db,
        "task_file_opens",
        json!({ "viewer": person, "file": file }),
    )
    .await?;
    if opens != Value::Bool(true) {
        return Err(GONE);
    }
    let pass = sign_pass(&key, &signed_for(file), now() + PASS_SECONDS);
    json_response(200, json!({ "pass": pass }), origin.as_deref()).map_err(|_| SERVER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_files_pass_opens_no_ticket_file() {
        for other in ["a", "contact_file a", "paper_scan a"] {
            let pass = sign_pass("key", other, 100);
            assert!(!pass_holds("key", &signed_for("a"), &pass, 50));
        }
        let pass = sign_pass("key", &signed_for("a"), 100);
        assert!(pass_holds("key", &signed_for("a"), &pass, 50));
    }
}
