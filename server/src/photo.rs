//! The profile photo (P0.13, P0.19): start an upload, finish it, show it.
//!
//! 1. `start`: the person asks to upload `name` (`mime`, `size`); the server checks the
//!    limits (5 MB, JPG or PNG: F-413, F-415) and returns a one-time Drive link, with
//!    the person's id written on the file.
//! 2. The app sends the picture to that link; Drive answers with the file's id.
//! 3. `finish`: the server checks the file carries this person's id, makes the 256 px
//!    copy, records both, sets the profile's photo and trashes the previous one.
//! 4. `show`: the small copy, to a signed-in person (for now their own; others' with
//!    the People powers, phase 0).

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::{Drive, square_jpeg};
use crate::{Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE};

pub const LIMIT: u64 = 5 * 1024 * 1024;
pub const FOLDER: [&str; 3] = ["Wameedh app", "Members", "Photos"];
const PURPOSE: &str = "profile_photo";

#[derive(Deserialize)]
pub struct Start {
    pub name: String,
    pub mime: String,
    pub size: u64,
}

pub fn accepted(mime: &str, size: u64) -> Result<(), Fail> {
    if !matches!(mime, "image/jpeg" | "image/png") {
        return Err(WRONG_TYPE);
    }
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(())
}

pub async fn start(
    drive: &Drive,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    accepted(&s.mime, s.size)?;
    let parent = drive.folder(&FOLDER).await?;
    let ext = if s.mime == "image/png" { "png" } else { "jpg" };
    let link = drive
        .upload_link(
            &format!("{person}.{ext}"),
            &s.mime,
            s.size,
            &parent,
            json!({ "person": person, "purpose": PURPOSE }),
            origin,
        )
        .await?;
    Ok(json!({ "upload_url": link }))
}

#[derive(Deserialize)]
pub struct Finish {
    pub drive_id: String,
}

pub async fn finish(drive: &Drive, db: &Service, person: &str, f: &Finish) -> Result<Value, Fail> {
    let file = drive.describe(&f.drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    accepted(&file.mime_type, file.size())?;
    let original = drive.download(&file.id).await?;
    let small = square_jpeg(&original, 256)?;
    let parent = drive.folder(&FOLDER).await?;
    let thumb = drive
        .upload_small(
            &format!("{person}-256.jpg"),
            "image/jpeg",
            &parent,
            json!({ "person": person, "purpose": PURPOSE, "copy_of": file.id }),
            small,
        )
        .await?;

    // The previous photo, to trash once the new one is in place.
    let before = db
        .json(db.request(reqwest::Method::GET, &format!(
            "profiles?id=eq.{person}&select=photo,files!profiles_photo_fkey(id,drive_id,thumb_drive_id)"
        )))
        .await?;
    let row = db
        .json(
            db.request(reqwest::Method::POST, "files")
                .header("Prefer", "return=representation")
                .json(&json!({
                    "drive_id": file.id,
                    "thumb_drive_id": thumb,
                    "name": file.name,
                    "mime": file.mime_type,
                    "size": file.size(),
                    "purpose": PURPOSE,
                    "owner": person,
                })),
        )
        .await?;
    let id = row[0]["id"].as_str().ok_or(SERVER)?.to_string();
    db.json(
        db.request(reqwest::Method::PATCH, &format!("profiles?id=eq.{person}"))
            .json(&json!({ "photo": id })),
    )
    .await?;

    let old = &before[0]["files"];
    if let Some(old_id) = old["id"].as_str() {
        for key in ["drive_id", "thumb_drive_id"] {
            if let Some(d) = old[key].as_str() {
                drive.trash(d).await;
            }
        }
        let _ = db
            .json(db.request(reqwest::Method::DELETE, &format!("files?id=eq.{old_id}")))
            .await;
    }
    Ok(json!({ "photo": id }))
}

/// The small copy of `person`'s photo, for `viewer`.
pub async fn show(
    drive: &Drive,
    db: &Service,
    viewer: &str,
    person: &str,
) -> Result<Vec<u8>, Fail> {
    // A person sees their own photo; everyone signed in sees an open account's (the
    // public profile, P0.45); the people power (view) sees anyone's (P0.30, P0.31).
    if !is_uuid(person) || !is_uuid(viewer) {
        return Err(NOT_ALLOWED);
    }
    if viewer != person {
        let sees = db
            .json(
                db.request(reqwest::Method::POST, "rpc/sees_photo")
                    .json(&json!({ "viewer": viewer, "person": person })),
            )
            .await?;
        if sees != Value::Bool(true) {
            return Err(NOT_ALLOWED);
        }
    }
    let v = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("profiles?id=eq.{person}&select=files!profiles_photo_fkey(thumb_drive_id)"),
        ))
        .await?;
    let id = v[0]["files"]["thumb_drive_id"]
        .as_str()
        .ok_or(Fail::new(404, "W-404"))?;
    drive.download(id).await
}

/// The small copy of a picture in Media (P5.01), when `viewer` may see it; `None` is a
/// visitor. The database decides, and says nothing about one they may not see.
pub async fn show_media(
    drive: &Drive,
    db: &Service,
    viewer: Option<&str>,
    item: &str,
) -> Result<Vec<u8>, Fail> {
    if !is_uuid(item) {
        return Err(NOT_ALLOWED);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/media_file")
                .json(&json!({ "viewer": viewer, "item": item })),
        )
        .await?;
    let id = v.as_str().ok_or(Fail::new(404, "W-404"))?;
    drive.download(id).await
}

/// A picture's or video's longest side when it is looked at (P5.03).
const LARGE: u32 = 1600;

/// The same picture drawn large by Drive, so a HEIC and a video's first frame show too and the
/// answer stays under Vercel's 4.5 MB; its small copy while Drive has none.
pub async fn show_large(
    drive: &Drive,
    db: &Service,
    viewer: Option<&str>,
    item: &str,
) -> Result<Vec<u8>, Fail> {
    if !is_uuid(item) {
        return Err(NOT_ALLOWED);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/media_original")
                .json(&json!({ "viewer": viewer, "item": item })),
        )
        .await?;
    let id = v.as_str().ok_or(Fail::new(404, "W-404"))?;
    match drive.preview(id, LARGE).await {
        Some(bytes) if bytes.len() < 4_000_000 => Ok(bytes),
        _ => show_media(drive, db, viewer, item).await,
    }
}

pub fn is_uuid(s: &str) -> bool {
    s.len() == 36
        && s.chars().enumerate().all(|(i, c)| {
            if matches!(i, 8 | 13 | 18 | 23) {
                c == '-'
            } else {
                c.is_ascii_hexdigit()
            }
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_match_the_app() {
        assert!(accepted("image/jpeg", LIMIT).is_ok());
        assert_eq!(accepted("image/jpeg", LIMIT + 1).unwrap_err().code, "F-413");
        assert_eq!(accepted("image/gif", 10).unwrap_err().code, "F-415");
        assert_eq!(accepted("image/heic", 10).unwrap_err().code, "F-415");
    }

    #[test]
    fn person_ids_are_checked_before_any_query() {
        assert!(is_uuid("00000000-0000-7000-8000-000000000021"));
        assert!(!is_uuid("x&select=*"));
        assert!(!is_uuid("00000000-0000-7000-8000-00000000002g"));
    }
}
