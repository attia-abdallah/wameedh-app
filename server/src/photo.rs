//! The profile photo (P0.13, P0.19): start an upload, finish it, show it.
//!
//! 1. `start`: the person asks to upload `name` (`mime`, `size`); the server checks the
//!    limits (5 MB, JPG or PNG: F-413, F-415) and returns a one-time Drive link, with
//!    the person's id written on the file.
//! 2. The app sends the picture to that link; Drive answers with the file's id.
//! 3. `finish`: the server checks the file carries this person's id, makes the 256 px
//!    copy, records both, sets the profile's photo and trashes the ones before.
//! 4. `show`: the small copy, to a signed-in person (for now their own; others' with
//!    the People powers, phase 0).

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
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

    let row = db
        .json(
            db.request(reqwest::Method::POST, "files")
                .header("Prefer", "return=representation")
                .json(&json!({
                    "drive_id": file.id,
                    "thumb_drive_id": &thumb,
                    "name": file.name,
                    "mime": file.mime_type,
                    "size": file.size(),
                    "purpose": PURPOSE,
                    "owner": person,
                })),
        )
        .await?;
    let id = row[0]["id"].as_str().ok_or(SERVER)?.to_string();
    let set = db
        .json(
            db.request(reqwest::Method::PATCH, &format!("profiles?id=eq.{person}"))
                .json(&json!({ "photo": id })),
        )
        .await;
    if let Err(e) = set {
        // Not the person's photo after all: forgotten, so the caller clears it off the Drive.
        let _ = db
            .json(db.request(reqwest::Method::DELETE, &format!("files?id=eq.{id}")))
            .await;
        return Err(e);
    }

    // Every photo of theirs before this one leaves the Drive, also any left there by an
    // upload that couldn't be saved.
    let theirs = [("person", person), ("purpose", PURPOSE)];
    for old in drive.marked(&theirs).await.unwrap_or_default() {
        if old != file.id && old != thumb {
            drive.trash(&old).await;
        }
    }
    let _ = db
        .json(db.request(
            reqwest::Method::DELETE,
            &format!("files?owner=eq.{person}&purpose=eq.{PURPOSE}&id=neq.{id}"),
        ))
        .await;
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
pub(crate) const LARGE: u32 = 1600;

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

/// How long a pass to one file works: a long video, watched with a pause.
pub(crate) const PASS_SECONDS: u64 = 6 * 3600;
/// A player gets a part at a time, so a paused video doesn't hold a function open.
const PART: u64 = 8_000_000;

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

fn pass_key(secret: &str) -> ring::hmac::Key {
    // A key of its own, made from the service key, so there is no other secret to keep.
    let base = ring::hmac::Key::new(ring::hmac::HMAC_SHA256, secret.as_bytes());
    let own = ring::hmac::sign(&base, b"wameedh media pass");
    ring::hmac::Key::new(ring::hmac::HMAC_SHA256, own.as_ref())
}

/// "expiry.signature" for one picture or video.
pub(crate) fn sign_pass(secret: &str, item: &str, until: u64) -> String {
    let tag = ring::hmac::sign(&pass_key(secret), format!("{item}.{until}").as_bytes());
    format!("{until}.{}", URL_SAFE_NO_PAD.encode(tag))
}

pub(crate) fn pass_holds(secret: &str, item: &str, pass: &str, now: u64) -> bool {
    let Some((until, tag)) = pass.split_once('.') else {
        return false;
    };
    let (Ok(at), Ok(tag)) = (until.parse::<u64>(), URL_SAFE_NO_PAD.decode(tag)) else {
        return false;
    };
    at >= now
        && ring::hmac::verify(&pass_key(secret), format!("{item}.{at}").as_bytes(), &tag).is_ok()
}

/// "bytes=5-" as the part a player gets: at most `PART` from where it asks.
fn part_of(range: Option<&str>) -> String {
    let (from, to) = range
        .and_then(|r| r.strip_prefix("bytes="))
        .and_then(|r| r.split_once('-'))
        .map_or((0, None), |(a, b)| (a.parse().unwrap_or(0), b.parse().ok()));
    let most = u64::saturating_add(from, PART - 1);
    format!("bytes={from}-{}", to.unwrap_or(most).clamp(from, most))
}

/// A pass to the original file, for a player or a download, which can't send who is asking
/// (P5.04): given only to whoever sees it now, for this one file, for a few hours.
pub async fn give_pass(db: &Service, viewer: Option<&str>, item: &str) -> Result<Value, Fail> {
    if !is_uuid(item) {
        return Err(NOT_ALLOWED);
    }
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/media_original")
                .json(&json!({ "viewer": viewer, "item": item })),
        )
        .await?;
    v.as_str().ok_or(Fail::new(404, "W-404"))?;
    let secret = std::env::var("SUPABASE_SERVICE_KEY").map_err(|_| crate::SERVER)?;
    Ok(json!({ "pass": sign_pass(&secret, item, now() + PASS_SECONDS) }))
}

/// The original with a pass: a part of it to play, or all of it to save with its own name.
pub async fn open_original(
    client: &reqwest::Client,
    db: &Service,
    item: &str,
    pass: &str,
    range: Option<&str>,
    save: bool,
) -> Result<(reqwest::Response, Option<String>), Fail> {
    let secret = std::env::var("SUPABASE_SERVICE_KEY").map_err(|_| crate::SERVER)?;
    if !is_uuid(item) || !pass_holds(&secret, item, pass, now()) {
        return Err(NOT_ALLOWED);
    }
    let v = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("media_items?id=eq.{item}&select=files(drive_id,name)"),
        ))
        .await?;
    let file = &v[0]["files"];
    let id = file["drive_id"].as_str().ok_or(Fail::new(404, "W-404"))?;
    let drive = Drive::connect(client).await?;
    if save {
        let name = file["name"].as_str().unwrap_or("Wameedh").to_string();
        Ok((drive.open(id, range).await?, Some(name)))
    } else {
        Ok((drive.open(id, Some(&part_of(range))).await?, None))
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
    fn a_pass_is_for_one_file_and_a_few_hours() {
        let pass = sign_pass("key", "a", 100);
        assert!(pass_holds("key", "a", &pass, 100));
        assert!(!pass_holds("key", "a", &pass, 101));
        assert!(!pass_holds("key", "b", &pass, 50));
        assert!(!pass_holds("other", "a", &pass, 50));
        // A later end written over it doesn't match what was signed.
        let longer = format!("999.{}", pass.split_once('.').unwrap().1);
        assert!(!pass_holds("key", "a", &longer, 50));
        assert!(!pass_holds("key", "a", "", 50));
    }

    #[test]
    fn a_player_gets_a_part_at_a_time() {
        assert_eq!(part_of(None), "bytes=0-7999999");
        assert_eq!(part_of(Some("bytes=0-")), "bytes=0-7999999");
        assert_eq!(part_of(Some("bytes=0-1")), "bytes=0-1");
        assert_eq!(
            part_of(Some("bytes=8000000-99000000")),
            "bytes=8000000-15999999"
        );
        assert_eq!(part_of(Some("bytes=9-3")), "bytes=9-9");
    }

    #[test]
    fn person_ids_are_checked_before_any_query() {
        assert!(is_uuid("00000000-0000-7000-8000-000000000021"));
        assert!(!is_uuid("x&select=*"));
        assert!(!is_uuid("00000000-0000-7000-8000-00000000002g"));
    }
}
