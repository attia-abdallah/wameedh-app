//! What the server functions share: reading the request, answering in JSON with the
//! app's error codes (docs/error-codes.md), CORS for the desktop and phone apps, who is
//! signed in (Supabase Auth), Supabase with the service key, and Google Drive as
//! wameedhapp@gmail.com with the `drive.file` scope only.
//!
//! Every secret comes from the Vercel project's environment (pasted there by abdallah):
//! SUPABASE_URL, SUPABASE_ANON_KEY, SUPABASE_SERVICE_KEY, GOOGLE_CLIENT_ID,
//! GOOGLE_CLIENT_SECRET, GOOGLE_DRIVE_REFRESH_TOKEN. None is ever sent to the app.

pub mod account;
pub mod application;
pub mod badges;
pub mod check_files;
pub mod contacts;
pub mod drive;
pub mod emails;
pub mod font;
pub mod logistics;
pub mod mail;
pub mod media;
pub mod notify;
pub mod papers;
pub mod photo;
pub mod push;
pub mod question;
pub mod recap;
pub mod recover;
pub mod sessions;
pub mod tasks;
pub mod workshop;
pub mod workshop_tasks;

use http_body_util::BodyExt;
use serde::Deserialize;
use serde_json::{Value, json};
use vercel_runtime::{Error, Request, Response, ResponseBody};

/// An answer that ends the request early: an HTTP status and one of the app's codes.
#[derive(Debug, PartialEq)]
pub struct Fail {
    pub status: u16,
    pub code: &'static str,
}

impl Fail {
    pub const fn new(status: u16, code: &'static str) -> Self {
        Self { status, code }
    }
}

pub const NOT_SIGNED_IN: Fail = Fail::new(401, "A-401");
pub const NOT_ALLOWED: Fail = Fail::new(403, "A-403");
// A malformed request is an app bug; it says D-500 like any other server error.
pub const BAD_REQUEST: Fail = Fail::new(400, "D-500");
pub const SERVER: Fail = Fail::new(500, "D-500");
pub const UNREACHABLE: Fail = Fail::new(503, "D-503");
pub const TOO_BIG: Fail = Fail::new(413, "F-413");
pub const WRONG_TYPE: Fail = Fail::new(415, "F-415");
pub const DRIVE_FULL: Fail = Fail::new(507, "F-502");
/// The Drive didn't do what was asked.
pub const REFUSED: Fail = Fail::new(502, "F-502");

pub(crate) fn env(name: &str) -> Result<String, Fail> {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .ok_or(SERVER)
}

/// Origins allowed to call the functions from another address: the desktop and phone
/// apps (Tauri) and the local dev server. The web app at app.wameedh.tech is the same
/// origin and needs no header.
fn allowed_origin(origin: &str) -> bool {
    matches!(
        origin,
        "https://app.wameedh.tech"
            | "tauri://localhost"
            | "http://tauri.localhost"
            | "https://tauri.localhost"
            | "http://localhost:1420"
            | "http://127.0.0.1:1420"
    )
}

pub fn origin_of(req: &Request) -> Option<String> {
    req.headers()
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .filter(|o| allowed_origin(o))
        .map(str::to_string)
}

fn with_cors(mut b: http::response::Builder, origin: Option<&str>) -> http::response::Builder {
    if let Some(o) = origin {
        b = b
            .header("Access-Control-Allow-Origin", o)
            .header(
                "Access-Control-Allow-Headers",
                "authorization, content-type, range",
            )
            .header("Access-Control-Allow-Methods", "GET, POST, OPTIONS")
            .header("Access-Control-Max-Age", "86400")
            .header("Vary", "Origin");
    }
    b
}

pub fn json_response(
    status: u16,
    body: Value,
    origin: Option<&str>,
) -> Result<Response<ResponseBody>, Error> {
    Ok(with_cors(Response::builder(), origin)
        .status(status)
        .header("Content-Type", "application/json")
        .header("Cache-Control", "no-store")
        .body(ResponseBody::from(body))?)
}

pub fn bytes_response(
    bytes: Vec<u8>,
    mime: &str,
    origin: Option<&str>,
) -> Result<Response<ResponseBody>, Error> {
    Ok(with_cors(Response::builder(), origin)
        .status(200)
        .header("Content-Type", mime)
        .header("Cache-Control", "private, max-age=3600")
        .body(ResponseBody::from(bytes))?)
}

/// A file made here, saved under its name. Not kept: a certificate can be fixed.
pub fn file_response(
    bytes: Vec<u8>,
    mime: &str,
    name: &str,
    origin: Option<&str>,
) -> Result<Response<ResponseBody>, Error> {
    Ok(with_cors(Response::builder(), origin)
        .status(200)
        .header("Content-Type", mime)
        .header("Cache-Control", "private, no-store")
        .header("X-Content-Type-Options", "nosniff")
        .header(
            "Content-Disposition",
            format!("attachment; filename*=UTF-8''{}", percent(name)),
        )
        .body(ResponseBody::from(bytes))?)
}

/// A file anyone may load and keep for a year (a font, which never changes once
/// uploaded).
pub fn lasting_response(
    bytes: Vec<u8>,
    mime: &str,
    origin: Option<&str>,
) -> Result<Response<ResponseBody>, Error> {
    Ok(with_cors(Response::builder(), origin)
        .status(200)
        .header("Content-Type", mime)
        .header("Cache-Control", "public, max-age=31536000, immutable")
        .body(ResponseBody::from(bytes))?)
}

