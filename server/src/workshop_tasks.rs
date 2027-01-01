//! The files of a workshop's tasks (P3.04), of its teams' jobs (P3.06) and what people hand
//! in (P3.02): sent straight to the club's Drive, opened with a pass, and to the Drive's
//! trash once nothing has them or their task is deleted. The app's upload limits (P5.14)
//! hold for pictures and videos, 100 MB for anything else. A project's tasks (P6.19) go the
//! same way, with functions of their own in the database: `Kind` says which. So do the files
//! of an achievement (P6.05) and of a post in News (P6.23), opened by whoever sees it,
//! visitors too.

use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Request, Response, ResponseBody};

use crate::contacts::{ask, file_name};
use crate::drive::Drive;
use crate::photo::{LARGE, PASS_SECONDS, is_uuid, now, pass_holds, sign_pass};
use crate::sessions::{accepted, picture};
use crate::{
    BAD_REQUEST, Fail, NOT_ALLOWED, SERVER, Service, bytes_response, env, json_response, origin_of,
    query_param, signed_in, stream_response,
};

const WORKSHOP_PURPOSE: &str = "workshop_task_file";
const PROJECT_PURPOSE: &str = "project_task_file";
const ACHIEVEMENT_PURPOSE: &str = "achievement_file";
const NEWS_PURPOSE: &str = "news_file";

/// Whose they are: a workshop's tasks, a project's, an achievement or a post. The database's functions
/// have the same arguments for all, but for the name of what the file belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Workshop,
    Project,
    Achievement,
    News,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Workshop, Self::Project, Self::Achievement, Self::News];

    /// By what the app asks for: `workshop_task_file`, `project_task_delete`...
    pub fn of(purpose: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|k| purpose.starts_with(&k.function("")))
    }

    /// The argument that says which one.
    fn name(self) -> &'static str {
        match self {
            Self::Workshop => "workshop",
            Self::Project => "project",
            Self::Achievement => "achievement",
            Self::News => "news",
        }
    }

    /// What its files are for: also the address that opens one.
    pub fn purpose(self) -> &'static str {
        match self {
            Self::Workshop => WORKSHOP_PURPOSE,
            Self::Project => PROJECT_PURPOSE,
            Self::Achievement => ACHIEVEMENT_PURPOSE,
            Self::News => NEWS_PURPOSE,
        }
    }

    /// It has no tasks: its files are its own, and whoever sees it opens them.
    fn shown(self) -> bool {
        matches!(self, Self::Achievement | Self::News)
    }

    fn function(self, end: &str) -> String {
        match self {
            Self::Achievement | Self::News => format!("{}_{end}", self.name()),
            _ => format!("{}_task_{end}", self.name()),
        }
    }
}

const GONE: Fail = Fail::new(404, "F-404");

#[derive(Deserialize)]
pub struct Start {
    /// The workshop, the project, the achievement or the post.
    #[serde(alias = "project", alias = "achievement", alias = "news")]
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
    kind: Kind,
    person: &str,
    workshop: &str,
    task: Option<&str>,
) -> Result<Value, Fail> {
    if !is_uuid(workshop) || !task.is_none_or(is_uuid) {
        return Err(BAD_REQUEST);
    }
    let v = ask(
        db,
        &kind.function("file_place"),
        json!({ "viewer": person, kind.name(): workshop, "task": task }),
    )
    .await?;
    if v.is_null() { Err(NOT_ALLOWED) } else { Ok(v) }
}

/// The folder of the workshop, the project, the achievement or the post.
async fn own_folder(drive: &Drive, kind: Kind, id: &str, place: &Value) -> Result<String, Fail> {
    let name = place["name"].as_str().ok_or(SERVER)?;
    let all = match kind {
        Kind::Workshop => return drive.workshop_folder(id, name).await,
        Kind::Project => "Projects",
        Kind::Achievement => "Achievements",
        Kind::News => "News",
    };
    let all = drive.folder(&[all]).await?;
    drive.own_folder(&all, kind.name(), id, name).await
}

