//! Font files (P0.44): the app admin uploads one, everyone's app loads it.
//!
//! 1. `start`: the app admin asks to upload `name` (`size`); the server checks the limits
//!    (10 MB; TTF, OTF, WOFF or WOFF2 by the file's ending, since browsers name font
//!    types differently: F-413, F-415) and returns a one-time Drive link.
//! 2. The app sends the file to that link; Drive answers with the file's id.
//! 3. `finish`: the server checks the file is this person's font upload, records it in
//!    `files` and adds it to `fonts` under its family name ("Amiri-Regular.ttf" gives
//!    "Amiri").
//! 4. `show`: the file, to anyone (a font is not private, and the app needs it before
//!    anyone signs in), cached for a year: an uploaded font never changes.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::photo::is_uuid;
use crate::{Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE};

pub const LIMIT: u64 = 10 * 1024 * 1024;
pub const FOLDER: [&str; 2] = ["Wameedh app", "Fonts"];
const PURPOSE: &str = "font";

/// The CSS format and the type a font is served with, from the file's ending.
pub fn format_of(name: &str) -> Option<(&'static str, &'static str)> {
    let ext = name.rsplit_once('.')?.1.to_ascii_lowercase();
    match ext.as_str() {
        "ttf" => Some(("truetype", "font/ttf")),
        "otf" => Some(("opentype", "font/otf")),
        "woff" => Some(("woff", "font/woff")),
        "woff2" => Some(("woff2", "font/woff2")),
        _ => None,
    }
}

/// The family name from the file's name: what comes before the style ("Amiri-Regular",
/// "NotoSans_Bold") with its words spaced ("NotoSans" gives "Noto Sans").
pub fn family_of(name: &str) -> String {
    let stem = name.rsplit_once('.').map(|(s, _)| s).unwrap_or(name);
    let base = stem.split(['-', '_']).next().unwrap_or(stem).trim();
    let mut out = String::new();
    let mut prev_lower = false;
    for c in base.chars() {
        if c.is_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
        out.push(c);
    }
    let out: String = out.chars().take(80).collect();
    if out.trim().is_empty() {
        "Font".into()
    } else {
        out
    }
}

pub fn accepted(name: &str, size: u64) -> Result<(&'static str, &'static str), Fail> {
    let f = format_of(name).ok_or(WRONG_TYPE)?;
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(f)
}

async fn may_upload(db: &Service, person: &str) -> Result<(), Fail> {
    let ok = db
        .json(
            db.request(reqwest::Method::POST, "rpc/uploads_fonts")
                .json(&json!({ "viewer": person })),
        )
        .await?;
    if ok == Value::Bool(true) {
        Ok(())
    } else {
        Err(NOT_ALLOWED)
    }
}

#[derive(Deserialize)]
pub struct Start {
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
    let (_, mime) = accepted(&s.name, s.size)?;
    may_upload(db, person).await?;
    let parent = drive.folder(&FOLDER).await?;
    let link = drive
        .upload_link(
            &s.name,
            mime,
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
    may_upload(db, person).await?;
    let file = drive.describe(&f.drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    let (format, mime) = accepted(&file.name, file.size())?;
    let row = db
        .json(
            db.request(reqwest::Method::POST, "files")
                .header("Prefer", "return=representation")
                .json(&json!({
                    "drive_id": file.id,
                    "name": file.name,
                    "mime": mime,
                    "size": file.size(),
                    "purpose": PURPOSE,
                    "owner": person,
                })),
        )
        .await?;
    let file_id = row[0]["id"].as_str().ok_or(SERVER)?.to_string();
    let family = family_of(&file.name);
    let font = db
        .json(
            db.request(reqwest::Method::POST, "fonts")
                .header("Prefer", "return=representation")
                .json(&json!({
                    "family": family,
                    "file": file_id,
                    "format": format,
                    "added_by": person,
                })),
        )
        .await;
    let font = match font {
        Ok(f) => f,
        Err(e) => {
            // No font without its row: the file is forgotten and leaves the Drive.
            let _ = db
                .json(db.request(reqwest::Method::DELETE, &format!("files?id=eq.{file_id}")))
                .await;
            return Err(e);
        }
    };
    let id = font[0]["id"].as_str().ok_or(SERVER)?.to_string();
    Ok(json!({ "font": id, "family": family }))
}

/// The font file and its type.
pub async fn show(
    drive: &Drive,
    db: &Service,
    font: &str,
) -> Result<(Vec<u8>, &'static str), Fail> {
    if !is_uuid(font) {
        return Err(Fail::new(404, "W-404"));
    }
    let v = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("fonts?id=eq.{font}&select=files(drive_id,name)"),
        ))
        .await?;
    let id = v[0]["files"]["drive_id"]
        .as_str()
        .ok_or(Fail::new(404, "W-404"))?;
    let name = v[0]["files"]["name"].as_str().unwrap_or_default();
    let (_, mime) = format_of(name).unwrap_or(("truetype", "font/ttf"));
    Ok((drive.download(id).await?, mime))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn families_come_from_the_file_name() {
        assert_eq!(family_of("Amiri-Regular.ttf"), "Amiri");
        assert_eq!(family_of("NotoSans_Bold.woff2"), "Noto Sans");
        assert_eq!(family_of("Rubik.otf"), "Rubik");
        assert_eq!(family_of("IBMPlexSans-Medium.ttf"), "IBMPlex Sans");
    }

    #[test]
    fn only_font_files_under_10_mb() {
        assert_eq!(accepted("Amiri.TTF", 2_400_000).unwrap().0, "truetype");
        assert_eq!(accepted("logo.png", 10).unwrap_err().code, "F-415");
        assert_eq!(accepted("big.woff2", LIMIT + 1).unwrap_err().code, "F-413");
    }
}
