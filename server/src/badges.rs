//! A badge's own mark (P8.01), when it isn't one of the icons. The app sends it as a small
//! square PNG or JPG, an SVG drawn as one, straight to the club's Drive; whoever is signed in
//! sees it. One that was replaced, or never saved with a badge, goes to the Drive's trash.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::ask;
use crate::drive::Drive;
use crate::photo::is_uuid;
use crate::workshop_tasks::{Of, trash};
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE, origin_of, signed_in,
    stream_response,
};

const PURPOSE: &str = "badge_mark";
/// "Up to 2 MB" (316:54472).
const LIMIT: u64 = 2_000_000;
const NONE: Fail = Fail::new(404, "W-404");

fn accepted(mime: &str, size: u64) -> Result<&'static str, Fail> {
    let ext = match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        _ => return Err(WRONG_TYPE),
    };
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(ext)
}

async fn may(db: &Service, person: &str) -> Result<(), Fail> {
    match ask(db, "badge_mark_place", json!({ "viewer": person })).await? {
        Value::Bool(true) => Ok(()),
        _ => Err(NOT_ALLOWED),
    }
}

#[derive(Deserialize)]
pub struct Start {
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
    let ext = accepted(&s.mime, s.size)?;
    may(db, person).await?;
    let folder = drive.folder(&["Wameedh app", "Badges"]).await?;
    let link = drive
        .upload_link(
            &format!("Badge.{ext}"),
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
    /// The file's name on the person's device, shown beside the mark.
    #[serde(default)]
    name: String,
}

/// What `complete` is asked: a mark that was sent, or those no badge has any more.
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
            let v = finish(&drive, db, person, &sent).await;
            // Trying again sends it again: this one isn't left on the Drive.
            if v.is_err() {
                drive.discard(db, person, &sent.drive_id).await;
            }
            v
        }
        "badge_marks_tidy" => tidy(client, db, person).await,
        _ => Err(BAD_REQUEST),
    }
}

async fn finish(drive: &Drive, db: &Service, person: &str, sent: &Sent) -> Result<Value, Fail> {
    let file = drive.describe(&sent.drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    accepted(&file.mime_type, file.size())?;
    let name = match sent.name.trim() {
        "" => file.name.clone(),
        n => n.chars().take(120).collect(),
    };
    let v = ask(
        db,
        "badge_mark_add",
        json!({ "viewer": person, "file": {
            "drive_id": file.id, "name": name, "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "picture": v.as_str().ok_or(NOT_ALLOWED)? }))
}

/// One the Drive doesn't take now goes the next time.
async fn tidy(client: &reqwest::Client, db: &Service, person: &str) -> Result<Value, Fail> {
    let v = ask(db, "badge_marks_unused", json!({ "viewer": person })).await?;
    if v.is_null() {
        return Err(NOT_ALLOWED);
    }
    let unused: Vec<Of> = serde_json::from_value(v).map_err(|_| SERVER)?;
    let went = trash(client, &unused).await?;
    if !went.is_empty() {
        ask(
            db,
            "badge_marks_unused",
            json!({ "viewer": person, "gone": went }),
        )
        .await?;
    }
    Ok(json!({ "tidy": went.len() == unused.len() }))
}

/// `/api/photo?badge=<picture>`: the mark, for whoever is signed in.
pub async fn show(
    req: &Request,
    client: &reqwest::Client,
    db: &Service,
    picture: &str,
) -> Result<Response<ResponseBody>, Fail> {
    if !is_uuid(picture) {
        return Err(BAD_REQUEST);
    }
    let viewer = signed_in(req, client).await?;
    let f = ask(
        db,
        "badge_mark_file",
        json!({ "viewer": viewer, "picture": picture }),
    )
    .await?;
    let id = f["file"].as_str().ok_or(NONE)?;
    let from = Drive::connect(client).await?.open(id, None).await?;
    stream_response(from, None, origin_of(req).as_deref()).map_err(|_| SERVER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_is_a_png_or_jpg_up_to_2_mb() {
        assert_eq!(accepted("image/png", 2_000_000), Ok("png"));
        assert_eq!(accepted("image/jpeg", 5), Ok("jpg"));
        assert_eq!(accepted("image/png", 2_000_001), Err(TOO_BIG));
        assert_eq!(accepted("image/svg+xml", 5), Err(WRONG_TYPE));
        assert_eq!(accepted("image/png", 0), Err(TOO_BIG));
    }
}
