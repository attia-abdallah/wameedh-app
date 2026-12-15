//! POST /api/notify-email: P0.46 Send a notification, "Also by email" (body: `{ "batch",
//! "lang" }`). Signed in only; server/src/notify.rs asks the database for the batch's
//! emails (only the sender's own batch, once) and Gmail sends them.

use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::{
    BAD_REQUEST, Fail, SERVER, Service, http, json_response, notify, origin_of, read_json, serve,
    signed_in,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, Fail> {
    if req.method() != "POST" {
        return Err(BAD_REQUEST);
    }
    let origin = origin_of(&req);
    let client = http();
    let person = signed_in(&req, &client).await?;
    let body: notify::Ask = read_json(req).await?;
    let db = Service::new(&client)?;
    let v = notify::email(&db, &person, &body).await?;
    json_response(200, v, origin.as_deref()).map_err(|_| SERVER)
}