/// `Workshops/{workshop}/Tasks` or `Projects/{project}/Tasks`, and in it `{task}` for what is
/// handed in; `Achievements/{competition}` for what an achievement shows, `News/{post}` for a
/// post.
pub async fn start(
    drive: &Drive,
    db: &Service,
    kind: Kind,
    person: &str,
    s: &Start,
    origin: Option<&str>,
) -> Result<Value, Fail> {
    let v = place(db, kind, person, &s.workshop, s.task.as_deref()).await?;
    accepted(&s.mime, s.size, false, &v)?;
    let mut folder = own_folder(drive, kind, &s.workshop, &v).await?;
    if !kind.shown() {
        folder = drive
            .own_folder(&folder, "tasks_of", &s.workshop, "Tasks")
            .await?;
    }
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
            json!({ "person": person, "purpose": kind.purpose(), "content_of": s.workshop,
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

/// A picture at a web address, for a post's text.
#[derive(Deserialize)]
struct FromLink {
    news: String,
    url: String,
}

#[derive(Deserialize)]
struct Tidy {
    #[serde(alias = "project", alias = "achievement", alias = "news")]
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
    let kind = Kind::of(purpose).ok_or(BAD_REQUEST)?;
    match purpose {
        "workshop_task_file" | "project_task_file" | "achievement_file" | "news_file" => {
            let sent: Sent = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            let drive = Drive::connect(client).await?;
            let v = finish(&drive, db, kind, person, &sent.drive_id).await;
            // Trying again sends it again: this one isn't left on the Drive.
            if v.is_err() {
                drive.discard(db, person, &sent.drive_id).await;
            }
            v
        }
        "news_file_link" => {
            let l: FromLink = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            from_link(client, db, kind, person, &l).await
        }
        "workshop_task_files_tidy"
        | "project_task_files_tidy"
        | "achievement_files_tidy"
        | "news_files_tidy" => {
            let t: Tidy = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            tidy(client, db, kind, person, &t).await
        }
        "workshop_task_delete" | "project_task_delete" | "achievement_delete" | "news_delete" => {
            let d: Delete = serde_json::from_value(rest).map_err(|_| BAD_REQUEST)?;
            delete(client, db, kind, person, &d.task).await
        }
        _ => Err(BAD_REQUEST),
    }
}

async fn finish(
    drive: &Drive,
    db: &Service,
    kind: Kind,
    person: &str,
    drive_id: &str,
) -> Result<Value, Fail> {
    let file = drive.describe(drive_id).await?;
    if file.prop("person") != Some(person) || file.prop("purpose") != Some(kind.purpose()) {
        return Err(NOT_ALLOWED);
    }
    let workshop = file.prop("content_of").unwrap_or_default();
    let task = file.prop("task").filter(|t| !t.is_empty());
    let most = place(db, kind, person, workshop, task).await?;
    accepted(&file.mime_type, file.size(), false, &most)?;
    let v = ask(
        db,
        &kind.function("file_add"),
        json!({ "viewer": person, kind.name(): workshop, "task": task, "file": {
            "drive_id": file.id, "name": file.name, "mime": file.mime_type, "size": file.size() } }),
    )
    .await?;
    Ok(json!({ "file": v.as_str().ok_or(NOT_ALLOWED)? }))
}

/// Brought here and kept on the club's Drive as if it had been sent.
async fn from_link(
    client: &reqwest::Client,
    db: &Service,
    kind: Kind,
    person: &str,
    l: &FromLink,
) -> Result<Value, Fail> {
    let most = place(db, kind, person, &l.news, None).await?;
    let bytes = crate::logistics::fetch(&l.url).await?;
    let (ext, mime) = picture(&bytes)?;
    accepted(mime, bytes.len() as u64, true, &most)?;
    let drive = Drive::connect(client).await?;
    let folder = own_folder(&drive, kind, &l.news, &most).await?;
    let props =
        json!({ "person": person, "purpose": kind.purpose(), "content_of": l.news, "task": "" });
    let id = drive
        .upload_small(&format!("Picture.{ext}"), mime, &folder, props, bytes)
        .await?;
    let done = finish(&drive, db, kind, person, &id).await;
    if done.is_err() {
        drive.discard(db, person, &id).await;
    }
    let mut v = done?;
    v["gif"] = json!(mime == "image/gif");
    Ok(v)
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
    kind: Kind,
    person: &str,
    t: &Tidy,
) -> Result<Value, Fail> {
    if !is_uuid(&t.workshop) || t.files.len() > 100 || !t.files.iter().all(|f| is_uuid(f)) {
        return Err(BAD_REQUEST);
    }
    let step = async |files: &[String], gone: bool| {
        let v = ask(
            db,
            &kind.function("files_unused"),
            json!({ "viewer": person, kind.name(): t.workshop, "files": files, "gone": gone }),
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
    kind: Kind,
    person: &str,
    task: &str,
) -> Result<Value, Fail> {
    if !is_uuid(task) {
        return Err(BAD_REQUEST);
    }
    let step = async |gone: bool| {
        let v = ask(
            db,
            &kind.function("delete"),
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
fn signed_for(kind: Kind, file: &str) -> String {
    format!("{} {file}", kind.purpose())
}

/// `/api/photo?workshop_task_file=<id>`, or `project_task_file`: a pass, and with `&pass=...` the file. A picture, a video or
/// a PDF opens in its own tab; anything else is saved, never shown inside the app's address.
pub async fn show(
    req: &Request,
    client: &reqwest::Client,
    db: &Service,
    kind: Kind,
    file: &str,
) -> Result<Response<ResponseBody>, Fail> {
    if !is_uuid(file) {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(req);
    let secret = env("SUPABASE_SERVICE_KEY")?;
    if let Some(pass) = query_param(req, "pass") {
        if !pass_holds(&secret, &signed_for(kind, file), &pass, now()) {
            return Err(NOT_ALLOWED);
        }
        let v = db
            .json(db.request(
                reqwest::Method::GET,
                &format!(
                    "files?id=eq.{file}&purpose=eq.{}&select=drive_id,name,mime",
                    kind.purpose()
                ),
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
    // A visitor opens what an achievement or a post everyone sees has.
    let person = if kind.shown() && !req.headers().contains_key("authorization") {
        None
    } else {
        Some(signed_in(req, client).await?)
    };
    let v = ask(
        db,
        &kind.function("file_opens"),
        json!({ "viewer": person, "file": file }),
    )
    .await?;
    let id = v["file"].as_str().ok_or(GONE)?;
    // A picture of an achievement or a post, a video's first frame or a poster's first page, as Drive
    // draws it; the picture itself while it hasn't.
    if kind.shown() && query_param(req, "size").as_deref() == Some("large") {
        let drive = Drive::connect(client).await?;
        let drawn = drive
            .preview(id, LARGE)
            .await
            .filter(|b| b.len() < 4_000_000);
        let picture = v["mime"]
            .as_str()
            .is_some_and(|m| m.starts_with("image/") && shows(m));
        return match drawn {
            Some(bytes) => bytes_response(bytes, "image/jpeg", origin.as_deref()),
            None if picture => {
                stream_response(drive.open(id, None).await?, None, origin.as_deref())
            }
            None => return Err(GONE),
        }
        .map_err(|_| SERVER);
    }
    let pass = sign_pass(&secret, &signed_for(kind, file), now() + PASS_SECONDS);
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
        assert!(!pass_holds(
            "key",
            &signed_for(Kind::Workshop, "a"),
            &pass,
            50
        ));
        // Nor does a workshop's hand-in open a project's.
        let pass = sign_pass("key", &signed_for(Kind::Workshop, "a"), 100);
        assert!(!pass_holds(
            "key",
            &signed_for(Kind::Project, "a"),
            &pass,
            50
        ));
    }

    #[test]
    fn what_is_asked_says_whose_task_it_is() {
        assert_eq!(Kind::of("workshop_task_file"), Some(Kind::Workshop));
        assert_eq!(Kind::of("project_task_files_tidy"), Some(Kind::Project));
        assert_eq!(Kind::of("achievement_file"), Some(Kind::Achievement));
        assert_eq!(Kind::of("achievement_delete"), Some(Kind::Achievement));
        assert_eq!(Kind::of("news_files_tidy"), Some(Kind::News));
        assert_eq!(Kind::of("task_file"), None);
        for kind in Kind::ALL {
            assert_eq!(Kind::of(kind.purpose()), Some(kind));
        }
        assert_eq!(
            Kind::Project.function("files_unused"),
            "project_task_files_unused"
        );
    }
}
