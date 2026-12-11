//! POST /api/recover/verify: Forgot password (P0.14), step 2, check the code (body: `{ "account", "code" }`).
//! No sign-in needed; the account's email never leaves the server (server/src/recover.rs).

use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::{
    BAD_REQUEST, Fail, SERVER, http, json_response, origin_of, read_json, recover, serve,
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
    let body: recover::Verify = read_json(req).await?;
    let v = recover::verify(&http(), &body).await?;
    json_response(200, v, origin.as_deref()).map_err(|_| SERVER)
}
