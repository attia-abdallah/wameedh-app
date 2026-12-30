//! The files of a check page (P4.07, P4.08): one added to it, a README for example, is sent
//! straight to the club's Drive, and anyone who opens the page may open what it shows, a
//! hand-in included, for as long as it shows it. The database says what that is, each time.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::{ask, file_name};
use crate::drive::Drive;
use crate::photo::is_uuid;
use crate::sessions::accepted;
use crate::workshop_tasks::{Of, shows, trash};
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, origin_of, query_param, stream_response,
};

const PURPOSE: &str = "check_page_file";
const GONE: Fail = Fail::new(404, "F-404");

#[derive(Deserialize)]
pub struct Start {
    /// None: for a certificate of no event.
    #[serde(default)]
    pub workshop: Option<String>,
    pub name: String,
    #[serde(default)]
    pub mime: String,
    pub size: u64,
}

async fn place(db: &Service, person: &str, workshop: Option<&str>) -> Result<Value, Fail> {
    if !workshop.is_none_or(is_uuid) {
        return Err(BAD_REQUEST);
    }
    let of = json!({ "viewer": person, "workshop": workshop });
    let v = ask(db, "check_page_file_place", of).await?;
    if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
}

/// `Workshops/{workshop}/Check page`, or `Certificates/Check page` for no event.
pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    let v = place(db, person, s.workshop.as_deref()).await?;
    accepted(&s.mime, s.size, false, &v)?;
    let folder = match &s.workshop {
        Some(w) => {
            let of = drive
                .workshop_folder(w, v["name"].as_str().ok_or(SERVER)?)
                .await?;
            drive
                .own_folder(&of, "check_page_of", w, "Check page")
                .await?
        }
        None => {
            drive
                .folder(&["Wameedh app", "Certificates", "Check page"])
                .await?
        }
    };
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
            json!({ "person": person, "purpose": PURPOSE,
                "content_of": s.workshop.as_deref().unwrap_or("") }),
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
struct Tidy {
    #[serde(default)]
    workshop: Option<String>,
    #[serde(default)]
    files: Vec<String>,
}

/// What `complete` is asked: a file that was sent, or those no page has any more.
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
        "check_page_files_tidy" => {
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
    let workshop = file.prop("content_of").filter(|w| !w.is_empty());
    let most = place(db, person, workshop).await?;
    accepted(&file.mime_type, file.size(), false, &most)?;
    let v = ask(
        db,
        "check_page_file_add",
        json!({ "viewer": person, "workshop": workshop, "file": {
            "drive_id": file.id, "name": file.name, "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "file": v.as_str().ok_or(NOT_ALLOWED)? }))
}

/// One the Drive doesn't take now goes the next time.
async fn tidy(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    t: &Tidy,
) -> Result<Value, Fail> {
    if !t.workshop.as_deref().is_none_or(is_uuid)
        || t.files.len() > 100
        || !t.files.iter().all(|f| is_uuid(f))
    {
        return Err(BAD_REQUEST);
    }
    let step = async |files: &[String], gone: bool| {
        let v = ask(
            db,
            "check_page_files_unused",
            json!({ "viewer": person, "workshop": t.workshop, "files": files, "gone": gone }),
        )
        .await?;
        if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
    };
    let unused: Vec<Of> =
        serde_json::from_value(step(&t.files, false).await?).map_err(|_| SERVER)?;
    let went = trash(client, &unused).await?;
    if !went.is_empty() {
        step(&went, true).await?;
    }
    Ok(json!({ "tidy": went.len() == unused.len() }))
}

/// `/api/photo?check_page_file=<id>&of=<code>`: the file, for anyone, while that check page
/// shows it. A picture, a video or a PDF opens; anything else is saved.
pub async fn show(
    req: &Request,
    client: &reqwest::Client,
    db: &Service,
    file: &str,
) -> Result<Response<ResponseBody>, Fail> {
    let of = query_param(req, "of").ok_or(BAD_REQUEST)?;
    if !is_uuid(file) || of.len() > 60 {
        return Err(BAD_REQUEST);
    }
    let asked = json!({ "which": of, "file": file });
    let found = ask(db, "check_page_file_opens", asked).await?;
    let id = found["file"].as_str().ok_or(GONE)?;
    let name = found["name"].as_str().unwrap_or("File");
    let shown = found["mime"].as_str().is_some_and(shows);
    let range = req.headers().get("range").and_then(|v| v.to_str().ok());
    let from = Drive::connect(client).await?.open(id, range).await?;
    stream_response(from, (!shown).then_some(name), origin_of(req).as_deref()).map_err(|_| SERVER)
}
