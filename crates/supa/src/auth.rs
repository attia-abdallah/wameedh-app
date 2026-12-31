//! Supabase Auth over its REST API. Sign-in is a password (vision 4, R88: no
//! two-factor); sign-up and Forgot password use an emailed code, sent through the
//! club's Gmail SMTP set in Supabase.
//!
//! Logging in with a username or phone number is resolved to the email by a
//! rate-limited database function (phase 0) before `sign_in_with_password`.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::SupaConfig;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Session {
    pub access_token: String,
    pub refresh_token: String,
    /// Seconds since 1970 when `access_token` stops working.
    pub expires_at: Option<i64>,
    pub user: User,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct User {
    pub id: String,
    pub email: Option<String>,
}

/// The GitHub account linked to somebody's (P2.20).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinkedGithub {
    /// What unlinking asks for.
    pub identity: String,
    pub login: String,
    /// The day it was linked, "2026-12-08".
    pub since: Option<String>,
}

impl AuthError {
    /// What the app says it was; without an answer, D-503.
    pub fn code(&self) -> String {
        match self {
            AuthError::Coded(c) => c.as_str().into(),
            _ => ErrorCode::D503.as_str().into(),
        }
    }
}

fn github_of(user: &serde_json::Value) -> Option<LinkedGithub> {
    let i = user
        .get("identities")?
        .as_array()?
        .iter()
        .find(|i| i["provider"] == "github")?;
    let data = &i["identity_data"];
    Some(LinkedGithub {
        identity: i["identity_id"].as_str()?.into(),
        login: data["user_name"]
            .as_str()
            .or_else(|| data["preferred_username"].as_str())?
            .into(),
        since: i["created_at"]
            .as_str()
            .and_then(|d| d.get(..10))
            .map(Into::into),
    })
}

#[derive(Debug, thiserror::Error)]
pub enum AuthError {
    /// Wrong email or password, or a wrong or expired code. The screen says which
    /// from the context; the server does not tell us more on purpose.
    #[error("credentials or code not accepted")]
    Rejected,
    /// Supabase answered with one of the app's coded errors (A-429, D-503, ...).
    #[error("{0}")]
    Coded(ErrorCode),
    #[error("network: {0}")]
    Network(#[from] reqwest::Error),
}

/// What Supabase said to a sign-up.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignUp {
    /// The account was made and a code went to the email (P0.12).
    CodeSent,
    /// An account already uses this email.
    Taken,
}

fn sign_up_answer(body: &serde_json::Value) -> SignUp {
    // The user is the body itself, or under "user" when a session comes with it.
    let user = body.get("user").unwrap_or(body);
    match user.get("identities").and_then(|i| i.as_array()) {
        Some(ids) if ids.is_empty() => SignUp::Taken,
        _ => SignUp::CodeSent,
    }
}

/// The end of a log in attempt.
#[derive(Debug, Clone, PartialEq)]
pub enum LoginResult {
    Session(Box<Session>),
    /// Anything but a right password on a verified, open account.
    Refused(LoginCheck),
}

/// What `public.check_login` found (supabase/migrations/..._accounts.sql).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "status", rename_all = "lowercase")]
pub enum LoginCheck {
    /// The password is right; sign in with this email.
    Ok { email: String },
    /// The password is right but the email was never verified: P0.12.
    Unverified { email: String },
    /// Wrong password, `tries` of `max`.
    Wrong { tries: u8, max: u8 },
    /// No account uses this username, email or phone.
    Unknown,
    /// Five wrong passwords: wait 15 minutes (A-429).
    Locked,
    /// An admin closed the account (A-410, R138). With the right password P0.22 also
    /// learns which account (username, else email), the day it was closed in Algeria,
    /// and whether another account holds the same student ID.
    Closed {
        #[serde(default)]
        username: Option<String>,
        #[serde(default)]
        email: Option<String>,
        #[serde(default)]
        closed_on: Option<String>,
        #[serde(default)]
        other: bool,
    },
}

