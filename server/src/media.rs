//! Pictures and videos in Media (P5.02).
//!
//! 1. `start`: someone who edits pictures asks to upload `name` into an album; the database
//!    says whether they may, and the club's limits (F-413, F-415), and the server returns a
//!    one-time Drive link into the album's folder (a workshop's: Media, then its session;
//!    a folder's: Media, Folders, then its way down).
//! 2. The app sends the file to that link; Drive answers with the file's id.
//! 3. `finish`: the server checks the file is this person's, for that album, within the
//!    limits, stores its small copy and adds it to the album.
//!
//! `delete` (P5.17) sends pictures' files to the Drive's trash, then takes them off their album.

use base64::Engine;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::{Drive, small_jpeg};
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE};

const PURPOSE: &str = "media";
/// The small copy's longest side: sharp on a phone's three columns and PC's six.
const SMALL: u32 = 640;
/// Above this the server doesn't open an original to shrink it itself.
const OPENED: u64 = 30_000_000;

/// "picture" or "video", by the file's ending: phones often send no type for HEIC and MOV.
pub fn kind(name: &str) -> Option<&'static str> {
    let ext = name.rsplit_once('.')?.1.to_lowercase();
    match ext.as_str() {
        "jpg" | "jpeg" | "png" | "heic" | "heif" => Some("picture"),
        "mp4" | "mov" => Some("video"),
        _ => None,
    }
}

pub(crate) fn mime(name: &str) -> &'static str {
    let ext = name.rsplit_once('.').map(|(_, e)| e.to_lowercase());
    match ext.as_deref() {
        Some("png") => "image/png",
        Some("heic") => "image/heic",
        Some("heif") => "image/heif",
        Some("mp4") => "video/mp4",
        Some("mov") => "video/quicktime",
        _ => "image/jpeg",
    }
}

#[derive(Deserialize)]
struct Step {
    id: String,
    name: String,
}

/// The album as the database gives it, when this person may add to it.
#[derive(Deserialize)]
struct Place {
    #[serde(default)]
    workshop: Option<String>,
    name: String,
    /// The session's number.
    #[serde(default)]
    n: Option<u32>,
    /// A folder of Media: from the outermost down to itself.
    #[serde(default)]
    path: Vec<Step>,
    #[serde(default)]
    pictures_limit: Option<u64>,
    #[serde(default)]
    videos_limit: Option<u64>,
}

impl Place {
    fn accepted(&self, name: &str, size: u64) -> Result<&'static str, Fail> {
        let kind = kind(name).ok_or(WRONG_TYPE)?;
        let limit = match kind {
            "video" => self.videos_limit,
            _ => self.pictures_limit,
        };
        if size == 0 || limit.is_some_and(|l| size > l) {
            return Err(TOO_BIG);
        }
        Ok(kind)
    }

    async fn folder(&self, drive: &Drive) -> Result<String, Fail> {
        match &self.workshop {
            Some(id) => {
                let of = drive.workshop_folder(id, &self.name).await?;
                match self.n {
                    Some(n) => {
                        drive
                            .folder_in(&of, &["Media", &format!("Session {n}")])
                            .await
                    }
                    None => drive.folder_in(&of, &["Media"]).await,
                }
            }
            None if self.path.is_empty() => {
                drive.folder(&["Wameedh app", "Media", &self.name]).await
            }
            // Each found by its id: a renamed one stays the same folder.
            None => {
                let mut at = drive.folder(&["Wameedh app", "Media", "Folders"]).await?;
                for step in &self.path {
                    at = drive
                        .own_folder(&at, "folder", &step.id, &step.name)
                        .await?;
                }
                Ok(at)
            }
        }
    }
}

async fn place(db: &Service, person: &str, album: &str, session: &str) -> Result<Place, Fail> {
    if !is_uuid(album) || !(session.is_empty() || is_uuid(session)) {
        return Err(BAD_REQUEST);
    }
    let session = (!session.is_empty()).then_some(session);
    let v = db
        .json(
            db.request(reqwest::Method::POST, "rpc/media_upload")
                .json(&json!({ "viewer": person, "album": album, "session": session })),
        )
        .await?;
    if v.is_null() {
        return Err(NOT_ALLOWED);
    }
    serde_json::from_value(v).map_err(|_| SERVER)
}

