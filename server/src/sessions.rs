//! A session's files (P1.15, P1.07): those attached to it, and the pictures and videos in its
//! text. Whoever writes the sessions' content sends them, into the workshop's own folder on
//! the club's Drive; the app's upload limits (P5.14) hold for pictures and videos, 100 MB
//! for anything else.
//!
//! A picture in a text is shown by a smaller copy, a GIF as it was sent, so it moves; any
//! other file is opened with a pass. Those no session has any more go to the Drive's trash.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::{ask, file_name};
use crate::drive::{Drive, small_jpeg};
use crate::photo::{PASS_SECONDS, is_uuid, now, pass_holds, sign_pass};
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE, env, json_response,
    origin_of, query_param, signed_in, stream_response,
};

const PURPOSE: &str = "session_file";
const GONE: Fail = Fail::new(404, "W-404");
/// The app counts a megabyte as 1,000,000 bytes, as phones show it.
const LIMIT: u64 = 100_000_000;
/// A picture in a text is copied here, so it has a limit whatever the app admin chose.
const PICTURE: u64 = 25_000_000;
/// The copy's longest side: twice the widest it is shown.
const COPY: u32 = 1600;

/// Whether a file may be sent. `most`: what the app admin allows for pictures and for videos.
pub(crate) fn accepted(mime: &str, size: u64, in_text: bool, most: &Value) -> Result<(), Fail> {
    let picture = mime.starts_with("image/");
    let video = mime.starts_with("video/");
    if in_text && !video && !is_shown(mime) {
        return Err(WRONG_TYPE);
    }
    let limit = match (picture, video) {
        (true, _) => {
            let own = most["pictures"].as_u64().unwrap_or(u64::MAX);
            if in_text { own.min(PICTURE) } else { own }
        }
        (_, true) => most["videos"].as_u64().unwrap_or(u64::MAX),
        _ => LIMIT,
    };
    if size == 0 || size > limit {
        return Err(TOO_BIG);
    }
    Ok(())
}

/// The pictures a text shows.
fn is_shown(mime: &str) -> bool {
    matches!(
        mime,
        "image/jpeg" | "image/png" | "image/webp" | "image/gif"
    )
}

/// The workshop's name and the limits, when `person` may write its sessions' content.
async fn place(db: &Service, person: &str, workshop: &str) -> Result<(String, Value), Fail> {
    if !is_uuid(workshop) {
        return Err(BAD_REQUEST);
    }
    let v = ask(
        db,
        "session_file_place",
        json!({ "viewer": person, "workshop": workshop }),
    )
    .await?;
    let name = v["name"].as_str().ok_or(NOT_ALLOWED)?.to_string();
    Ok((name, v))
}

/// `Workshops/{workshop}/Sessions/Session {n}`.
async fn folder(drive: &Drive, workshop: &str, name: &str, n: u32) -> Result<String, Fail> {
    let of = drive.workshop_folder(workshop, name).await?;
    let all = drive
        .own_folder(&of, "sessions_of", workshop, "Sessions")
        .await?;
    let n = n.clamp(1, 999);
    drive
        .own_folder(&all, "session", &n.to_string(), &format!("Session {n}"))
        .await
}

#[derive(Deserialize)]
pub struct Start {
    pub workshop: String,
    /// The session's number in the list, for its folder.
    pub n: u32,
    pub name: String,
    #[serde(default)]
    pub mime: String,
    pub size: u64,
    /// A picture or a video in the text, rather than a file attached.
    #[serde(default)]
    pub in_text: bool,
}

pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    let (name, most) = place(db, person, &s.workshop).await?;
    accepted(&s.mime, s.size, s.in_text, &most)?;
    let folder = folder(drive, &s.workshop, &name, s.n).await?;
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
            json!({ "person": person, "purpose": PURPOSE, "content_of": s.workshop,
                "in_text": if s.in_text { "1" } else { "0" } }),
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
struct FromLink {
    workshop: String,
    n: u32,
    url: String,
}

#[derive(Deserialize)]
struct Tidy {
    workshop: String,
    /// Taken off a session, or sent and never saved with one.
    #[serde(default)]
    files: Vec<String>,
}

