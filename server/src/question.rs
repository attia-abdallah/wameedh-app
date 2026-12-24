//! The picture or GIF between an application form's questions (P1.20, P1.21).
//!
//! `start` gives whoever edits the form a one-time link into the workshop's folder, `finish`
//! makes the still copy the form shows and records both, `tidy` sends those no question shows
//! any more to the Drive's trash, `show` answers one: a GIF as it was sent, so it moves, the
//! others by their copy.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::{Drive, small_jpeg};
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, TOO_BIG, WRONG_TYPE};

const PURPOSE: &str = "question_picture";
/// The app counts a megabyte as 1,000,000 bytes, as phones show it.
pub const LIMIT: u64 = 10_000_000;
/// The copy's longest side: twice the widest it is shown.
const COPY: u32 = 1600;
const NONE: Fail = Fail::new(404, "W-404");

/// JPG, PNG, WebP or GIF, 10 MB at most: what its file name ends with.
fn accepted(mime: &str, size: u64) -> Result<&'static str, Fail> {
    let ext = match mime {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        _ => return Err(WRONG_TYPE),
    };
    if size == 0 || size > LIMIT {
        return Err(TOO_BIG);
    }
    Ok(ext)
}

async fn ask(db: &Service, what: &str, body: Value) -> Result<Value, Fail> {
    let path = format!("rpc/{what}");
    db.json(db.request(reqwest::Method::POST, &path).json(&body))
        .await
}

/// The workshop's name, when `person` may change its form.
async fn place(db: &Service, person: &str, workshop: &str) -> Result<String, Fail> {
    if !is_uuid(workshop) {
        return Err(BAD_REQUEST);
    }
    let v = ask(
        db,
        "question_picture_place",
        json!({ "viewer": person, "workshop": workshop }),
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
    let ext = accepted(&s.mime, s.size)?;
    let name = place(db, person, &s.workshop).await?;
    let folder = drive.workshop_folder(&s.workshop, &name).await?;
    let link = drive
        .upload_link(
            &format!("Form picture.{ext}"),
            &s.mime,
            s.size,
            &folder,
            json!({ "person": person, "purpose": PURPOSE, "form_of": s.workshop }),
            origin,
        )
        .await?;
    Ok(json!({ "upload_url": link }))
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
    let workshop = file.prop("form_of").unwrap_or_default();
    let name = place(db, person, workshop).await?;
    let copy = small_jpeg(&drive.download(&file.id).await?, COPY)?;
    let folder = drive.workshop_folder(workshop, &name).await?;
    let thumb = drive
        .upload_small(
            &format!("Form picture-{COPY}.jpg"),
            "image/jpeg",
            &folder,
            json!({ "purpose": PURPOSE, "copy_of": file.id }),
            copy,
        )
        .await?;
    let v = ask(
        db,
        "question_picture_add",
        json!({ "viewer": person, "workshop": workshop, "file": { "drive_id": file.id,
            "thumb": thumb, "name": file.name, "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "picture": v.as_str().ok_or(NOT_ALLOWED)? }))
}

#[derive(Deserialize)]
pub struct Tidy {
    pub workshop: String,
    /// Taken off a question, or sent and never saved with one.
    #[serde(default)]
    pub pictures: Vec<String>,
}

#[derive(Deserialize)]
struct Of {
    id: String,
    file: String,
    #[serde(default)]
    thumb: Option<String>,
}

/// One the Drive doesn't take now goes the next time.
pub async fn tidy(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    t: &Tidy,
) -> Result<Value, Fail> {
    if !is_uuid(&t.workshop) || t.pictures.len() > 100 || !t.pictures.iter().all(|p| is_uuid(p)) {
        return Err(BAD_REQUEST);
    }
    let step = async |pictures: &[String], gone: bool| {
        let v = ask(
            db,
            "question_pictures_unused",
            json!({ "viewer": person, "workshop": t.workshop, "pictures": pictures, "gone": gone }),
        )
        .await?;
        if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
    };
    let unused: Vec<Of> =
        serde_json::from_value(step(&t.pictures, false).await?).map_err(|_| SERVER)?;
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
        went.extend(
            futures_util::future::join_all(sent)
                .await
                .into_iter()
                .flatten(),
        );
    }
    step(&went, true).await?;
    Ok(json!({ "tidy": went.len() == unused.len() }))
}

/// The picture for `viewer`, as it arrives from the Drive. `still`: a GIF's first moment, for
/// who asked their device for less motion.
pub async fn show(
    drive: &Drive,
    db: &Service,
    viewer: &str,
    picture: &str,
    still: bool,
) -> Result<reqwest::Response, Fail> {
    if !is_uuid(picture) {
        return Err(BAD_REQUEST);
    }
    let f = ask(
        db,
        "question_picture_file",
        json!({ "viewer": viewer, "picture": picture }),
    )
    .await?;
    let moves = f["mime"] == "image/gif" && !still;
    let id = f[if moves { "file" } else { "thumb" }].as_str();
    drive.open(id.ok_or(NONE)?, None).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_a_jpg_png_webp_or_gif_up_to_10_mb() {
        assert_eq!(accepted("image/gif", 10_000_000), Ok("gif"));
        assert_eq!(accepted("image/webp", 5), Ok("webp"));
        assert_eq!(accepted("image/png", 10_000_001), Err(TOO_BIG));
        assert_eq!(accepted("image/jpeg", 0), Err(TOO_BIG));
        assert_eq!(accepted("image/svg+xml", 5), Err(WRONG_TYPE));
    }
}
