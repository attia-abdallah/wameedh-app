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

/// Records the photo. Refused, the caller takes the file off the Drive; after any other
/// failure the app asks again with the same file.
pub async fn finish(drive: &Drive, db: &Service, person: &str, f: &Finish) -> Result<Value, Fail> {
    let file = drive.describe(&f.drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    let mut copy = None;
    let done = record(drive, db, person, f, &file, &mut copy).await;
    if done.is_err()
        && let Some(c) = copy
    {
        // Asked again, the copy is made again.
        drive.trash(&c).await;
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
pub struct FromLink {
    pub item: String,
    /// "https://…/uno.jpg", or a file shared on Google Drive.
    pub url: String,
}

/// The photo a sheet gives as a link (P9.10): brought here, kept on the club's Drive as if it
/// had been sent, and recorded.
pub async fn from_link(
    drive: &Drive,
    db: &Service,
    person: &str,
    l: &FromLink,
) -> Result<Value, Fail> {
    let code = place(db, person, Some(&l.item)).await?;
    let (bytes, ending, mime) = picture(fetch(&l.url).await?)?;
    let name = file_name(&code, &format!("x.{ending}"));
    let folder = drive.folder(&["Wameedh app", "Logistics"]).await?;
    let props = json!({ "person": person, "purpose": PURPOSE, "item": l.item });
    let id = drive
        .upload_small(&name, mime, &folder, props, bytes)
        .await?;
    let sent = Finish {
        drive_id: id.clone(),
        thumb: None,
        item: None,
    };
    let done = finish(drive, db, person, &sent).await;
    if done.is_err() {
        drive.discard(db, person, &id).await;
    }
    done
}

/// The bytes at a public address: https only, 25 MB at most, never this network's own.
pub(crate) async fn fetch(url: &str) -> Result<Vec<u8>, Fail> {
    let first = shared_file(reqwest::Url::parse(url).map_err(|_| BAD_REQUEST)?);
    if !public(&first) {
        return Err(BAD_REQUEST);
    }
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::custom(|a| {
            if a.previous().len() < 5 && public(a.url()) {
                a.follow()
            } else {
                a.stop()
            }
        }))
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|_| crate::SERVER)?;
    let mut res = client.get(first).send().await.map_err(|_| NO_PHOTO)?;
    if !res.status().is_success() {
        return Err(NO_PHOTO);
    }
    let mut bytes = Vec::new();
    while let Some(part) = res.chunk().await.map_err(|_| NO_PHOTO)? {
        if (bytes.len() + part.len()) as u64 > LIMIT {
            return Err(TOO_BIG);
        }
        bytes.extend_from_slice(&part);
    }
    Ok(bytes)
}

/// Nothing at the link: gone, private, or not answering.
const NO_PHOTO: Fail = Fail::new(422, "F-404");

/// A Google Drive link opens a page around the file; this is the file.
fn shared_file(url: reqwest::Url) -> reqwest::Url {
    if url.host_str() != Some("drive.google.com") {
        return url;
    }
    let in_path = url
        .path()
        .split_once("/d/")
        .and_then(|(_, r)| r.split('/').next())
        .map(str::to_string);
    let in_query = || {
        url.query_pairs()
            .find(|(k, _)| k == "id")
            .map(|(_, v)| v.into_owned())
    };
    in_path
        .or_else(in_query)
        .and_then(|id| {
            reqwest::Url::parse_with_params(
                "https://drive.google.com/uc",
                [("export", "download"), ("id", &id)],
            )
            .ok()
        })
        .unwrap_or(url)
}

fn public(url: &reqwest::Url) -> bool {
    use std::net::{IpAddr, ToSocketAddrs};
    let outside = |ip: IpAddr| match ip.to_canonical() {
        IpAddr::V4(v) => {
            let [a, b, ..] = v.octets();
            !(v.is_private()
                || v.is_loopback()
                || v.is_link_local()
                || v.is_unspecified()
                || v.is_broadcast()
                || v.is_multicast()
                || a == 0
                || (a == 100 && (64..128).contains(&b)))
        }
        IpAddr::V6(v) => {
            !(v.is_loopback()
                || v.is_unspecified()
                || v.is_multicast()
                || (v.segments()[0] & 0xfe00) == 0xfc00
                || (v.segments()[0] & 0xffc0) == 0xfe80)
        }
    };
    // A name, not a number: a sheet's links are web pages.
    url.scheme() == "https"
        && url.port_or_known_default() == Some(443)
        && url
            .domain()
            .and_then(|d| (d, 443).to_socket_addrs().ok())
            .is_some_and(|mut all| all.all(|a| outside(a.ip())))
}

/// What the bytes are, by themselves. The web's own WebP is kept as a JPEG, as the app
/// takes JPG, PNG and HEIC.
fn picture(bytes: Vec<u8>) -> Result<(Vec<u8>, &'static str, &'static str), Fail> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        return Ok((bytes, "jpg", "image/jpeg"));
    }
    if bytes.starts_with(b"\x89PNG\r\n") {
        return Ok((bytes, "png", "image/png"));
    }
    if bytes.get(4..8) == Some(b"ftyp")
        && matches!(
            bytes.get(8..12),
            Some(b"heic" | b"heix" | b"mif1" | b"msf1")
        )
    {
        return Ok((bytes, "heic", "image/heic"));
    }
    if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        return Ok((crate::drive::small_jpeg(&bytes, 2000)?, "jpg", "image/jpeg"));
    }
    Err(WRONG_TYPE)
}

#[derive(Deserialize)]
pub struct Leave {
    pub drive_id: String,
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
    fn a_link_leads_outside_and_to_a_picture() {
        let url = |s: &str| reqwest::Url::parse(s).unwrap();
        for no in [
            "http://example.com/uno.jpg",
            "https://127.0.0.1/uno.jpg",
            "https://localhost/uno.jpg",
            "https://[::1]/uno.jpg",
            "https://example.com:8443/uno.jpg",
            "file:///etc/passwd",
        ] {
            assert!(!public(&url(no)), "{no}");
        }
        let id = "https://drive.google.com/uc?export=download&id=1aB_c";
        assert_eq!(
            shared_file(url(
                "https://drive.google.com/file/d/1aB_c/view?usp=sharing"
            ))
            .as_str(),
            id
        );
        assert_eq!(
            shared_file(url("https://drive.google.com/open?id=1aB_c")).as_str(),
            id
        );
        assert_eq!(
            shared_file(url("https://example.com/d/x")).as_str(),
            "https://example.com/d/x"
        );
        assert_eq!(picture(vec![0xff, 0xd8, 0xff, 0]).unwrap().1, "jpg");
        assert_eq!(picture(b"<html>".to_vec()).unwrap_err(), WRONG_TYPE);
    }

    #[test]
    fn a_photo_is_named_after_its_item() {
        assert_eq!(file_name("MCU-001", "uno front.JPG"), "MCU-001.jpg");
        assert_eq!(file_name("A/B-1", "x.heic"), "AB-1.heic");
        assert_eq!(file_name("", "uno.PNG"), "New item.png");
    }
}
