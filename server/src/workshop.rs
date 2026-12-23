//! Deleting a workshop (P1.12), a draft or a posted one: what the club Drive holds for it
//! (its cover and artwork, the files applicants sent) goes to the Drive's trash first, then
//! the database deletes it. Its pictures stay in Media.
//!
//! Its picture (P1.13 Artwork), on its box and its page: `start` gives a one-time link into
//! the workshop's folder, `finish` makes the copy the app shows and records both, `remove`
//! takes it away, `show` answers the copy. The one before goes to the Drive's trash.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::{Drive, small_jpeg};
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, REFUSED, SERVER, Service, TOO_BIG, WRONG_TYPE};

#[derive(Deserialize)]
pub struct Delete {
    pub workshop: String,
}

#[derive(Deserialize)]
struct Of {
    file: String,
    #[serde(default)]
    thumb: Option<String>,
}

pub async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    d: &Delete,
) -> Result<Value, Fail> {
    if !is_uuid(&d.workshop) {
        return Err(BAD_REQUEST);
    }
    let ask = async |gone: bool| {
        let v = db
            .json(
                db.request(reqwest::Method::POST, "rpc/workshop_delete")
                    .json(&json!({ "viewer": person, "workshop": d.workshop, "gone": gone })),
            )
            .await?;
        if v.is_null() {
            return Err(NOT_ALLOWED);
        }
        Ok(v)
    };
    let files: Vec<Of> = serde_json::from_value(ask(false).await?).map_err(|_| SERVER)?;
    if !files.is_empty() {
        let drive = Drive::connect(client).await?;
        for some in files.chunks(10) {
            let sent = futures_util::future::join_all(some.iter().map(|f| async {
                let ok = drive.trash(&f.file).await;
                if let Some(t) = f.thumb.as_ref().filter(|_| ok) {
                    drive.trash(t).await;
                }
                ok
            }))
            .await;
            // What applicants sent isn't left behind on the Drive: it stays, to try again.
            if sent.contains(&false) {
                return Err(REFUSED);
            }
        }
    }
    ask(true).await?;
    Ok(json!({ "deleted": true }))
}

const PURPOSE: &str = "workshop_artwork";
/// The app counts a megabyte as 1,000,000 bytes, as phones show it.
pub const ARTWORK_LIMIT: u64 = 10_000_000;
/// The copy's longest side: twice the widest it is shown.
const COPY: u32 = 1280;

/// JPG or PNG, 10 MB at most.
pub fn accepted(mime: &str, size: u64) -> Result<(), Fail> {
    if !matches!(mime, "image/jpeg" | "image/png") {
        return Err(WRONG_TYPE);
    }
    if size == 0 || size > ARTWORK_LIMIT {
        return Err(TOO_BIG);
    }
    Ok(())
}

/// The workshop's name, when `person` may change its picture.
async fn place(db: &Service, person: &str, workshop: &str) -> Result<String, Fail> {
    if !is_uuid(workshop) {
        return Err(BAD_REQUEST);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/workshop_artwork_place")
                .json(&json!({ "viewer": person, "workshop": workshop })),
        )
        .await?;
    v.as_str().map(str::to_string).ok_or(NOT_ALLOWED)
}

#[derive(Deserialize)]
pub struct Start {
    pub workshop: String,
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
    accepted(&s.mime, s.size)?;
    let name = place(db, person, &s.workshop).await?;
    let folder = drive.workshop_folder(&s.workshop, &name).await?;
    let ext = if s.mime == "image/png" { "png" } else { "jpg" };
    let link = drive
        .upload_link(
            &format!("Artwork.{ext}"),
            &s.mime,
            s.size,
            &folder,
            json!({ "person": person, "purpose": PURPOSE, "artwork_of": s.workshop }),
            origin,
        )
        .await?;
    Ok(json!({ "upload_url": link }))
}

/// Records the picture (or none), and sends the one before to the trash.
async fn set(
    drive: &Drive,
    db: &Service,
    person: &str,
    workshop: &str,
    file: Value,
) -> Result<Value, Fail> {
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/workshop_artwork_set")
                .json(&json!({ "viewer": person, "workshop": workshop, "file": file })),
        )
        .await?;
    if v.is_null() {
        return Err(NOT_ALLOWED);
    }
    for id in v["before"].as_array().into_iter().flatten() {
        if let Some(id) = id.as_str() {
            drive.trash(id).await;
        }
    }
    Ok(json!({ "picture": v["picture"] }))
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
    accepted(&file.mime_type, file.size())?;
    let workshop = file.prop("artwork_of").unwrap_or_default();
    let name = place(db, person, workshop).await?;
    let copy = small_jpeg(&drive.download(&file.id).await?, COPY)?;
    let folder = drive.workshop_folder(workshop, &name).await?;
    let thumb = drive
        .upload_small(
            &format!("Artwork-{COPY}.jpg"),
            "image/jpeg",
            &folder,
            json!({ "purpose": PURPOSE, "copy_of": file.id }),
            copy,
        )
        .await?;
    set(
        drive,
        db,
        person,
        workshop,
        json!({ "drive_id": file.id, "thumb": thumb, "name": file.name,
            "mime": file.mime_type, "size": file.size() }),
    )
    .await
}

/// Takes the picture away.
pub async fn remove(
    drive: &Drive,
    db: &Service,
    person: &str,
    workshop: &str,
) -> Result<Value, Fail> {
    if !is_uuid(workshop) {
        return Err(BAD_REQUEST);
    }
    set(drive, db, person, workshop, Value::Null).await
}

/// The copy, for whoever may open the workshop's page or works on it; `None` is a visitor.
pub async fn show(
    drive: &Drive,
    db: &Service,
    viewer: Option<&str>,
    workshop: &str,
) -> Result<Vec<u8>, Fail> {
    if !is_uuid(workshop) {
        return Err(NOT_ALLOWED);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/workshop_artwork_file")
                .json(&json!({ "viewer": viewer, "workshop": workshop })),
        )
        .await?;
    drive
        .download(v.as_str().ok_or(Fail::new(404, "W-404"))?)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_workshops_picture_is_a_jpg_or_png_up_to_10_mb() {
        assert!(accepted("image/png", 10_000_000).is_ok());
        assert_eq!(accepted("image/png", 10_000_001), Err(TOO_BIG));
        assert_eq!(accepted("image/jpeg", 0), Err(TOO_BIG));
        assert_eq!(accepted("image/heic", 5), Err(WRONG_TYPE));
    }
}
