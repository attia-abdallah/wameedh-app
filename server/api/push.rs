//! /api/push (P2.15). GET: the key a browser needs to subscribe. POST: sends the notes that
//! wait for a phone or a browser (server/src/push.rs). The database calls it when a note
//! lands and every 5 minutes while one waits. It carries nothing and answers only how many
//! left, so calling it more often changes nothing.

use serde_json::json;
use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::{
    BAD_REQUEST, Fail, SERVER, Service, http, json_response, origin_of, push, serve,
};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(|req: Request| serve(req, handle))).await
}

async fn handle(req: Request) -> Result<Response<ResponseBody>, Fail> {
    let origin = origin_of(&req);
    let v = match req.method().as_str() {
        "GET" => json!({ "key": push::Vapid::own()?.public() }),
        "POST" => {
            let client = http();
            push::send_due(&client, &Service::new(&client)?).await?
        }
        _ => return Err(BAD_REQUEST),
    };
    json_response(200, v, origin.as_deref()).map_err(|_| SERVER)
}