/// Which emailed code is being checked.
#[derive(Debug, Clone, Copy)]
pub enum CodeKind {
    /// P0.12 Verify your email.
    Signup,
    /// P0.14 Forgot password.
    Recovery,
    /// P0.19: the code sent to a new email address.
    EmailChange,
}

pub struct Auth<'a> {
    config: &'a SupaConfig,
    http: &'a reqwest::Client,
}

impl<'a> Auth<'a> {
    pub(crate) fn new(config: &'a SupaConfig, http: &'a reqwest::Client) -> Self {
        Self { config, http }
    }

    fn url(&self, path: &str) -> String {
        format!("{}/auth/v1/{path}", self.config.url)
    }

    async fn post(
        &self,
        path: &str,
        bearer: Option<&str>,
        body: serde_json::Value,
    ) -> Result<reqwest::Response, AuthError> {
        let mut req = self
            .http
            .post(self.url(path))
            .header("apikey", &self.config.anon_key)
            .json(&body);
        if let Some(token) = bearer {
            req = req.bearer_auth(token);
        }
        let res = req.send().await?;
        check(res).await
    }

    /// P0.10 first step: finds the account from a username, an email or a phone, checks
    /// the password and counts wrong ones in the database.
    pub async fn check_login(
        &self,
        identifier: &str,
        password: &str,
    ) -> Result<LoginCheck, AuthError> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/check_login", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&self.config.anon_key)
            .json(&json!({ "identifier": identifier, "password": password }))
            .send()
            .await?;
        let res = check(res).await?;
        Ok(res.json().await?)
    }

    /// P0.10 Log in: `check_login`, then Supabase Auth's password grant with the email
    /// it returned.
    pub async fn log_in(&self, identifier: &str, password: &str) -> Result<LoginResult, AuthError> {
        match self.check_login(identifier, password).await? {
            LoginCheck::Ok { email } => Ok(LoginResult::Session(Box::new(
                self.sign_in_with_password(&email, password).await?,
            ))),
            other => Ok(LoginResult::Refused(other)),
        }
    }

    /// Supabase Auth's password grant (used by `log_in`).
    pub async fn sign_in_with_password(
        &self,
        email: &str,
        password: &str,
    ) -> Result<Session, AuthError> {
        let res = self
            .post(
                "token?grant_type=password",
                None,
                json!({ "email": email, "password": password }),
            )
            .await?;
        Ok(res.json().await?)
    }

    /// P0.11 Create an account: full name, email, password. Supabase emails a code.
    /// With email confirmations on, Supabase answers an email that already has an
    /// account with a user that has no identities, instead of an error (so strangers
    /// can't test addresses); that answer is `Taken`.
    pub async fn sign_up(
        &self,
        full_name: &str,
        email: &str,
        password: &str,
        lang: &str,
    ) -> Result<SignUp, AuthError> {
        let res = self
            .post(
                "signup",
                None,
                // The language picks the code emails' language (supabase/templates).
                json!({ "email": email, "password": password, "data": { "full_name": full_name, "lang": lang } }),
            )
            .await?;
        let body: serde_json::Value = res.json().await?;
        Ok(sign_up_answer(&body))
    }

    /// P0.12 and P0.14: check the emailed code. A right code opens a session.
    pub async fn verify_code(
        &self,
        email: &str,
        code: &str,
        kind: CodeKind,
    ) -> Result<Session, AuthError> {
        let kind = match kind {
            CodeKind::Signup => "signup",
            CodeKind::Recovery => "recovery",
            CodeKind::EmailChange => "email_change",
        };
        let res = self
            .post(
                "verify",
                None,
                json!({ "type": kind, "email": email, "token": code }),
            )
            .await?;
        Ok(res.json().await?)
    }

    /// P0.12 Resend.
    pub async fn resend_signup_code(&self, email: &str) -> Result<(), AuthError> {
        self.post("resend", None, json!({ "type": "signup", "email": email }))
            .await?;
        Ok(())
    }

    /// P0.19: asks for the account's email to change; Supabase sends a code to the new
    /// address, and the change happens once that code is checked (`EmailChange`).
    pub async fn change_email(&self, session: &Session, email: &str) -> Result<(), AuthError> {
        let res = self
            .http
            .put(self.url("user"))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&json!({ "email": email }))
            .send()
            .await?;
        check(res).await?;
        Ok(())
    }

    /// Resend for an email change.
    pub async fn resend_email_change_code(&self, email: &str) -> Result<(), AuthError> {
        self.post(
            "resend",
            None,
            json!({ "type": "email_change", "email": email }),
        )
        .await?;
        Ok(())
    }

    /// P0.14 Forgot password: emails a recovery code.
    pub async fn send_recovery_code(&self, email: &str) -> Result<(), AuthError> {
        self.post("recover", None, json!({ "email": email }))
            .await?;
        Ok(())
    }

    /// P0.14 last step: set the new password with the session the code opened.
    pub async fn set_password(&self, session: &Session, password: &str) -> Result<(), AuthError> {
        let res = self
            .http
            .put(self.url("user"))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&json!({ "password": password }))
            .send()
            .await?;
        check(res).await?;
        Ok(())
    }

    pub async fn refresh(&self, refresh_token: &str) -> Result<Session, AuthError> {
        let res = self
            .post(
                "token?grant_type=refresh_token",
                None,
                json!({ "refresh_token": refresh_token }),
            )
            .await?;
        Ok(res.json().await?)
    }

    /// P0.14: after a new password, every other device is logged out.
    /// GitHub linking (P0.19): the GitHub page to open; GitHub sends the person back to
    /// `redirect_to` (Supabase identity linking, which must be on in the project).
    pub async fn link_identity_url(
        &self,
        session: &Session,
        provider: &str,
        redirect_to: &str,
    ) -> Result<String, AuthError> {
        #[derive(serde::Deserialize)]
        struct Link {
            url: String,
        }
        let res = self
            .http
            .get(self.url("user/identities/authorize"))
            .query(&[
                ("provider", provider),
                ("redirect_to", redirect_to),
                ("skip_http_redirect", "true"),
            ])
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .send()
            .await?;
        let res = check(res).await?;
        Ok(res.json::<Link>().await?.url)
    }

    /// P2.20: the GitHub account linked to theirs, if any.
    pub async fn linked_github(
        &self,
        session: &Session,
    ) -> Result<Option<LinkedGithub>, AuthError> {
        let res = self
            .http
            .get(self.url("user"))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .send()
            .await?;
        Ok(github_of(&check(res).await?.json().await?))
    }

    /// P2.20 Unlink. The account's own email stays its way in.
    pub async fn unlink_identity(&self, session: &Session, id: &str) -> Result<(), AuthError> {
        let res = self
            .http
            .delete(self.url(&format!("user/identities/{id}")))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .send()
            .await?;
        check(res).await.map(|_| ())
    }

    pub async fn sign_out_others(&self, session: &Session) -> Result<(), AuthError> {
        self.post(
            "logout?scope=others",
            Some(&session.access_token),
            json!({}),
        )
        .await?;
        Ok(())
    }

    pub async fn sign_out(&self, session: &Session) -> Result<(), AuthError> {
        self.post("logout", Some(&session.access_token), json!({}))
            .await?;
        Ok(())
    }
}

