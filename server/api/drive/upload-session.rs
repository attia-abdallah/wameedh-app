//! POST /api/drive/upload-session: a one-time link to upload a file straight to the
//! club Drive (body: `{ "purpose": "profile_photo", "name", "mime", "size" }`, or
//! `{ "purpose": "font", "name", "size" }` for the app admin, P0.44).
//! For a file answered in an application form (P1.04): `{ "purpose": "application_file",
//! "question", "name", "mime", "size" }`.
//! For a picture or video in Media (P5.02): `{ "purpose": "media", "album", "session", "name",
//! "mime", "size" }`.
//! For a workshop's picture (P1.13): `{ "purpose": "workshop_artwork", "workshop", "mime", "size" }`.
//! For the picture between a form's questions (P1.20): `{ "purpose": "question_picture",
//! "workshop", "mime", "size" }`.
//! For a contact's file (P7.06): `{ "purpose": "contact_file", "name", "mime", "size" }`.
//! For a paper's scan (P7.08): `{ "purpose": "paper_scan", "name", "mime", "size" }`.
//! For the file of an email to several people (P2.18): `{ "purpose": "email_file", "name",
//! "mime", "size" }`.
//! For a check page's file (P4.08): `{ "purpose": "check_page_file", "workshop"?, "name", "mime", "size" }`.
//! For a task's file, or one handed in (P3.02): `{ "purpose": "workshop_task_file", "workshop", "task",
//! "name", "mime", "size" }`, where `task` is only for a hand-in; for a project's (P6.19), `project_task_file` and
//! `project` instead of `workshop`.
//! For a badge's mark (P8.01): `{ "purpose": "badge_mark", "mime", "size" }`; for a background
//! of the year recap (P8.11) the same with `recap_back`.
//! For a session's file, or a picture or video in its text (P1.15): `{ "purpose": "session_file",
//! "workshop", "n", "name", "mime", "size", "in_text" }`.
//!
//! For a ticket's file (P7.02): `{ "purpose": "task_file", "name", "mime", "size" }`.
//! For an item's photo (P9.01): `{ "purpose": "item_photo", "item", "name", "size" }`;
//! without `item` for one being added (P9.03).
//! Before setting the upload limits (P5.14): `{ "purpose": "storage" }` answers how full
//! the club Drive is, `{ "used", "total" }` in bytes, for the media settings power. It sits
//! here rather than in a function of its own: the free plan allows 12.
//! Answers `{ "upload_url" }`, or `{ "error": code }` (A-401, F-413, F-415, F-502).

use serde::Deserialize;
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, NOT_ALLOWED, Service, application, badges, check_files, contacts, emails,
    font, http, json_response, logistics, media, origin_of, papers, photo, question, read_json,
    recap, serve, sessions, signed_in, tasks, workshop, workshop_tasks,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

#[derive(Deserialize)]
struct Body {
    purpose: String,
    #[serde(flatten)]
    rest: serde_json::Value,
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, Fail> {
    if req.method() != "POST" {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(&req);
    let client = http();
    let person = signed_in(&req, &client).await?;
    let body: Body = read_json(req).await?;
    let drive = Drive::connect(&client).await?;
    let v = match body.purpose.as_str() {
        "profile_photo" => {
            let s: photo::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            photo::start(&drive, &person, &s, origin.as_deref()).await?
        }
        "font" => {
            let s: font::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            font::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "application_file" => {
            let s: application::Start =
                serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            application::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "media" => {
            let s: media::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            media::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "workshop_artwork" => {
            let s: workshop::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            workshop::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "question_picture" => {
            let s: question::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            question::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "contact_file" => {
            let s: contacts::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            contacts::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "paper_scan" => {
            let s: contacts::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            papers::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "email_file" => {
            let s: contacts::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            emails::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "session_file" => {
            let s: sessions::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            sessions::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        p @ ("workshop_task_file" | "project_task_file" | "achievement_file" | "news_file") => {
            let s: workshop_tasks::Start =
                serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            let kind = workshop_tasks::Kind::of(p).ok_or(BAD_REQUEST)?;
            workshop_tasks::start(&drive, &db, kind, &person, &s, origin.as_deref()).await?
        }
        "check_page_file" => {
            let s: check_files::Start =
                serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            check_files::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "task_file" => {
            let s: contacts::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            tasks::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "badge_mark" => {
            let s: badges::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            badges::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "recap_back" => {
            let s: recap::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            recap::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "item_photo" => {
            let s: logistics::Start = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
            let db = Service::new(&client)?;
            logistics::start(&drive, &db, &person, &s, origin.as_deref()).await?
        }
        "storage" => {
            let db = Service::new(&client)?;
            let sees = db
                .json(
                    db.request(reqwest::Method::POST, "rpc/sees_media_settings")
                        .json(&serde_json::json!({ "viewer": person })),
                )
                .await?;
            if sees != serde_json::Value::Bool(true) {
                return Err(NOT_ALLOWED);
            }
            let (used, total) = drive.storage().await?;
            serde_json::json!({ "used": used, "total": total })
        }
        _ => return Err(BAD_REQUEST),
    };
    json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
