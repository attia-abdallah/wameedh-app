//! GET /api/health: answers when the server functions are deployed and running.
//! Used by the release check and the keep-awake workflow. Says nothing about the
//! database or secrets.

use serde_json::{Value, json};
use vercel_runtime::{Error, Request, run, service_fn};

#[tokio::main]
async fn main() -> Result<(), Error> {
    run(service_fn(handler)).await
}

async fn handler(_req: Request) -> Result<Value, Error> {
    Ok(json!({ "ok": true, "version": env!("CARGO_PKG_VERSION") }))
}