/// Any text, safe inside a header or an address.
fn percent(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'0'..=b'9' | b'A'..=b'Z' | b'a'..=b'z' | b'-' | b'_' | b'.' => {
                char::from(b).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

/// A Drive file passed on as it arrives, so its size doesn't matter (P5.04): a part for a
/// player, or the whole file to save under `save_as`.
pub fn stream_response(
    from: reqwest::Response,
    save_as: Option<&str>,
    origin: Option<&str>,
) -> Result<Response<ResponseBody>, Error> {
    let mut b = with_cors(Response::builder(), origin)
        .status(from.status().as_u16())
        .header("Accept-Ranges", "bytes")
        .header("Cache-Control", "private, no-store")
        .header("X-Content-Type-Options", "nosniff");
    for h in ["content-type", "content-length", "content-range"] {
        if let Some(v) = from.headers().get(h) {
            b = b.header(h, v.as_bytes());
        }
    }
    if let Some(name) = save_as {
        b = b.header(
            "Content-Disposition",
            format!("attachment; filename*=UTF-8''{}", percent(name)),
        );
    }
    let body = reqwest::Body::from(from).map_err(|e| Error::from(e.to_string()));
    Ok(b.body(ResponseBody(body.boxed()))?)
}

/// Runs a handler: answers the CORS preflight, turns a `Fail` into `{ "error": code }`.
pub async fn serve<F, Fut>(req: Request, handler: F) -> Result<Response<ResponseBody>, Error>
where
    F: FnOnce(Request) -> Fut,
    Fut: Future<Output = Result<Response<ResponseBody>, Fail>>,
{
    let origin = origin_of(&req);
    if req.method() == "OPTIONS" {
        return Ok(with_cors(Response::builder(), origin.as_deref())
            .status(204)
            .body(ResponseBody::from(()))?);
    }
    match handler(req).await {
        Ok(r) => Ok(r),
        Err(f) => json_response(f.status, json!({ "error": f.code }), origin.as_deref()),
    }
}

pub async fn read_json<T: serde::de::DeserializeOwned>(req: Request) -> Result<T, Fail> {
    read_json_of(req, 16 * 1024).await
}

/// As `read_json`, for a body that may be up to `most` bytes.
pub async fn read_json_of<T: serde::de::DeserializeOwned>(
    req: Request,
    most: usize,
) -> Result<T, Fail> {
    let bytes = req
        .into_body()
        .collect()
        .await
        .map_err(|_| BAD_REQUEST)?
        .to_bytes();
    if bytes.len() > most {
        return Err(BAD_REQUEST);
    }
    serde_json::from_slice(&bytes).map_err(|_| BAD_REQUEST)
}

pub fn query_param(req: &Request, name: &str) -> Option<String> {
    req.uri().query()?.split('&').find_map(|pair| {
        let (k, v) = pair.split_once('=')?;
        (k == name).then(|| v.to_string())
    })
}

pub fn http() -> reqwest::Client {
    reqwest::Client::new()
}

/// The signed-in person, from the bearer token the app sends (Supabase Auth checks it).
pub async fn signed_in(req: &Request, client: &reqwest::Client) -> Result<String, Fail> {
    let token = req
        .headers()
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .ok_or(NOT_SIGNED_IN)?
        .to_string();
    #[derive(Deserialize)]
    struct User {
        id: String,
    }
    let res = client
        .get(format!("{}/auth/v1/user", env("SUPABASE_URL")?))
        .header("apikey", env("SUPABASE_ANON_KEY")?)
        .bearer_auth(token)
        .send()
        .await
        .map_err(|_| UNREACHABLE)?;
    if res.status().as_u16() == 401 || res.status().as_u16() == 403 {
        return Err(NOT_SIGNED_IN);
    }
    if !res.status().is_success() {
        return Err(SERVER);
    }
    let user: User = res.json().await.map_err(|_| SERVER)?;
    Ok(user.id)
}

/// Supabase's REST API with the service key (row-level security does not apply; every
/// function checks the person first).
pub struct Service {
    url: String,
    key: String,
    client: reqwest::Client,
}

impl Service {
    pub fn new(client: &reqwest::Client) -> Result<Self, Fail> {
        Ok(Self {
            url: env("SUPABASE_URL")?,
            key: env("SUPABASE_SERVICE_KEY")?,
            client: client.clone(),
        })
    }

    pub fn request(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let b = self
            .client
            .request(method, format!("{}/rest/v1/{path}", self.url))
            .header("apikey", &self.key);
        // The new secret keys (sb_secret_...) go in `apikey` only; a legacy service_role
        // JWT also goes in Authorization.
        if self.key.starts_with("sb_secret_") {
            b
        } else {
            b.bearer_auth(&self.key)
        }
    }

    /// Supabase Auth's admin API (`/auth/v1/admin/...`) with the service key.
    pub fn admin(&self, method: reqwest::Method, path: &str) -> reqwest::RequestBuilder {
        let b = self
            .client
            .request(method, format!("{}/auth/v1/admin/{path}", self.url))
            .header("apikey", &self.key);
        if self.key.starts_with("sb_secret_") {
            b
        } else {
            b.bearer_auth(&self.key)
        }
    }

    pub async fn json(&self, b: reqwest::RequestBuilder) -> Result<Value, Fail> {
        let res = b.send().await.map_err(|_| UNREACHABLE)?;
        if !res.status().is_success() {
            return Err(SERVER);
        }
        let text = res.text().await.map_err(|_| SERVER)?;
        if text.is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|_| SERVER)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_apps_own_origins_get_cors() {
        assert!(allowed_origin("tauri://localhost"));
        assert!(allowed_origin("http://localhost:1420"));
        assert!(!allowed_origin("https://example.com"));
        assert!(!allowed_origin("https://app.wameedh.tech.example.com"));
    }
}
