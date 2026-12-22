//! GET /api/photo?person=<id>: the 256 px profile photo, to a signed-in person allowed
//! to see it. `?media=<id>`: the small copy of a picture in Media (P5.01), to whoever may
//! see it, a visitor included; `&size=large` the same picture large (P5.03). Never a Drive link.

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
    let client = http();
    if let Some(item) = query_param(&req, "media") {
        // No token is a visitor; a token that no longer works is an error, not a visitor.
        let viewer = if req.headers().contains_key("authorization") {
            Some(signed_in(&req, &client).await?)
        } else {
            None
        };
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
    let person = query_param(&req, "person").ok_or(BAD_REQUEST)?;
    let viewer = signed_in(&req, &client).await?;
    let drive = Drive::connect(&client).await?;
    let db = Service::new(&client)?;
    let bytes = photo::show(&drive, &db, &viewer, &person).await?;
    bytes_response(bytes, "image/jpeg", origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
