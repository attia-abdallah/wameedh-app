//! POST /api/drive/complete: records an upload once Drive has it (body:
//! `{ "purpose": "profile_photo", "drive_id" }`). The file must carry the signed-in
//! person's id. Answers `{ "photo" }` or `{ "error": code }`. A picture in Media (P5.02) also
//! brings who took it, who sees it and its small copy (`media::Finish`); answers `{ "item" }`.
//! `{ "purpose": "media_delete", "items" }` deletes pictures (P5.17), their files to the
//! Drive's trash; answers `{ "deleted" }`. It sits here because the free plan allows 12 functions.
//! `{ "purpose": "workshop_delete", "workshop" }` deletes a workshop and its files (P1.12).
//! `{ "purpose": "item_photo", "drive_id", "thumb" }` records an item's photo (P9.01), and
//! `{ "purpose": "item_photo_remove", "item" }` takes it away; both answer `{ "photo" }`. For an
//! item just added (P9.03) `item` says which one; `{ "purpose": "item_photo_leave", "drive_id" }`
//! gives up a photo whose item was not added. `{ "purpose": "item_photo_link", "item", "url" }`
//! brings a photo a sheet gives as a link (P9.10), answering `{ "photo" }`.
//! `{ "purpose": "workshop_artwork", "drive_id" }` records a workshop's picture (P1.13), and
//! `{ "purpose": "workshop_artwork_remove", "workshop" }` takes it away; both answer `{ "picture" }`.
//! `{ "purpose": "question_picture", "drive_id" }` records the picture between a form's questions
//! (P1.20), answering `{ "picture" }`; `{ "purpose": "question_pictures_tidy", "workshop",
//! "pictures" }` sends those no question shows any more to the trash.
//! `{ "purpose": "contact_file", "drive_id" }` records a contact's file (P7.06), answering
//! `{ "file" }`; `{ "purpose": "contact_files_tidy", "files" }` sends what no contact has any
//! more to the trash; `{ "purpose": "contact_delete", "contact" }` deletes a contact and its
//! files (P7.05). For papers (P7.08) alike: `paper_scan`, `paper_scans_tidy`, and
//! `{ "purpose": "paper_delete", "paper" }` (`papers::complete`). For an email's file (P2.18):
//! `email_file` and `email_files_tidy` (`emails::complete`). For a session's files (P1.15):
//! `session_file`, `session_file_link` (a picture from a link) and `session_files_tidy`
//! (`sessions::complete`). For a task (P3.02, P3.04; P6.19 with `project`): `workshop_task_file`, `workshop_task_files_tidy` and
//! `{ "purpose": "workshop_task_delete", "task" }`, for News (P6.23) `news_file_link` too
//! (`workshop_tasks::complete`). For a ticket's files (P7.02):
//! `task_...` (`tasks::complete`). For a check page's (P4.08): `check_page_file` and
//! `check_page_files_tidy` (`check_files::complete`). For a badge's mark (P8.01): `badge_mark` and
//! `badge_marks_tidy` (`badges::complete`). For a background of the year recap (P8.11):
//! `recap_back` and `recap_backs_tidy` (`recap::complete`).

use serde::Deserialize;
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, Service, application, badges, check_files, contacts, emails, font, http,
    json_response, logistics, media, origin_of, papers, photo, question, read_json_of, recap,
    serve, sessions, signed_in, tasks, workshop, workshop_tasks,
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
    // A picture comes with its small copy (P5.02).
    let body: Body = read_json_of(req, 512 * 1024).await?;
    if body.purpose == "media" {
        let f: media::Finish = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let v = media::finish(&drive, &db, &person, &f).await;
        // Refused for good; the app asks again after any other failure, with the same file.
        if v.as_ref().is_err_and(|e| (400..500).contains(&e.status)) {
            drive.discard(&db, &person, &f.drive_id).await;
        }
        let v = v?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "media_delete" {
        let d: media::Delete = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let v = media::delete(&drive, &db, &person, &d).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "workshop_delete" {
        let d: workshop::Delete = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let db = Service::new(&client)?;
        let v = workshop::delete(&client, &db, &person, &d).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "workshop_artwork_remove" {
        let d: workshop::Delete = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let v = workshop::remove(&drive, &db, &person, &d.workshop).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "question_pictures_tidy" {
        let t: question::Tidy = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let db = Service::new(&client)?;
        let v = question::tidy(&client, &db, &person, &t).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "contact_files_tidy" {
        let t: contacts::Tidy = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let db = Service::new(&client)?;
        let v = contacts::tidy(&client, &db, &person, &t).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "contact_delete" {
        let d: contacts::Delete = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let db = Service::new(&client)?;
        let v = contacts::delete(&client, &db, &person, &d).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "item_photo" {
        let f: logistics::Finish = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let v = logistics::finish(&drive, &db, &person, &f).await;
        // As for Media: refused for good, it isn't left on the Drive.
        if v.as_ref().is_err_and(|e| (400..500).contains(&e.status)) {
            drive.discard(&db, &person, &f.drive_id).await;
        }
        let v = v?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "item_photo_link" {
        let l: logistics::FromLink = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let v = logistics::from_link(&drive, &db, &person, &l).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "item_photo_leave" {
        let l: logistics::Leave = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        // The form was closed without adding the item. One an item has already is left alone.
        drive.discard(&db, &person, &l.drive_id).await;
        return json_response(200, serde_json::json!({}), origin.as_deref())
            .map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose == "item_photo_remove" {
        let r: logistics::Remove = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let v = logistics::remove(&drive, &db, &person, &r).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("paper_") {
        let db = Service::new(&client)?;
        let v = papers::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("session_file") {
        let db = Service::new(&client)?;
        let v = sessions::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if workshop_tasks::Kind::of(&body.purpose).is_some() {
        let db = Service::new(&client)?;
        let v = workshop_tasks::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("check_page_file") {
        let db = Service::new(&client)?;
        let v = check_files::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("badge_mark") {
        let db = Service::new(&client)?;
        let v = badges::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("recap_back") {
        let db = Service::new(&client)?;
        let v = recap::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("email_file") {
        let db = Service::new(&client)?;
        let v = emails::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if body.purpose.starts_with("task_") {
        let db = Service::new(&client)?;
        let v = tasks::complete(&client, &db, &person, &body.purpose, body.rest).await?;
        return json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    let finish: photo::Finish = serde_json::from_value(body.rest).map_err(|_| BAD_REQUEST)?;
    let drive = Drive::connect(&client).await?;
    let db = Service::new(&client)?;
    let id = &finish.drive_id;
    let v = match body.purpose.as_str() {
        "profile_photo" => photo::finish(&drive, &db, &person, &finish).await,
        "font" => {
            let f = font::Finish {
                drive_id: id.clone(),
            };
            font::finish(&drive, &db, &person, &f).await
        }
        "application_file" => application::finish(&drive, &db, &person, id).await,
        "contact_file" => contacts::finish(&drive, &db, &person, id).await,
        "question_picture" => question::finish(&drive, &db, &person, id).await,
        "workshop_artwork" => workshop::finish(&drive, &db, &person, id).await,
        _ => return Err(BAD_REQUEST),
    };
    // Trying again sends the file again: this one isn't left on the Drive.
    if v.is_err() {
        drive.discard(&db, &person, id).await;
    }
    let v = v?;
    json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
