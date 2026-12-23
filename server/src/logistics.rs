//! An item's photo in the inventory (P9.01): `start` gives a one-time link into the club
//! Drive's Logistics folder, `finish` stores its small copy and records both, `remove` takes
//! it away, `small_copy` and `original` answer it. The one before goes to the Drive's trash,
//! and so does one that is refused or left behind: nothing stays there that no item has. A new
//! item's photo (P9.03) is sent before the item exists: `finish` is told which one it became.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::media::{kind, mime, small};
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, Service, TOO_BIG, WRONG_TYPE};

const PURPOSE: &str = "item_photo";
/// The app counts a megabyte as 1,000,000 bytes, as phones show it.
pub const LIMIT: u64 = 25_000_000;

/// JPG, PNG or HEIC by the file's ending (phones often send HEIC with no type), 25 MB at most.
pub fn accepted(name: &str, size: u64) -> Result<(), Fail> {
    if kind(name) != Some("picture") {
        return Err(WRONG_TYPE);
    }
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(())
}

/// The item's code, when `person` may change its photo; empty before there is an item.
async fn place(db: &Service, person: &str, item: Option<&str>) -> Result<String, Fail> {
    if item.is_some_and(|i| !is_uuid(i)) {
        return Err(BAD_REQUEST);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/item_photo_place")
                .json(&json!({ "viewer": person, "item": item })),
        )
        .await?;
    v.as_str().map(str::to_string).ok_or(NOT_ALLOWED)
}

/// "MCU-001.jpg": named after the item, as P9.10 finds photos.
fn file_name(code: &str, sent: &str) -> String {
    let code: String = code
        .chars()
        .filter(|c| !c.is_control() && !"/\\".contains(*c))
        .collect();
    let ext = sent
        .rsplit_once('.')
        .map_or("jpg".into(), |(_, e)| e.to_lowercase());
    if code.is_empty() {
        return format!("New item.{ext}");
    }
    format!("{code}.{ext}")
}

#[derive(Deserialize)]
pub struct Start {
    /// None for an item being added.
    #[serde(default)]
    pub item: Option<String>,
    pub name: String,
    pub size: u64,
}

pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    accepted(&s.name, s.size)?;
    let code = place(db, person, s.item.as_deref()).await?;
    let folder = drive.folder(&["Wameedh app", "Logistics"]).await?;
    let link = drive
        .upload_link(
            &file_name(&code, &s.name),
            mime(&s.name),
            s.size,
            &folder,
            match &s.item {
                Some(item) => json!({ "person": person, "purpose": PURPOSE, "item": item }),
                None => json!({ "person": person, "purpose": PURPOSE }),
            },
            origin,
        )
        .await?;
    Ok(json!({ "upload_url": link }))
}

/// Records the photo (or none), and sends the one before to the trash.
async fn set(
    drive: &Drive,
    db: &Service,
    person: &str,
    item: &str,
    file: Value,
) -> Result<Value, Fail> {
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/item_photo_set")
                .json(&json!({ "viewer": person, "item": item, "file": file })),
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
    Ok(json!({ "photo": v["photo"] }))
}

#[derive(Deserialize)]
pub struct Finish {
    pub drive_id: String,
    /// The small copy the device made, a JPEG in base64.
    #[serde(default)]
    pub thumb: Option<String>,
    /// The item it is for, when the file was sent before the item was there.
    #[serde(default)]
    pub item: Option<String>,
}

