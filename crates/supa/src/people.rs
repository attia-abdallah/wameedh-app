//! Titles and powers as the app sees them (`public.my_powers`), and the People list
//! (`public.people_list`, P0.30). Both are database functions: the database decides
//! who may see what.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// The view and edit parts of one power.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Parts {
    pub view: bool,
    pub edit: bool,
}

/// The signed-in person's club-wide powers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct MyPowers {
    pub app_admin: bool,
    #[serde(default)]
    pub powers: BTreeMap<String, Parts>,
}

impl MyPowers {
    /// The app admin holds every power, view and edit (abdallah, 12 Dec: the club
    /// account sees everything and does everything).
    pub fn get(&self, key: &str) -> Parts {
        if self.app_admin {
            return Parts {
                view: true,
                edit: true,
            };
        }
        self.powers.get(key).copied().unwrap_or_default()
    }
    /// Holds the view or the edit part of this power.
    pub fn sees(&self, key: &str) -> bool {
        let p = self.get(key);
        p.view || p.edit
    }
    /// Holds at least one part of one power: Manage appears.
    pub fn any(&self) -> bool {
        self.app_admin || self.powers.values().any(|p| p.view || p.edit)
    }
    /// May open People: sees people, or gives titles and powers (same rule as the
    /// database).
    pub fn people(&self) -> bool {
        self.sees("people") || self.sees("titles")
    }
}

/// A title someone holds: built-in ones carry a key the app translates.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TitleName {
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
}

/// One person in People. Email, phone and student ID arrive only with the people
/// power (view).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Person {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub titles: Vec<TitleName>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    /// `2025-10-01`: the day the account was made, in Algeria.
    pub since: String,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub student_id: Option<String>,
    /// R138: the other accounts with this student ID.
    #[serde(default)]
    pub same_student_id: Vec<String>,
}

impl Supa {
    async fn rpc(&self, session: &Session, name: &str, body: Value) -> Result<Value, ErrorCode> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/{name}", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&body)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        match res.status().as_u16() {
            200..=299 => res.json().await.map_err(|_| ErrorCode::D500),
            401 => Err(ErrorCode::A401),
            403 => Err(ErrorCode::A403),
            502..=504 => Err(ErrorCode::D503),
            _ => {
                // PostgREST answers 42501 (no power) as 403, older versions as 400.
                let body: Value = res.json().await.unwrap_or_default();
                Err(if body["code"] == "42501" {
                    ErrorCode::A403
                } else {
                    ErrorCode::D500
                })
            }
        }
    }

    pub async fn my_powers(&self, session: &Session) -> Result<MyPowers, ErrorCode> {
        let v = self.rpc(session, "my_powers", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.30. A-403 without the power to open People.
    pub async fn people_list(&self, session: &Session) -> Result<Vec<Person>, ErrorCode> {
        let v = self.rpc(session, "people_list", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_my_powers() {
        let p: MyPowers = serde_json::from_str(
            r#"{"app_admin":false,"powers":{"titles":{"view":false,"edit":true},"people":{"view":false,"edit":false}}}"#,
        )
        .unwrap();
        assert!(p.any());
        assert!(p.people());
        assert!(!p.get("people").view);
        assert!(!MyPowers::default().any());
    }

    #[test]
    fn reads_a_person_without_contacts() {
        let p: Person = serde_json::from_str(
            r#"{"id":"x","full_name":"Amina Belkacem","username":"amina.bk","titles":[{"name":"Media team","builtin":"media_team"}],"level":"L3","since":"2025-10-01","closed":false}"#,
        )
        .unwrap();
        assert_eq!(p.titles[0].builtin.as_deref(), Some("media_team"));
        assert!(p.email.is_none() && p.same_student_id.is_empty());
    }
}
