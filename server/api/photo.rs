//! GET /api/photo?person=<id>: the 256 px profile photo, to a signed-in person allowed
//! to see it. Never a Drive link.

use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, Service, bytes_response, http, origin_of, photo, query_param, serve,
    signed_in,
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
    let person = query_param(&req, "person").ok_or(BAD_REQUEST)?;
    let client = http();
    let viewer = signed_in(&req, &client).await?;
    let drive = Drive::connect(&client).await?;
    let db = Service::new(&client)?;
    let bytes = photo::show(&drive, &db, &viewer, &person).await?;
    bytes_response(bytes, "image/jpeg", origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
