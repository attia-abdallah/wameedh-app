//! POST /api/drive/upload-session: a one-time link to upload a file straight to the
//! club Drive (body: `{ "purpose": "profile_photo", "name", "mime", "size" }`).
//! Answers `{ "upload_url" }`, or `{ "error": code }` (A-401, F-413, F-415, F-502).

use serde::Deserialize;
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, http, json_response, origin_of, photo, read_json, serve, signed_in,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

#[derive(Deserialize)]
struct Body {
    purpose: String,
    #[serde(flatten)]
    start: photo::Start,
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, Fail> {
    if req.method() != "POST" {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(&req);
    let client = http();
    let person = signed_in(&req, &client).await?;
    let body: Body = read_json(req).await?;
    if body.purpose != "profile_photo" {
        return Err(BAD_REQUEST);
    }
    let drive = Drive::connect(&client).await?;
    let v = photo::start(&drive, &person, &body.start, origin.as_deref()).await?;
    json_response(200, v, origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
