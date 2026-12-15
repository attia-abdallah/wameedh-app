//! GET /api/font?id=<font id>: an uploaded font file (P0.44), to anyone, cached for a
//! year. The app loads it at launch, before anyone signs in.

use vercel_runtime::{Error, Request, Response, ResponseBody, run, service_fn};
use wameedh_server::drive::Drive;
use wameedh_server::{
    BAD_REQUEST, Fail, Service, font, http, lasting_response, origin_of, query_param, serve,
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
    let id = query_param(&req, "id").ok_or(BAD_REQUEST)?;
    let client = http();
    let drive = Drive::connect(&client).await?;
    let db = Service::new(&client)?;
    let (bytes, mime) = font::show(&drive, &db, &id).await?;
    lasting_response(bytes, mime, origin.as_deref()).map_err(|_| wameedh_server::SERVER)
}