#[derive(Deserialize)]
pub struct Start {
    pub album: String,
    #[serde(default)]
    pub session: Option<String>,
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
    let session = s.session.as_deref().unwrap_or_default();
    let p = place(db, person, &s.album, session).await?;
    p.accepted(&s.name, s.size)?;
    let parent = p.folder(drive).await?;
    let name: String = s
        .name
        .chars()
        .filter(|c| !c.is_control() && !"/\\".contains(*c))
        .collect();
    let link = drive
        .upload_link(
            &name,
            mime(&s.name),
            s.size,
            &parent,
            json!({ "person": person, "purpose": PURPOSE, "album": s.album, "session": session }),
            origin,
        )
        .await?;
    Ok(json!({ "upload_url": link }))
}

#[derive(Deserialize)]
pub struct Finish {
    pub drive_id: String,
    #[serde(default)]
    pub seconds: Option<u32>,
    /// The small copy the device made, a JPEG in base64.
    #[serde(default)]
    pub thumb: Option<String>,
    #[serde(default)]
    pub photographer: Option<String>,
    #[serde(default)]
    pub photographer_name: Option<String>,
    #[serde(default)]
    pub shared_with: Option<String>,
    /// The people it is for, when `shared_with` is "people".
    #[serde(default)]
    pub seen_by: Vec<String>,
}

/// The small copy: the device's own, else made from the picture, else Drive's preview (a
/// HEIC or a video the device couldn't open). None leaves an empty tile, never a lost file.
pub(crate) async fn small(
    drive: &Drive,
    id: &str,
    mime: &str,
    size: u64,
    sent: Option<&str>,
) -> Option<Vec<u8>> {
    // Opened and written again, so only a picture is ever stored.
    if let Some(bytes) = sent
        .and_then(|t| base64::engine::general_purpose::STANDARD.decode(t).ok())
        .and_then(|b| small_jpeg(&b, SMALL).ok())
    {
        return Some(bytes);
    }
    if matches!(mime, "image/jpeg" | "image/png")
        && size <= OPENED
        && let Ok(b) = drive.download(id).await
        && let Ok(s) = small_jpeg(&b, SMALL)
    {
        return Some(s);
    }
    small_jpeg(&drive.preview(id, SMALL).await?, SMALL).ok()
}

