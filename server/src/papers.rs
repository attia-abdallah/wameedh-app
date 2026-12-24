//! The scans of official papers (P7.08), sent, kept and deleted as contacts' files are
//! (`contacts`): 25 MB at most, into the Official papers folder; what no paper has any more
//! goes to the Drive's trash, a deleted paper's scans before the paper itself.
//!
//! A scan is seen as a picture the Drive draws, a PDF's first page too, or saved with a pass:
//! only by whoever sees the archive or added its paper.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::{Of, Start, Tidy, accepted, ask, file_name, trash};
use crate::drive::Drive;
use crate::photo::{PASS_SECONDS, is_uuid, now, pass_holds, sign_pass};
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, REFUSED, SERVER, Service, WRONG_TYPE, bytes_response, env,
    json_response, origin_of, query_param, signed_in, stream_response,
};

const PURPOSE: &str = "paper_scan";
const GONE: Fail = Fail::new(404, "W-404");
/// The longest side of a scan in its paper, and opened: an A4 page's small print reads.
const SMALL: u32 = 600;
const LARGE: u32 = 2200;
/// Vercel sends 4.5 MB at most.
const MOST: usize = 4_000_000;

/// A picture or a PDF.
fn is_scan(mime: &str) -> Result<(), Fail> {
    if mime.starts_with("image/") || mime == "application/pdf" {
        Ok(())
    } else {
        Err(WRONG_TYPE)
    }
}

pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    if ask(db, "paper_scan_may", json!({ "viewer": person })).await? != Value::Bool(true) {
        return Err(NOT_ALLOWED);
    }
    is_scan(&s.mime)?;
    accepted(s.size)?;
    let folder = drive.folder(&["Wameedh app", "Official papers"]).await?;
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

#[derive(Deserialize)]
struct Delete {
    paper: String,
}

/// What `complete` is asked about papers: a scan that was sent, those no paper has any more,
/// or deleting a paper.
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
        "paper_scans_tidy" => {
            let t: Tidy = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            tidy(client, db, person, &t).await
        }
        "paper_delete" => {
            let d: Delete = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            delete(client, db, person, &d.paper).await
        }
        _ => Err(BAD_REQUEST),
    }
}

async fn finish(drive: &Drive, db: &Service, person: &str, drive_id: &str) -> Result<Value, Fail> {
    let file = drive.describe(drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    is_scan(&file.mime_type)?;
    accepted(file.size())?;
    let v = ask(
        db,
        "paper_scan_add",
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
        "paper_scans_unused",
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
        "paper_scans_unused",
        json!({ "viewer": person, "files": went, "gone": true }),
    )
    .await?;
    Ok(json!({ "tidy": all }))
}

/// Its scans to the trash first; one the Drive didn't take keeps the paper, to try again.
async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    paper: &str,
) -> Result<Value, Fail> {
    if !is_uuid(paper) {
        return Err(BAD_REQUEST);
    }
    let step = async |trashed: Option<Vec<String>>| {
        let v = ask(
            db,
            "paper_delete",
            json!({ "viewer": person, "paper": paper, "trashed": trashed }),
        )
        .await?;
        if v.is_null() { Err(GONE) } else { Ok(v) }
    };
    let scans: Vec<Of> = serde_json::from_value(step(None).await?).map_err(|_| SERVER)?;
    let mut went = Vec::new();
    if !scans.is_empty() {
        let drive = Drive::connect(client).await?;
        let (sent, all) = trash(&drive, &scans).await;
        if !all {
            return Err(REFUSED);
        }
        went = sent;
    }
    step(Some(went)).await?;
    Ok(json!({ "deleted": true }))
}

/// What a pass is signed for: never the same as another file's.
fn signed_for(scan: &str) -> String {
    format!("{PURPOSE} {scan}")
}

/// The scan's id on the Drive, and its name.
async fn on_drive(db: &Service, scan: &str) -> Result<(String, String), Fail> {
    let v = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("files?id=eq.{scan}&purpose=eq.{PURPOSE}&select=drive_id,name"),
        ))
        .await?;
    let id = v[0]["drive_id"].as_str().ok_or(GONE)?.to_string();
    Ok((id, v[0]["name"].as_str().unwrap_or("Scan").to_string()))
}

/// `/api/photo?paper_scan=<id>`: `&size=small` or `large` the picture of it, W-404 while the
/// Drive has drawn none; without a size a pass, and `&pass=...` the file itself. The file is
/// only ever saved, never shown inside the app's own address.
pub async fn show(
    req: &Request,
    client: &reqwest::Client,
    db: &Service,
    scan: &str,
) -> Result<Response<ResponseBody>, Fail> {
    if !is_uuid(scan) {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(req);
    if let Some(pass) = query_param(req, "pass") {
        if !pass_holds(
            &env("SUPABASE_SERVICE_KEY")?,
            &signed_for(scan),
            &pass,
            now(),
        ) {
            return Err(NOT_ALLOWED);
        }
        let range = req.headers().get("range").and_then(|v| v.to_str().ok());
        let (id, name) = on_drive(db, scan).await?;
        let from = Drive::connect(client).await?.open(&id, range).await?;
        return stream_response(from, Some(&name), origin.as_deref()).map_err(|_| SERVER);
    }
    let person = signed_in(req, client).await?;
    let opens = ask(
        db,
        "paper_scan_opens",
        json!({ "viewer": person, "file": scan }),
    )
    .await?;
    if opens != Value::Bool(true) {
        return Err(GONE);
    }
    let Some(size) = query_param(req, "size") else {
        let pass = sign_pass(
            &env("SUPABASE_SERVICE_KEY")?,
            &signed_for(scan),
            now() + PASS_SECONDS,
        );
        return json_response(200, json!({ "pass": pass }), origin.as_deref()).map_err(|_| SERVER);
    };
    let (id, _) = on_drive(db, scan).await?;
    let drive = Drive::connect(client).await?;
    let sides: &[u32] = match size.as_str() {
        "large" => &[LARGE, 1400, SMALL],
        _ => &[SMALL],
    };
    for side in sides {
        if let Some(b) = drive.preview(&id, *side).await.filter(|b| b.len() < MOST) {
            return bytes_response(b, "image/jpeg", origin.as_deref()).map_err(|_| SERVER);
        }
    }
    Err(GONE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scan_is_a_picture_or_a_pdf() {
        assert!(is_scan("image/heic").is_ok());
        assert!(is_scan("application/pdf").is_ok());
        assert_eq!(is_scan("text/html"), Err(WRONG_TYPE));
        assert_eq!(is_scan(""), Err(WRONG_TYPE));
    }

    #[test]
    fn another_files_pass_opens_no_scan() {
        for other in ["a", "contact_file a"] {
            let pass = sign_pass("key", other, 100);
            assert!(!pass_holds("key", &signed_for("a"), &pass, 50));
        }
        let pass = sign_pass("key", &signed_for("a"), 100);
        assert!(pass_holds("key", &signed_for("a"), &pass, 50));
    }
}
