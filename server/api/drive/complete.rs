//! POST /api/drive/complete: records an upload once Drive has it (body:
//! `{ "purpose": "profile_photo", "drive_id" }`). The file must carry the signed-in
//! person's id. Answers `{ "photo" }` or `{ "error": code }`.

use serde::Deserialize;
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, Service, application, font, http, json_response, origin_of, photo,
    read_json, serve, signed_in,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

#[derive(Deserialize)]
struct Body {
    purpose: String,
    #[serde(flatten)]
    finish: photo::Finish,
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
    let db = Service::new(&client)?;
    let v = match body.purpose.as_str() {
        "profile_photo" => photo::finish(&drive, &db, &person, &body.finish).await?,
        "font" => {
            let f = font::Finish {
                drive_id: body.finish.drive_id,
            };
            font::finish(&drive, &db, &person, &f).await?
        }
        "application_file" => {
            application::finish(&drive, &db, &person, &body.finish.drive_id).await?
        }
        _ => return Err(BAD_REQUEST),
    };
    json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
