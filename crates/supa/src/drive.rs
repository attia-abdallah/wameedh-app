//! Uploads to the club Drive through the server functions (server/api/drive): the
//! server makes a one-time link, the picture goes from the device straight to Drive,
//! then the server checks it and records it. No Google key ever reaches the app.

use serde::Deserialize;
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// Where the server functions answer: the web app's own address, which the desktop and
/// phone apps call too. A build can point elsewhere with `WAMEEDH_SERVER_URL`.
pub fn server_url() -> &'static str {
    option_env!("WAMEEDH_SERVER_URL")
        .filter(|u| !u.is_empty())
        .unwrap_or("https://app.wameedh.tech")
}

#[derive(Deserialize)]
struct Failed {
    error: String,
}

/// The function's error code, or D-500 when it answered something unexpected.
/// The address of a picture's small copy in Media (P5.01).
pub(crate) fn media_url(item: &str) -> String {
    format!(
        "{}/api/photo?media={item}",
        server_url().trim_end_matches('/')
    )
}

/// The address of a workshop's picture (P1.13); `picture` changes with it, so a kept copy
/// is never an old one.
pub(crate) fn workshop_picture_url(workshop: &str, picture: &str) -> String {
    format!(
        "{}/api/photo?workshop={workshop}&v={picture}",
        server_url().trim_end_matches('/')
    )
}

/// The address of a form's picture (P1.20); `still` for a GIF that doesn't move.
pub(crate) fn question_picture_url(picture: &str, still: bool) -> String {
    format!(
        "{}/api/photo?question_picture={picture}{}",
        server_url().trim_end_matches('/'),
        if still { "&still=1" } else { "" }
    )
}

/// The address of an item's photo (P9.01); `photo` changes with it.
pub(crate) fn item_photo_url(item: &str, photo: &str) -> String {
    format!(
        "{}/api/photo?item={item}&v={photo}",
        server_url().trim_end_matches('/')
    )
}

pub(crate) async fn code_of(res: reqwest::Response) -> ErrorCode {
    res.json::<Failed>()
        .await
        .ok()
        .and_then(|f| ErrorCode::parse(&f.error))
        .unwrap_or(ErrorCode::D500)
}

impl Supa {
    pub(crate) async fn call(
        &self,
        session: &Session,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, ErrorCode> {
        let res = self
            .http
            .post(format!("{}/api/{path}", server_url().trim_end_matches('/')))
            .bearer_auth(&session.access_token)
            .json(&body)
            .send()
            .await
            .map_err(|_| ErrorCode::F500)?;
        if !res.status().is_success() {
            return Err(code_of(res).await);
        }
        res.json().await.map_err(|_| ErrorCode::D500)
    }

    /// Uploads the profile photo (P0.13, P0.19) and makes it the person's photo.
    /// Errors: F-413, F-415 (checked again by the server), F-500 (the upload stopped),
    /// F-502 (Drive refused), A-401 (signed out).
    pub async fn upload_profile_photo(
        &self,
        session: &Session,
        name: &str,
        mime: &str,
        bytes: Vec<u8>,
    ) -> Result<(), ErrorCode> {
        let link = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "profile_photo", "name": name, "mime": mime, "size": bytes.len() }),
            )
            .await?;
        let url = link["upload_url"].as_str().ok_or(ErrorCode::D500)?;
        let res = self
            .http
            .put(url)
            .header("Content-Type", mime)
            .body(bytes)
            .send()
            .await
            .map_err(|_| ErrorCode::F500)?;
        if !res.status().is_success() {
            return Err(if res.status().as_u16() == 403 {
                ErrorCode::F502
            } else {
                ErrorCode::F500
            });
        }
        #[derive(Deserialize)]
        struct Uploaded {
            id: String,
        }
        let up: Uploaded = res.json().await.map_err(|_| ErrorCode::F500)?;
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "profile_photo", "drive_id": up.id }),
        )
        .await?;
        Ok(())
    }

    /// The address of a person's 256 px photo, through the server (never a Drive link).
    /// The app fetches it with the session's token.
    pub fn photo_url(person: &str) -> String {
        format!(
            "{}/api/photo?person={person}",
            server_url().trim_end_matches('/')
        )
    }

    /// The person's small photo as bytes, or `None` when they have none.
    pub async fn photo(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<Option<Vec<u8>>, ErrorCode> {
        let res = self
            .http
            .get(Self::photo_url(person))
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if res.status().as_u16() == 404 {
            return Ok(None);
        }
        if !res.status().is_success() {
            return Err(code_of(res).await);
        }
        Ok(Some(
            res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_is_the_web_apps_address() {
        assert!(server_url().starts_with("https://"));
        assert!(Supa::photo_url("abc").ends_with("/api/photo?person=abc"));
    }
}