/// The photo this person sent for an item, whatever Drive says of any other file.
async fn sent(drive: &Drive, person: &str, id: &str) -> Result<crate::drive::DriveFile, Fail> {
    let file = drive.describe(id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    Ok(file)
}

/// Records the photo. Refused for good, the file and its small copy go to the trash; after
/// any other failure the app asks again with the same file.
pub async fn finish(drive: &Drive, db: &Service, person: &str, f: &Finish) -> Result<Value, Fail> {
    let file = sent(drive, person, &f.drive_id).await?;
    let mut copy = None;
    let done = record(drive, db, person, f, &file, &mut copy).await;
    if let Err(e) = &done {
        // Asked again, the copy is made again.
        if let Some(c) = copy {
            drive.trash(&c).await;
        }
        if (400..500).contains(&e.status) {
            let _ = let_go(drive, db, &file.id).await;
        }
    }
    done
}

async fn record(
    drive: &Drive,
    db: &Service,
    person: &str,
    f: &Finish,
    file: &crate::drive::DriveFile,
    copy: &mut Option<String>,
) -> Result<Value, Fail> {
    accepted(&file.name, file.size())?;
    let item = file.prop("item").or(f.item.as_deref()).ok_or(BAD_REQUEST)?;
    let code = place(db, person, Some(item)).await?;
    let bytes = small(
        drive,
        &file.id,
        &file.mime_type,
        file.size(),
        f.thumb.as_deref(),
    )
    .await;
    if let Some(bytes) = bytes {
        let folder = drive
            .folder(&["Wameedh app", "Logistics", "Small copies"])
            .await?;
        *copy = Some(
            drive
                .upload_small(
                    &format!("{}.jpg", file.id),
                    "image/jpeg",
                    &folder,
                    json!({ "purpose": PURPOSE, "copy_of": file.id }),
                    bytes,
                )
                .await?,
        );
    }
    set(
        drive,
        db,
        person,
        item,
        json!({ "drive_id": file.id, "thumb": copy, "name": file_name(&code, &file.name),
            "mime": file.mime_type, "size": file.size() }),
    )
    .await
}

#[derive(Deserialize)]
pub struct Leave {
    pub drive_id: String,
}

/// The form was closed without adding the item: the photo sent for it goes to the trash.
/// One an item has already is left alone.
pub async fn leave(drive: &Drive, db: &Service, person: &str, l: &Leave) -> Result<Value, Fail> {
    let file = sent(drive, person, &l.drive_id).await?;
    let_go(drive, db, &file.id).await?;
    Ok(json!({}))
}

/// To the trash, unless an item has it.
async fn let_go(drive: &Drive, db: &Service, id: &str) -> Result<(), Fail> {
    let known = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("files?drive_id=eq.{id}&select=id"),
        ))
        .await?;
    if known.as_array().is_some_and(Vec::is_empty) {
        drive.trash(id).await;
    }
    Ok(())
}

#[derive(Deserialize)]
pub struct Remove {
    pub item: String,
}

/// Takes the photo away.
pub async fn remove(drive: &Drive, db: &Service, person: &str, r: &Remove) -> Result<Value, Fail> {
    if !is_uuid(&r.item) {
        return Err(BAD_REQUEST);
    }
    set(drive, db, person, &r.item, Value::Null).await
}

/// Where the photo is, when `viewer` has the inventory power.
async fn file(db: &Service, viewer: &str, item: &str) -> Result<Value, Fail> {
    if !is_uuid(item) {
        return Err(NOT_ALLOWED);
    }
    db.json(
        db.request(reqwest::Method::POST, "rpc/item_photo_file")
            .json(&json!({ "viewer": viewer, "item": item })),
    )
    .await
}

const NONE: Fail = Fail::new(404, "W-404");

pub async fn small_copy(
    drive: &Drive,
    db: &Service,
    viewer: &str,
    item: &str,
) -> Result<Vec<u8>, Fail> {
    let f = file(db, viewer, item).await?;
    drive.download(f["thumb"].as_str().ok_or(NONE)?).await
}

/// The photo as it was sent, to keep; its name with it.
pub async fn original(
    drive: &Drive,
    db: &Service,
    viewer: &str,
    item: &str,
) -> Result<(reqwest::Response, String), Fail> {
    let f = file(db, viewer, item).await?;
    let name = f["name"].as_str().unwrap_or("Wameedh.jpg").to_string();
    Ok((
        drive.open(f["file"].as_str().ok_or(NONE)?, None).await?,
        name,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_is_a_jpg_png_or_heic_up_to_25_mb() {
        assert!(accepted("uno-front.JPG", 25_000_000).is_ok());
        assert!(accepted("IMG_4390.heic", 5).is_ok());
        assert_eq!(accepted("uno.png", 25_000_001), Err(TOO_BIG));
        assert_eq!(accepted("uno.png", 0), Err(TOO_BIG));
        assert_eq!(accepted("uno.pdf", 5), Err(WRONG_TYPE));
        assert_eq!(accepted("uno.mp4", 5), Err(WRONG_TYPE));
    }

    #[test]
    fn a_photo_is_named_after_its_item() {
        assert_eq!(file_name("MCU-001", "uno front.JPG"), "MCU-001.jpg");
        assert_eq!(file_name("A/B-1", "x.heic"), "AB-1.heic");
        assert_eq!(file_name("", "uno.PNG"), "New item.png");
    }
}
