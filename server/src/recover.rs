//! Forgot password (P0.14). The account's email stays on the server: the app gets the
//! account's id and the email partly hidden (am…bk@gmail.com), or in full when that is
//! what the person typed (abdallah, 11 Dec).

use serde::Deserialize;
use serde_json::{Value, json};

use crate::{SERVER, Service, UNREACHABLE, env};

/// `amina.bk@gmail.com` → `am…bk@gmail.com`: enough to know which inbox to open.
pub fn hide_email(email: &str) -> String {
    let Some((local, domain)) = email.split_once('@') else {
        return "…".into();
    };
    let chars: Vec<char> = local.chars().collect();
    let shown: String = match chars.len() {
        0..=2 => format!(
            "{}…",
            chars.first().map(|c| c.to_string()).unwrap_or_default()
        ),
        3..=5 => format!("{}…{}", chars[0], chars[chars.len() - 1]),
        n => format!("{}{}…{}{}", chars[0], chars[1], chars[n - 2], chars[n - 1]),
    };
    format!("{shown}@{domain}")
}

fn typed_the_email(identifier: &str, email: &str) -> bool {
    identifier.trim().eq_ignore_ascii_case(email)
}

async fn rpc(db: &Service, name: &str, body: Value) -> Result<Value, crate::Fail> {
    db.json(
        db.request(reqwest::Method::POST, &format!("rpc/{name}"))
            .json(&body),
    )
    .await
}

fn auth_post(
    client: &reqwest::Client,
    path: &str,
    body: Value,
) -> Result<reqwest::RequestBuilder, crate::Fail> {
    Ok(client
        .post(format!("{}/auth/v1/{path}", env("SUPABASE_URL")?))
        .header("apikey", env("SUPABASE_ANON_KEY")?)
        .json(&body))
}

#[derive(Deserialize)]
pub struct Start {
    pub identifier: String,
}

/// Step 1: `{ status: "unknown" }`, or `{ status: "sent", account, email }` with the
/// email as it may be shown.
pub async fn start(client: &reqwest::Client, s: &Start) -> Result<Value, crate::Fail> {
    if s.identifier.trim().is_empty() || s.identifier.len() > 320 {
        return Ok(json!({ "status": "unknown" }));
    }
    let db = Service::new(client)?;
    let found = rpc(&db, "recovery_start", json!({ "identifier": s.identifier })).await?;
    if found["status"] != "ok" {
        return Ok(json!({ "status": "unknown" }));
    }
    let email = found["email"].as_str().ok_or(SERVER)?;
    let id = found["id"].as_str().ok_or(SERVER)?;
    let res = auth_post(client, "recover", json!({ "email": email }))?
        .send()
        .await
        .map_err(|_| UNREACHABLE)?;
    // 429: a code went out less than a minute ago; that code still works.
    if !res.status().is_success() && res.status().as_u16() != 429 {
        eprintln!("recover: {}", res.text().await.unwrap_or_default());
        return Err(crate::Fail::new(500, "N-500"));
    }
    let shown = if typed_the_email(&s.identifier, email) {
        email.to_string()
    } else {
        hide_email(email)
    };
    Ok(json!({ "status": "sent", "account": id, "email": shown }))
}

#[derive(Deserialize)]
pub struct Verify {
    pub account: String,
    pub code: String,
}

/// Step 2: `{ status: "wrong" | "expired" | "locked" }`, or `{ status: "ok", session }`.
pub async fn verify(client: &reqwest::Client, v: &Verify) -> Result<Value, crate::Fail> {
    if !crate::photo::is_uuid(&v.account)
        || v.code.len() != 6
        || !v.code.bytes().all(|b| b.is_ascii_digit())
    {
        return Ok(json!({ "status": "wrong" }));
    }
    let db = Service::new(client)?;
    let check = rpc(&db, "recovery_check", json!({ "account": v.account })).await?;
    let email = match check["status"].as_str() {
        Some("ok") => check["email"].as_str().ok_or(SERVER)?.to_string(),
        Some(other @ ("locked" | "expired")) => return Ok(json!({ "status": other })),
        _ => return Err(SERVER),
    };
    let res = auth_post(
        client,
        "verify",
        json!({ "type": "recovery", "email": email, "token": v.code }),
    )?
    .send()
    .await
    .map_err(|_| UNREACHABLE)?;
    if res.status().is_success() {
        let session: Value = res.json().await.map_err(|_| SERVER)?;
        rpc(&db, "recovery_done", json!({ "account": v.account })).await?;
        return Ok(json!({ "status": "ok", "session": session }));
    }
    if res.status().is_server_error() {
        return Err(UNREACHABLE);
    }
    let wrong = rpc(&db, "recovery_wrong", json!({ "account": v.account })).await?;
    let status = if wrong["status"] == "locked" {
        "locked"
    } else {
        "wrong"
    };
    Ok(json!({ "status": status }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hides_the_middle_of_the_address() {
        assert_eq!(hide_email("amina.bk@gmail.com"), "am…bk@gmail.com");
        assert_eq!(hide_email("nour@gmail.com"), "n…r@gmail.com");
        assert_eq!(hide_email("ab@x.dz"), "a…@x.dz");
    }

    #[test]
    fn the_typed_email_shows_in_full() {
        assert!(typed_the_email(
            " Amina.BK@gmail.com ",
            "amina.bk@gmail.com"
        ));
        assert!(!typed_the_email("amina.bk", "amina.bk@gmail.com"));
    }
}
