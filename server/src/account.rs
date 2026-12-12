//! P0.21 Delete account. The person types their username (or, without one, their email:
//! decided 12 Dec), gets a 6-digit code by email (abdallah, 12 Dec) and enters it; this
//! checks both again here, moves their files
//! on the club Drive to its trash, deletes the Supabase Auth user (the profile, answers,
//! contacts and the rest go with it: every table points at it `on delete cascade`), then
//! sends a copy to their email when Gmail is set up (R11: certificates stay, phase 4).

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::{BAD_REQUEST, Fail, SERVER, Service, UNREACHABLE};

/// Refusals the app shows on the code field, as P0.12 does.
pub const CODE_WRONG: Fail = Fail::new(422, "code-wrong");
pub const CODE_EXPIRED: Fail = Fail::new(422, "code-expired");
pub const TOO_MANY: Fail = Fail::new(429, "A-429");
/// Gmail didn't take the code email.
pub const NOT_SENT: Fail = Fail::new(502, "N-500");

#[derive(Deserialize)]
pub struct SendCode {
    pub confirm: String,
    #[serde(default)]
    pub lang: String,
}

#[derive(Deserialize)]
pub struct Delete {
    /// What the person typed in "Type your username to confirm".
    pub confirm: String,
    /// The 6-digit code from the email.
    pub code: String,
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

/// The account's email, once the typed confirmation matches.
async fn check_confirm(db: &Service, person: &str, typed: &str) -> Result<String, Fail> {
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
    if !confirmed(typed, rows[0]["username"].as_str(), &email) {
        return Err(BAD_REQUEST);
    }
    Ok(email)
}

/// "a…a@gmail.com": enough for the person to recognise their address on the screen.
pub fn masked(email: &str) -> String {
    let Some((name, domain)) = email.split_once('@') else {
        return String::new();
    };
    let chars: Vec<char> = name.chars().collect();
    match chars.len() {
        0 => String::new(),
        1 | 2 => format!("{}…@{domain}", chars[0]),
        n => format!("{}{}…{}@{domain}", chars[0], chars[1], chars[n - 1]),
    }
}

/// Step 1: emails the code. Errors: A-429 (one a minute), N-500 (Gmail refused).
pub async fn send_code(db: &Service, person: &str, s: &SendCode) -> Result<Value, Fail> {
    let email = check_confirm(db, person, &s.confirm).await?;
    let code = db
        .json(
            db.request(reqwest::Method::POST, "rpc/delete_code_new")
                .json(&json!({ "person": person })),
        )
        .await?;
    let Some(code) = code.as_str() else {
        return Err(TOO_MANY);
    };
    if !crate::mail::send_delete_code(&email, &s.lang, code).await {
        return Err(NOT_SENT);
    }
    Ok(json!({ "sent": true, "to": masked(&email) }))
}

pub async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    d: &Delete,
) -> Result<Value, Fail> {
    let email = check_confirm(db, person, &d.confirm).await?;
    let answer = db
        .json(
            db.request(reqwest::Method::POST, "rpc/delete_code_check")
                .json(&json!({ "person": person, "code": d.code })),
        )
        .await?;
    match answer.as_str() {
        Some("ok") => {}
        Some("wrong") => return Err(CODE_WRONG),
        Some("too_many") => return Err(TOO_MANY),
        _ => return Err(CODE_EXPIRED),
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
    fn the_email_is_masked() {
        assert_eq!(masked("amina.bk@gmail.com"), "am…k@gmail.com");
        assert_eq!(masked("ab@x.dz"), "a…@x.dz");
        assert_eq!(masked("nope"), "");
    }

    #[test]
    fn without_a_username_the_email_confirms() {
        assert!(confirmed("Amina@Gmail.com", None, "amina@gmail.com"));
        assert!(confirmed("amina@gmail.com", Some(""), "amina@gmail.com"));
        assert!(!confirmed("", None, ""));
    }
}
