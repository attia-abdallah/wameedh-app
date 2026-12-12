//! P0.21 Delete account. The person types their username (or, without one, their email:
//! decided 12 Dec) and confirms in a sheet; this checks it again here, moves their files
//! on the club Drive to its trash, deletes the Supabase Auth user (the profile, answers,
//! contacts and the rest go with it: every table points at it `on delete cascade`), then
//! sends a copy to their email when Gmail is set up (R11: certificates stay, phase 4).

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::{BAD_REQUEST, Fail, SERVER, Service, UNREACHABLE};

#[derive(Deserialize)]
pub struct Delete {
    /// What the person typed in "Type your username to confirm".
    pub confirm: String,
    /// en, fr or ar: the language of the email copy.
    #[serde(default)]
    pub lang: String,
}

/// The typed text matches the username, or the email when there is no username,
/// whatever the case and the spaces around it.
pub fn confirmed(typed: &str, username: Option<&str>, email: &str) -> bool {
    let typed = typed.trim();
    match username.filter(|u| !u.is_empty()) {
        Some(u) => typed.eq_ignore_ascii_case(u),
        None => !email.is_empty() && typed.eq_ignore_ascii_case(email),
    }
}

pub async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    d: &Delete,
) -> Result<Value, Fail> {
    let user = db
        .json(db.admin(reqwest::Method::GET, &format!("users/{person}")))
        .await?;
    let email = user["email"].as_str().unwrap_or_default().to_string();
    let rows = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("profiles?id=eq.{person}&select=username"),
        ))
        .await?;
    let username = rows[0]["username"].as_str();
    if !confirmed(&d.confirm, username, &email) {
        return Err(BAD_REQUEST);
    }

    // Their files on the Drive go to its trash (30 days), best effort: a Drive that
    // isn't reachable must not keep the account alive.
    let files = db
        .json(db.request(
            reqwest::Method::GET,
            &format!("files?owner=eq.{person}&select=id,drive_id,thumb_drive_id"),
        ))
        .await?;
    if let Some(files) = files.as_array().filter(|f| !f.is_empty())
        && let Ok(drive) = Drive::connect(client).await
    {
        for f in files {
            for key in ["drive_id", "thumb_drive_id"] {
                if let Some(id) = f[key].as_str() {
                    drive.trash(id).await;
                }
            }
        }
        let _ = db
            .json(db.request(reqwest::Method::DELETE, &format!("files?owner=eq.{person}")))
            .await;
    }

    let res = db
        .admin(reqwest::Method::DELETE, &format!("users/{person}"))
        .send()
        .await
        .map_err(|_| UNREACHABLE)?;
    if !res.status().is_success() {
        return Err(SERVER);
    }

    let emailed = !email.is_empty() && crate::mail::send_deleted(&email, &d.lang).await;
    Ok(json!({ "deleted": true, "emailed": emailed }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_username_confirms_in_any_case() {
        assert!(confirmed(" Amina.BK ", Some("amina.bk"), "a@b.dz"));
        assert!(!confirmed("amina", Some("amina.bk"), "a@b.dz"));
        assert!(!confirmed("a@b.dz", Some("amina.bk"), "a@b.dz"));
    }

    #[test]
    fn without_a_username_the_email_confirms() {
        assert!(confirmed("Amina@Gmail.com", None, "amina@gmail.com"));
        assert!(confirmed("amina@gmail.com", Some(""), "amina@gmail.com"));
        assert!(!confirmed("", None, ""));
    }
}
