//! POST /api/account/delete: P0.21 Delete account (body: `{ "confirm", "code", "lang" }`).
//! Signed in only; server/src/account.rs checks the typed username again.

use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::{
    BAD_REQUEST, Fail, SERVER, Service, account, http, json_response, origin_of, read_json, serve,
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
    let body: account::Delete = read_json(req).await?;
    let db = Service::new(&client)?;
    let v = account::delete(&client, &db, &person, &body).await?;
    json_response(200, v, origin.as_deref()).map_err(|_| SERVER)
}
