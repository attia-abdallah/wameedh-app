//! GET /api/photo?person=<id>: the 256 px profile photo, to a signed-in person allowed
//! to see it. `?media=<id>`: the small copy of a picture in Media (P5.01), to whoever may
//! see it, a visitor included; `&size=large` the same picture large (P5.03);
//! `&size=original` a pass, and `&pass=...` the file itself, a part to play or, with
//! `&save=1`, all of it to keep (P5.04). Never a Drive link.
//! `?workshop=<id>`: a workshop's picture (P1.13), to whoever may open its page, a visitor
//! included, or works on it.
//! `?question_picture=<id>`: the picture between a form's questions (P1.20), to whoever may see
//! the workshop or edits its form; `&still=1` a GIF that doesn't move.
//! `?contact_file=<id>`: a pass to a contact's file (P7.05), to whoever sees the contact, and
//! `&pass=...` the file itself, to save.
//! `?application_file=<id>`: the same for a file sent with an application (P2.03), to whoever
//! reviews it or sent it.
//! `?paper_scan=<id>`: an official paper's scan (P7.08, `papers::show`).
//! `?session_file=<id>`: a session's file or a picture in its text (P1.15, `sessions::show`).
//! `?workshop_task_file=<id>`: a task's file, or one handed in (P3.02, `workshop_tasks::show`);
//! `?project_task_file=<id>`: a project's (P6.19); `?achievement_file=<id>`: one of an
//! achievement (P6.04), `?news_file=<id>` of a post (P6.23), to anyone who sees it.
//! `?check_page_file=<id>&of=<code>`: a file a certificate's check page shows, to anyone
//! (P4.07, `check_files::show`).
//! `?task_file=<id>`: a ticket's file (P7.03, `tasks::show`).
//! `?badge=<picture>`: a badge's own mark (P8.01, `badges::show`).
//! `?recap=<file>`: the background of a screen of a year recap (P8.11, `recap::show`).
//! `?item=<id>`: an item's photo (P9.01), to whoever has the inventory power, and
//! `&size=original` the photo as it was sent, to keep.

use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, Service, application, badges, bytes_response, check_files, contacts, http,
    json_response, logistics, origin_of, papers, photo, query_param, question, recap, serve,
    sessions, signed_in, stream_response, tasks, workshop, workshop_tasks,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, Fail> {
    if req.method() != "GET" {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(&req);
    let client = http();
    if let Some(item) = query_param(&req, "media") {
        if let Some(pass) = query_param(&req, "pass") {
            let range = req.headers().get("range").and_then(|v| v.to_str().ok());
            let save = query_param(&req, "save").is_some();
            let db = Service::new(&client)?;
            let (file, name) =
                photo::open_original(&client, &db, &item, &pass, range, save).await?;
            return stream_response(file, name.as_deref(), origin.as_deref())
                .map_err(|_| wameedh_server::SERVER);
        }
        // No token is a visitor; a token that no longer works is an error, not a visitor.
        let viewer = if req.headers().contains_key("authorization") {
            Some(signed_in(&req, &client).await?)
        } else {
            None
        };
        if query_param(&req, "size").as_deref() == Some("original") {
            let pass = photo::give_pass(&Service::new(&client)?, viewer.as_deref(), &item).await?;
            return json_response(200, pass, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
        }
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let bytes = if query_param(&req, "size").as_deref() == Some("large") {
            photo::show_large(&drive, &db, viewer.as_deref(), &item).await?
        } else {
            photo::show_media(&drive, &db, viewer.as_deref(), &item).await?
        };
        return bytes_response(bytes, "image/jpeg", origin.as_deref())
            .map_err(|_| wameedh_server::SERVER);
    }
    if let Some(id) = query_param(&req, "workshop") {
        let viewer = if req.headers().contains_key("authorization") {
            Some(signed_in(&req, &client).await?)
        } else {
            None
        };
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let bytes = workshop::show(&drive, &db, viewer.as_deref(), &id).await?;
        return bytes_response(bytes, "image/jpeg", origin.as_deref())
            .map_err(|_| wameedh_server::SERVER);
    }
    if let Some(id) = query_param(&req, "question_picture") {
        let viewer = signed_in(&req, &client).await?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        let still = query_param(&req, "still").is_some();
        let from = question::show(&drive, &db, &viewer, &id, still).await?;
        return stream_response(from, None, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    let opened = [
        ("contact_file", contacts::CONTACT),
        ("application_file", application::OPENED),
    ]
    .into_iter()
    .find_map(|(name, kind)| Some((query_param(&req, name)?, kind)));
    if let Some((file, kind)) = opened {
        let db = Service::new(&client)?;
        if let Some(pass) = query_param(&req, "pass") {
            let range = req.headers().get("range").and_then(|v| v.to_str().ok());
            let (from, name) = contacts::open(&client, &db, &kind, &file, &pass, range).await?;
            return stream_response(from, Some(&name), origin.as_deref())
                .map_err(|_| wameedh_server::SERVER);
        }
        let person = signed_in(&req, &client).await?;
        let pass = contacts::give_pass(&db, &kind, &person, &file).await?;
        return json_response(200, pass, origin.as_deref()).map_err(|_| wameedh_server::SERVER);
    }
    if let Some(scan) = query_param(&req, "paper_scan") {
        return papers::show(&req, &client, &Service::new(&client)?, &scan).await;
    }
    if let Some(file) = query_param(&req, "session_file") {
        return sessions::show(&req, &client, &Service::new(&client)?, &file).await;
    }
    for kind in workshop_tasks::Kind::ALL {
        if let Some(file) = query_param(&req, kind.purpose()) {
            return workshop_tasks::show(&req, &client, &Service::new(&client)?, kind, &file).await;
        }
    }
    if let Some(file) = query_param(&req, "check_page_file") {
        return check_files::show(&req, &client, &Service::new(&client)?, &file).await;
    }
    if let Some(file) = query_param(&req, "task_file") {
        return tasks::show(&req, &client, &Service::new(&client)?, &file).await;
    }
    if let Some(picture) = query_param(&req, "badge") {
        return badges::show(&req, &client, &Service::new(&client)?, &picture).await;
    }
    if let Some(file) = query_param(&req, "recap") {
        return recap::show(&req, &client, &Service::new(&client)?, &file).await;
    }
    if let Some(item) = query_param(&req, "item") {
        let viewer = signed_in(&req, &client).await?;
        let drive = Drive::connect(&client).await?;
        let db = Service::new(&client)?;
        if query_param(&req, "size").as_deref() == Some("original") {
            let (file, name) = logistics::original(&drive, &db, &viewer, &item).await?;
            return stream_response(file, Some(&name), origin.as_deref())
                .map_err(|_| wameedh_server::SERVER);
        }
        let bytes = logistics::small_copy(&drive, &db, &viewer, &item).await?;
        return bytes_response(bytes, "image/jpeg", origin.as_deref())
            .map_err(|_| wameedh_server::SERVER);
    }
    let person = query_param(&req, "person").ok_or(BAD_REQUEST)?;
    let viewer = signed_in(&req, &client).await?;
    let drive = Drive::connect(&client).await?;
    let db = Service::new(&client)?;
    let bytes = photo::show(&drive, &db, &viewer, &person).await?;
    bytes_response(bytes, "image/jpeg", origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
