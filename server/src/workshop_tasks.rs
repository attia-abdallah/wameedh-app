//! The files of a workshop's tasks (P3.04), of its teams' jobs (P3.06) and what people hand
//! in (P3.02): sent straight to the club's Drive, opened with a pass, and to the Drive's
//! trash once nothing has them or their task is deleted. The app's upload limits (P5.14)
//! hold for pictures and videos, 100 MB for anything else.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::{ask, file_name};
use crate::drive::Drive;
use crate::photo::{PASS_SECONDS, is_uuid, now, pass_holds, sign_pass};
use crate::sessions::accepted;
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, env, json_response, origin_of, query_param,
    signed_in, stream_response,
};

const PURPOSE: &str = "workshop_task_file";
const GONE: Fail = Fail::new(404, "F-404");

#[derive(Deserialize)]
pub struct Start {
    pub workshop: String,
    /// The task it is handed in for; none: it goes with a task or a team's job.
    #[serde(default)]
    pub task: Option<String>,
    pub name: String,
    #[serde(default)]
    pub mime: String,
    pub size: u64,
}

/// The names of its folders and the limits, when `person` may send a file there.
async fn place(
    db: &Service,
    person: &str,
    workshop: &str,
    task: Option<&str>,
) -> Result<Value, Fail> {
    if !is_uuid(workshop) || !task.is_none_or(is_uuid) {
        return Err(BAD_REQUEST);
    }
    let v = ask(
        db,
        "workshop_task_file_place",
        json!({ "viewer": person, "workshop": workshop, "task": task }),
    )
    .await?;
    if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
}

/// `Workshops/{workshop}/Tasks`, and in it `{task}` for what is handed in.
pub async fn start(
    drive: &Drive,
    db: &Service,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    let v = place(db, person, &s.workshop, s.task.as_deref()).await?;
    accepted(&s.mime, s.size, false, &v)?;
    let name = v["name"].as_str().ok_or(SERVER)?;
    let of = drive.workshop_folder(&s.workshop, name).await?;
    let mut folder = drive
        .own_folder(&of, "tasks_of", &s.workshop, "Tasks")
        .await?;
    if let Some(t) = &s.task {
        let title = v["title"].as_str().ok_or(NOT_ALLOWED)?;
        folder = drive.own_folder(&folder, "task", t, title).await?;
    }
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
                "task": s.task.as_deref().unwrap_or("") }),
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
struct Tidy {
    workshop: String,
    #[serde(default)]
    files: Vec<String>,
}

#[derive(Deserialize)]
struct Delete {
    task: String,
}

/// What `complete` is asked: a file that was sent, those nothing has any more, or a task to
/// delete with its files.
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
        "workshop_task_files_tidy" => {
            let t: Tidy = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            tidy(client, db, person, &t).await
        }
        "workshop_task_delete" => {
            let d: Delete = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            delete(client, db, person, &d.task).await
        }
        _ => Err(BAD_REQUEST),
    }
}

async fn finish(drive: &Drive, db: &Service, person: &str, drive_id: &str) -> Result<Value, Fail> {
    let file = drive.describe(drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(PURPOSE) {
        return Err(NOT_ALLOWED);
    }
    let workshop = file.prop("content_of").unwrap_or_default();
    let task = file.prop("task").filter(|t| !t.is_empty());
    let most = place(db, person, workshop, task).await?;
    accepted(&file.mime_type, file.size(), false, &most)?;
    let v = ask(
        db,
        "workshop_task_file_add",
        json!({ "viewer": person, "workshop": workshop, "task": task, "file": {
            "drive_id": file.id, "name": file.name, "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "file": v.as_str().ok_or(NOT_ALLOWED)? }))
}

#[derive(Deserialize)]
pub struct Of {
    #[serde(default)]
    pub id: String,
    pub file: String,
}

/// Sends them to the Drive's trash; the ids of those that went.
pub async fn trash(client: &reqwest::Client, files: &[Of]) -> Result<Vec<String>, Fail> {
    let mut went = Vec::new();
    if files.is_empty() {
        return Ok(went);
    }
    let drive = Drive::connect(client).await?;
    for some in files.chunks(10) {
        let sent = some
            .iter()
            .map(async |f| drive.trash(&f.file).await.then(|| f.id.clone()));
        let sent = futures_util::future::join_all(sent).await;
        went.extend(sent.into_iter().flatten());
    }
    Ok(went)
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
            "workshop_task_files_unused",
            json!({ "viewer": person, "workshop": t.workshop, "files": files, "gone": gone }),
        )
        .await?;
        if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
    };
    let unused: Vec<Of> =
        serde_json::from_value(step(&t.files, false).await?).map_err(|_| SERVER)?;
    let went = trash(client, &unused).await?;
    if !went.is_empty() {
        step(&went, true).await?;
    }
    Ok(json!({ "tidy": went.len() == unused.len() }))
}

/// The files first: a task isn't deleted while the Drive still holds what it had, so asking
/// again finishes it.
async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    task: &str,
) -> Result<Value, Fail> {
    if !is_uuid(task) {
        return Err(BAD_REQUEST);
    }
    let step = async |gone: bool| {
        let v = ask(
            db,
            "workshop_task_delete",
            json!({ "viewer": person, "task": task, "gone": gone }),
        )
        .await?;
        if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
    };
    let files: Vec<Of> = serde_json::from_value(step(false).await?).map_err(|_| SERVER)?;
    if trash(client, &files).await?.len() < files.len() {
        return Err(Fail::new(502, "F-502"));
    }
    step(true).await?;
    Ok(json!({ "deleted": true }))
}

/// What a pass is signed for: never the same as another file's.
fn signed_for(file: &str) -> String {
    format!("{PURPOSE} {file}")
}

/// `/api/photo?workshop_task_file=<id>`: a pass, and with `&pass=...` the file. A picture, a video or
/// a PDF opens in its own tab; anything else is saved, never shown inside the app's address.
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
    let secret = env("SUPABASE_SERVICE_KEY")?;
    if let Some(pass) = query_param(req, "pass") {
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
        let shown = v[0]["mime"].as_str().is_some_and(shows) && query_param(req, "save").is_none();
        let range = req.headers().get("range").and_then(|v| v.to_str().ok());
        let from = Drive::connect(client).await?.open(id, range).await?;
        return stream_response(from, (!shown).then_some(name), origin.as_deref())
            .map_err(|_| SERVER);
    }
    let person = signed_in(req, client).await?;
    let v = ask(
        db,
        "workshop_task_file_opens",
        json!({ "viewer": person, "file": file }),
    )
    .await?;
    v["file"].as_str().ok_or(GONE)?;
    let pass = sign_pass(&secret, &signed_for(file), now() + PASS_SECONDS);
    json_response(200, json!({ "pass": pass }), origin.as_deref()).map_err(|_| SERVER)
}

/// Nothing that can run a script: an SVG is saved.
pub fn shows(mime: &str) -> bool {
    mime.starts_with("video/")
        || matches!(
            mime,
            "application/pdf" | "image/jpeg" | "image/png" | "image/webp" | "image/gif"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_runs_nothing_is_shown() {
        assert!(shows("image/png") && shows("video/mp4") && shows("application/pdf"));
        assert!(!shows("image/svg+xml") && !shows("text/html") && !shows("application/zip"));
    }

    #[test]
    fn a_sessions_pass_opens_no_hand_in() {
        let pass = sign_pass("key", "session_file a", 100);
        assert!(!pass_holds("key", &signed_for("a"), &pass, 50));
    }
}