pub async fn finish(drive: &Drive, db: &Service, person: &str, f: &Finish) -> Result<Value, Fail> {
    let file = drive.describe(&f.drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    let album = file.prop("album").unwrap_or_default();
    let session = file.prop("session").unwrap_or_default();
    let p = place(db, person, album, session).await?;
    let kind = p.accepted(&file.name, file.size())?;
    if !matches!(
        f.shared_with.as_deref(),
        None | Some("album" | "board" | "media" | "admin" | "people")
    ) || (f.shared_with.as_deref() == Some("people")) == f.seen_by.is_empty()
        || f.seen_by.len() > 200
        || !f.seen_by.iter().all(|p| is_uuid(p))
        || f.photographer.as_deref().is_some_and(|x| !is_uuid(x))
        || f.photographer_name
            .as_deref()
            .is_some_and(|n| n.chars().count() > 80)
    {
        return Err(BAD_REQUEST);
    }
    let thumb = match small(
        drive,
        &file.id,
        &file.mime_type,
        file.size(),
        f.thumb.as_deref(),
    )
    .await
    {
        Some(bytes) => {
            // Apart from the pictures, so downloading an album from Drive gives only them.
            let parent = drive
                .folder(&["Wameedh app", "Media", "Small copies"])
                .await?;
            Some(
                drive
                    .upload_small(
                        &format!("{}.jpg", file.id),
                        "image/jpeg",
                        &parent,
                        json!({ "purpose": PURPOSE, "copy_of": file.id }),
                        bytes,
                    )
                    .await?,
            )
        }
        None => None,
    };
    let v = db
        .json(db.request(reqwest::Method::POST, "rpc/media_add").json(
            &json!({ "viewer": person, "item": {
                    "album": album,
                    "session": (!session.is_empty()).then_some(session),
                    "drive_id": file.id,
                    "thumb": thumb,
                    "name": file.name,
                    "mime": file.mime_type,
                    "size": file.size(),
                    "kind": kind,
                    "seconds": f.seconds.filter(|_| kind == "video"),
                    "photographer": f.photographer,
                    "photographer_name": f.photographer_name,
                    "shared_with": f.shared_with,
                    "seen_by": f.seen_by.iter().map(|p| json!({ "id": p })).collect::<Vec<_>>(),
                } }),
        ))
        .await?;
    Ok(json!({ "item": v.as_str().ok_or(SERVER)? }))
}

#[derive(Deserialize)]
pub struct Delete {
    pub items: Vec<String>,
}

/// At most this many in one call; the app asks again for the rest.
const DELETED_AT_ONCE: usize = 50;

/// Deletes pictures. Answers the ones that are gone: one whose file the Drive didn't take
/// stays in its album, to try again.
pub async fn delete(drive: &Drive, db: &Service, person: &str, d: &Delete) -> Result<Value, Fail> {
    if d.items.is_empty() || d.items.len() > DELETED_AT_ONCE || !d.items.iter().all(|i| is_uuid(i))
    {
        return Err(BAD_REQUEST);
    }
    let ask = async |items: &[String], gone: bool| {
        let v = db
            .json(
                db.request(reqwest::Method::POST, "rpc/media_delete")
                    .json(&json!({ "viewer": person, "items": items, "gone": gone })),
            )
            .await?;
        if v.is_null() {
            return Err(NOT_ALLOWED);
        }
        Ok(v)
    };
    #[derive(Deserialize)]
    struct Of {
        id: String,
        file: String,
        #[serde(default)]
        thumb: Option<String>,
    }
    let files: Vec<Of> = serde_json::from_value(ask(&d.items, false).await?).map_err(|_| SERVER)?;
    // Already deleted, by someone else or by an answer lost on the way.
    let mut gone: Vec<String> = d
        .items
        .iter()
        .filter(|i| !files.iter().any(|f| f.id == **i))
        .cloned()
        .collect();
    let mut now = Vec::new();
    for some in files.chunks(10) {
        let sent = futures_util::future::join_all(some.iter().map(|f| async move {
            let ok = drive.trash(&f.file).await;
            if ok && let Some(t) = &f.thumb {
                drive.trash(t).await;
            }
            ok.then(|| f.id.clone())
        }))
        .await;
        now.extend(sent.into_iter().flatten());
    }
    if !now.is_empty() {
        ask(&now, true).await?;
    }
    gone.extend(now);
    Ok(json!({ "deleted": gone }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_and_videos_only() {
        assert_eq!(kind("IMG_4390.HEIC"), Some("picture"));
        assert_eq!(kind("VID.4401.mp4"), Some("video"));
        assert_eq!(kind("notes.docx"), None);
        assert_eq!(kind("noending"), None);
    }

    #[test]
    fn each_kind_has_its_own_limit() {
        let p = Place {
            workshop: None,
            name: String::new(),
            n: None,
            pictures_limit: None,
            videos_limit: Some(1_000_000_000),
            path: Vec::new(),
        };
        assert_eq!(p.accepted("a.jpg", 5_000_000_000).unwrap(), "picture");
        assert_eq!(p.accepted("a.mov", 1_000_000_000).unwrap(), "video");
        assert_eq!(
            p.accepted("a.mov", 2_100_000_000).unwrap_err().code,
            "F-413"
        );
        assert_eq!(p.accepted("a.pdf", 10).unwrap_err().code, "F-415");
    }
}