/// What `complete` is asked about sessions' files: one that was sent, a picture brought from
/// a link, or those no session has any more.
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
        "session_file_link" => {
            let l: FromLink = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            from_link(client, db, person, &l).await
        }
        "session_files_tidy" => {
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
    let workshop = file.prop("content_of").unwrap_or_default().to_string();
    let in_text = file.prop("in_text") == Some("1");
    let (name, most) = place(db, person, &workshop).await?;
    accepted(&file.mime_type, file.size(), in_text, &most)?;
    let mut thumb = None;
    if in_text && is_shown(&file.mime_type) {
        let copy = small_jpeg(&drive.download(&file.id).await?, COPY)?;
        let of = drive.workshop_folder(&workshop, &name).await?;
        thumb = Some(
            drive
                .upload_small(
                    &format!("In a text-{COPY}.jpg"),
                    "image/jpeg",
                    &of,
                    json!({ "purpose": PURPOSE, "copy_of": file.id }),
                    copy,
                )
                .await?,
        );
    }
    let v = ask(
        db,
        "session_file_add",
        json!({ "viewer": person, "workshop": workshop, "file": { "drive_id": file.id,
            "thumb": thumb, "name": file.name, "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "file": v.as_str().ok_or(NOT_ALLOWED)? }))
}

/// What the picture is, by its own bytes.
pub fn picture(bytes: &[u8]) -> Result<(&'static str, &'static str), Fail> {
    if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Ok(("jpg", "image/jpeg"))
    } else if bytes.starts_with(b"\x89PNG\r\n") {
        Ok(("png", "image/png"))
    } else if bytes.starts_with(b"GIF8") {
        Ok(("gif", "image/gif"))
    } else if bytes.starts_with(b"RIFF") && bytes.get(8..12) == Some(b"WEBP") {
        Ok(("webp", "image/webp"))
    } else {
        Err(WRONG_TYPE)
    }
}

/// "Add a picture, from a link": brought here and kept on the club's Drive as if it had been
/// sent, so the text doesn't lose it with the page it came from.
async fn from_link(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    l: &FromLink,
) -> Result<Value, Fail> {
    let (name, most) = place(db, person, &l.workshop).await?;
    let bytes = crate::logistics::fetch(&l.url).await?;
    let (ext, mime) = picture(&bytes)?;
    accepted(mime, bytes.len() as u64, true, &most)?;
    let drive = Drive::connect(client).await?;
    let folder = folder(&drive, &l.workshop, &name, l.n).await?;
    let props = json!({ "person": person, "purpose": PURPOSE, "content_of": l.workshop,
        "in_text": "1" });
    let id = drive
        .upload_small(&format!("Picture.{ext}"), mime, &folder, props, bytes)
        .await?;
    let done = finish(&drive, db, person, &id).await;
    if done.is_err() {
        drive.discard(db, person, &id).await;
    }
    let mut v = done?;
    v["gif"] = json!(mime == "image/gif");
    Ok(v)
}

#[derive(Deserialize)]
struct Of {
    id: String,
    file: String,
    #[serde(default)]
    thumb: Option<String>,
}

/// One the Drive doesn't take now goes the next time.
async fn tidy(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    t: &Tidy,
) -> Result<Value, Fail> {
    if !is_uuid(&t.workshop) || t.files.len() > 100 || !t.files.iter().all(|f| is_uuid(f)) {
        return Err(BAD_REQUEST);
    }
    let step = async |files: &[String], gone: bool| {
        let v = ask(
            db,
            "session_files_unused",
            json!({ "viewer": person, "workshop": t.workshop, "files": files, "gone": gone }),
        )
        .await?;
        if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
    };
    let unused: Vec<Of> =
        serde_json::from_value(step(&t.files, false).await?).map_err(|_| SERVER)?;
    if unused.is_empty() {
        return Ok(json!({ "tidy": true }));
    }
    let drive = Drive::connect(client).await?;
    let mut went = Vec::new();
    for some in unused.chunks(10) {
        let sent = some.iter().map(async |f| {
            let ok = drive.trash(&f.file).await;
            if let Some(t) = f.thumb.as_ref().filter(|_| ok) {
                drive.trash(t).await;
            }
            ok.then(|| f.id.clone())
        });
        let sent = futures_util::future::join_all(sent).await;
        went.extend(sent.into_iter().flatten());
    }
    step(&went, true).await?;
    Ok(json!({ "tidy": went.len() == unused.len() }))
}

/// What a pass is signed for: never the same as another file's.
fn signed_for(file: &str) -> String {
    format!("{PURPOSE} {file}")
}

/// `/api/photo?session_file=<id>`: `&size=text` (or `still`, a GIF that doesn't move) the
/// picture as a text shows it; without a size a pass, and `&pass=...` the file itself. Only a
/// video is played from there: anything else is saved, never shown inside the app's address.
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
    if let Some(pass) = query_param(req, "pass") {
        let secret = env("SUPABASE_SERVICE_KEY")?;
        if !pass_holds(&secret, &signed_for(file), &pass, now()) {
            return Err(NOT_ALLOWED);
        }
        let v = db
            .json(db.request(
                reqwest::Method::GET,
                &format!("files?id=eq.{file}&purpose=eq.{PURPOSE}&select=drive_id,name,mime"),
            ))
            .await?;
        let id = v[0]["drive_id"].as_str().ok_or(GONE)?;
        let name = v[0]["name"].as_str().unwrap_or("File");
        let plays = v[0]["mime"]
            .as_str()
            .is_some_and(|m| m.starts_with("video/"))
            && query_param(req, "save").is_none();
        let range = req.headers().get("range").and_then(|v| v.to_str().ok());
        let from = Drive::connect(client).await?.open(id, range).await?;
        return stream_response(from, (!plays).then_some(name), origin.as_deref())
            .map_err(|_| SERVER);
    }
    let person = signed_in(req, client).await?;
    let v = ask(
        db,
        "session_file_opens",
        json!({ "viewer": person, "file": file }),
    )
    .await?;
    let id = v["file"].as_str().ok_or(GONE)?;
    let Some(size) = query_param(req, "size") else {
        let secret = env("SUPABASE_SERVICE_KEY")?;
        let pass = sign_pass(&secret, &signed_for(file), now() + PASS_SECONDS);
        return json_response(200, json!({ "pass": pass }), origin.as_deref()).map_err(|_| SERVER);
    };
    let copy = v["thumb"].as_str().ok_or(GONE)?;
    let moves = v["mime"] == "image/gif" && size != "still";
    let from = Drive::connect(client)
        .await?
        .open(if moves { id } else { copy }, None)
        .await?;
    stream_response(from, None, origin.as_deref()).map_err(|_| SERVER)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_limits_hold_for_pictures_and_videos() {
        let none = json!({});
        let some = json!({ "pictures": 5_000_000, "videos": 100_000_000 });
        assert!(accepted("application/zip", LIMIT, false, &some).is_ok());
        assert_eq!(
            accepted("application/zip", LIMIT + 1, false, &none),
            Err(TOO_BIG)
        );
        assert_eq!(accepted("", 0, false, &none), Err(TOO_BIG));
        assert!(accepted("video/mp4", 640_000_000, false, &none).is_ok());
        assert_eq!(
            accepted("video/quicktime", 640_000_000, false, &some),
            Err(TOO_BIG)
        );
        assert_eq!(accepted("image/png", 5_000_001, true, &some), Err(TOO_BIG));
        assert!(accepted("image/png", PICTURE, true, &none).is_ok());
        assert_eq!(
            accepted("image/png", PICTURE + 1, true, &none),
            Err(TOO_BIG)
        );
    }

    #[test]
    fn a_text_shows_pictures_and_videos_only() {
        let none = json!({});
        for yes in ["image/gif", "image/webp", "video/mp4"] {
            assert!(accepted(yes, 5, true, &none).is_ok(), "{yes}");
        }
        for no in ["image/heic", "image/svg+xml", "application/pdf", ""] {
            assert_eq!(accepted(no, 5, true, &none), Err(WRONG_TYPE), "{no}");
        }
        assert!(accepted("image/heic", 5, false, &none).is_ok());
    }

    #[test]
    fn a_picture_is_known_by_its_bytes() {
        assert_eq!(picture(b"GIF89a..."), Ok(("gif", "image/gif")));
        assert_eq!(picture(b"RIFF1234WEBPVP8 "), Ok(("webp", "image/webp")));
        assert_eq!(picture(b"<html>"), Err(WRONG_TYPE));
    }

    #[test]
    fn another_files_pass_opens_none_of_these() {
        let pass = sign_pass("key", "contact_file a", 100);
        assert!(!pass_holds("key", &signed_for("a"), &pass, 50));
    }
}