/// Turns Supabase Auth's answers into the app's errors.
async fn check(res: reqwest::Response) -> Result<reqwest::Response, AuthError> {
    let status = res.status().as_u16();
    if res.status().is_success() {
        return Ok(res);
    }
    Err(match status {
        400 | 401 | 403 | 422 => {
            // Supabase uses 400 and 422 for wrong credentials and wrong codes. A
            // "user_banned" answer means an admin closed the account (A-410, R138).
            let body: serde_json::Value = res.json().await.unwrap_or_default();
            let code = body
                .get("error_code")
                .or_else(|| body.get("code"))
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            if code == "user_banned" {
                AuthError::Coded(ErrorCode::A410)
            } else {
                AuthError::Rejected
            }
        }
        429 => AuthError::Coded(ErrorCode::A429),
        502..=504 | 540 => AuthError::Coded(ErrorCode::D503),
        _ => {
            let body: serde_json::Value = res.json().await.unwrap_or_default();
            AuthError::Coded(server_error(&body))
        }
    })
}

/// A 500 from Supabase Auth: N-500 when the code email couldn't be sent ("Error
/// sending confirmation email", Gmail refusing the SMTP login), D-500 otherwise.
fn server_error(body: &serde_json::Value) -> ErrorCode {
    let text = ["msg", "message", "error_description", "error"]
        .iter()
        .filter_map(|k| body.get(*k).and_then(|v| v.as_str()))
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    if text.contains("sending") && text.contains("email") {
        ErrorCode::N500
    } else {
        ErrorCode::D500
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mail_failure_is_n500() {
        let body = serde_json::json!({"code": 500, "error_code": "unexpected_failure", "msg": "Error sending confirmation email"});
        assert_eq!(server_error(&body), ErrorCode::N500);
        assert_eq!(
            server_error(&serde_json::json!({"msg": "Database error"})),
            ErrorCode::D500
        );
    }

    #[test]
    fn tells_a_taken_email_from_a_new_account() {
        let read = |s: &str| sign_up_answer(&serde_json::from_str(s).unwrap());
        assert_eq!(read(r#"{"id":"x","identities":[]}"#), SignUp::Taken);
        let user = json!({ "identities": [
            { "identity_id": "e", "provider": "email", "identity_data": {} },
            { "identity_id": "g", "provider": "github", "created_at": "2026-12-08T09:00:00Z",
              "identity_data": { "user_name": "rayan-b" } } ] });
        let g = github_of(&user).unwrap();
        assert_eq!((g.identity.as_str(), g.login.as_str()), ("g", "rayan-b"));
        assert_eq!(g.since.as_deref(), Some("2026-12-08"));
        assert_eq!(github_of(&json!({ "identities": [] })), None);
        assert_eq!(
            read(r#"{"id":"x","identities":[{"id":"y"}]}"#),
            SignUp::CodeSent
        );
        assert_eq!(
            read(r#"{"user":{"id":"x","identities":[{"id":"y"}]}}"#),
            SignUp::CodeSent
        );
    }

    #[test]
    fn reads_every_answer_of_check_login() {
        let read = |s: &str| serde_json::from_str::<LoginCheck>(s).unwrap();
        assert_eq!(
            read(r#"{"status":"ok","email":"a@b.c"}"#),
            LoginCheck::Ok {
                email: "a@b.c".into()
            }
        );
        assert_eq!(
            read(r#"{"status":"unverified","email":"a@b.c"}"#),
            LoginCheck::Unverified {
                email: "a@b.c".into()
            }
        );
        assert_eq!(
            read(r#"{"status":"wrong","tries":2,"max":5}"#),
            LoginCheck::Wrong { tries: 2, max: 5 }
        );
        assert_eq!(read(r#"{"status":"unknown"}"#), LoginCheck::Unknown);
        assert_eq!(read(r#"{"status":"locked"}"#), LoginCheck::Locked);
        assert_eq!(
            read(r#"{"status":"closed"}"#),
            LoginCheck::Closed {
                username: None,
                email: None,
                closed_on: None,
                other: false
            }
        );
        assert_eq!(
            read(
                r#"{"status":"closed","username":"rayan2005","email":"r@b.c","closed_on":"2026-12-09","other":true}"#
            ),
            LoginCheck::Closed {
                username: Some("rayan2005".into()),
                email: Some("r@b.c".into()),
                closed_on: Some("2026-12-09".into()),
                other: true
            }
        );
    }
}
