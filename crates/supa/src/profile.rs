//! Profile questions and answers (P0.13, P0.19; migration `profile_questions`).
//!
//! The questions are rows the app admin edits (P0.40); this crate reads them, reads the
//! signed-in person's answers, and saves through `public.save_profile`, which checks
//! formats, uniqueness and locks in the database.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Supa;
use crate::auth::{AuthError, Session};
use wameedh_core::ErrorCode;

/// Words in the three languages; English is always there.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Default)]
pub struct Words {
    /// English is the default: always shown when the reader's language is missing. Kept
    /// empty rather than failing if stored words ever lack it.
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub fr: Option<String>,
    #[serde(default)]
    pub ar: Option<String>,
}

impl Words {
    /// The words for a language tag (`en`, `fr`, `ar`). English when that language is
    /// missing or blank (abdallah, 17 Dec: "it just shows them the thing in english").
    pub fn get(&self, lang: &str) -> &str {
        match lang {
            "fr" => self.fr.as_deref(),
            "ar" => self.ar.as_deref(),
            _ => None,
        }
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(&self.en)
    }

    /// Whether French and Arabic are written too (the application form's language note).
    pub fn in_all(&self) -> bool {
        [&self.fr, &self.ar]
            .iter()
            .all(|w| w.as_deref().is_some_and(|w| !w.trim().is_empty()))
    }
}

/// One option of a choice or dropdown question.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Choice {
    pub value: String,
    /// For a question that follows another: the answer this option belongs to (a group's
    /// level).
    #[serde(default, rename = "for", skip_serializing_if = "Option::is_none")]
    pub for_answer: Option<String>,
    #[serde(flatten)]
    pub words: Words,
}

/// The form-builder field types (vision 7.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum QuestionKind {
    Photo,
    Username,
    Phone,
    ShortText,
    LongText,
    Number,
    Email,
    Choice,
    MultiChoice,
    Dropdown,
    YesNo,
    Date,
    File,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Question {
    pub id: String,
    pub key: String,
    pub kind: QuestionKind,
    pub label: Words,
    #[serde(default)]
    pub hint: Option<Words>,
    #[serde(default)]
    pub options: Option<Vec<Choice>>,
    #[serde(default)]
    pub pattern: Option<String>,
    pub required: bool,
    pub locks: bool,
    /// The question whose answer picks this one's options (Group follows Level).
    #[serde(default)]
    pub follows: Option<String>,
    /// Asked only when each listed question has the listed answer (Group: IGEE students).
    #[serde(default)]
    pub shown_when: Option<serde_json::Map<String, Value>>,
}

#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
pub struct Answer {
    pub question: String,
    pub value: Value,
    pub unlocked: bool,
}

/// The profile row's part of the answers.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, Default)]
pub struct ProfileRow {
    pub username: Option<String>,
    pub phone: Option<String>,
    /// Set when the person has a photo (shown through `/api/photo`).
    #[serde(default)]
    pub photo: Option<String>,
}

/// One contact method (P0.19, R70): `phone`, `email`, `linkedin`, `instagram`, `telegram`
/// or `github`. Phone and email carry no value (the account's own are shown); Telegram and
/// GitHub are linked, never typed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Contact {
    pub kind: String,
    #[serde(default)]
    pub value: Option<String>,
    pub public: bool,
}

/// What `save_profile` answered.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "status", rename_all = "snake_case")]
pub enum Saved {
    Ok,
    /// The username (with two free ones) or the phone belongs to another account.
    Taken {
        key: String,
        #[serde(default)]
        suggestions: Vec<String>,
    },
    /// An answer is not in its format (username, phone, student ID).
    Invalid {
        key: String,
    },
    /// A locked answer was changed; nothing was saved.
    Locked,
}

impl Supa {
    async fn get_rows<T: serde::de::DeserializeOwned>(
        &self,
        session: &Session,
        table: &str,
        select: &str,
        filter: Option<(&str, &str)>,
        order: Option<&str>,
    ) -> Result<T, AuthError> {
        let mut q = self
            .rest(Some(&session.access_token))
            .from(table)
            .select(select);
        if let Some((col, val)) = filter {
            q = q.eq(col, val);
        }
        if let Some(o) = order {
            q = q.order(o);
        }
        let res = q
            .execute()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
        if !res.status().is_success() {
            return Err(AuthError::Coded(ErrorCode::D500));
        }
        let body = res
            .text()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
        serde_json::from_str(&body).map_err(|_| AuthError::Coded(ErrorCode::D500))
    }

    /// The active profile questions, in the admin's order.
    pub async fn profile_questions(&self, session: &Session) -> Result<Vec<Question>, AuthError> {
        self.get_rows(
            session,
            "profile_questions",
            "id,key,kind,label,hint,options,pattern,required,locks,follows,shown_when",
            None,
            Some("position.asc"),
        )
        .await
    }

    /// The signed-in person's answers (row-level security: only their own).
    pub async fn my_answers(&self, session: &Session) -> Result<Vec<Answer>, AuthError> {
        self.get_rows(
            session,
            "profile_answers",
            "question,value,unlocked",
            None,
            None,
        )
        .await
    }

    /// The username and phone, kept on the profile row.
    pub async fn my_profile_row(&self, session: &Session) -> Result<ProfileRow, AuthError> {
        let rows: Vec<ProfileRow> = self
            .get_rows(
                session,
                "profiles",
                "username,phone,photo",
                Some(("id", &session.user.id)),
                None,
            )
            .await?;
        Ok(rows.into_iter().next().unwrap_or_default())
    }

    /// Saves the answers given, keyed by question key.
    /// Everything Me shows (P0.17): the name, the username, the level and group answers,
    /// and how many questions are left, counted as P0.13 counts them.
    pub async fn me(&self, session: &Session) -> Result<crate::Profile, AuthError> {
        let mut me = self.my_profile(session).await?;
        let questions = self.profile_questions(session).await?;
        let answers = self.my_answers(session).await?;
        let row = self.my_profile_row(session).await?;
        let text = |key: &str| -> Option<String> {
            let q = questions.iter().find(|q| q.key == key)?;
            let a = answers.iter().find(|a| a.question == q.id)?;
            match &a.value {
                serde_json::Value::String(s) if !s.trim().is_empty() => Some(s.clone()),
                serde_json::Value::Number(n) => Some(n.to_string()),
                _ => None,
            }
        };
        me.level = text("level");
        me.group = text("group");
        me.left = questions
            .iter()
            .filter(|q| match q.kind {
                QuestionKind::Username => row.username.is_none(),
                QuestionKind::Phone => row.phone.is_none(),
                QuestionKind::Photo => row.photo.is_none(),
                _ => !answers.iter().any(|a| {
                    a.question == q.id && !a.value.is_null() && a.value != serde_json::json!("")
                }),
            })
            .count() as u32;
        Ok(me)
    }

    /// The signed-in person's contact methods (others' public ones are left out).
    pub async fn my_contacts(&self, session: &Session) -> Result<Vec<Contact>, AuthError> {
        self.get_rows(
            session,
            "contacts",
            "kind,value,public",
            Some(("person", &session.user.id)),
            None,
        )
        .await
    }

    /// Writes the contact rows given (added or changed) and removes the kinds listed.
    pub async fn save_contacts(
        &self,
        session: &Session,
        rows: &[Contact],
        removed: &[String],
    ) -> Result<(), AuthError> {
        let base = format!("{}/rest/v1/contacts", self.config.url);
        if !rows.is_empty() {
            let res = self
                .http
                .post(format!("{base}?on_conflict=person,kind"))
                .header("apikey", &self.config.anon_key)
                .header("Prefer", "resolution=merge-duplicates,return=minimal")
                .bearer_auth(&session.access_token)
                .json(rows)
                .send()
                .await
                .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
            if !res.status().is_success() {
                return Err(AuthError::Coded(ErrorCode::D500));
            }
        }
        if !removed.is_empty() {
            let res = self
                .http
                .delete(format!(
                    "{base}?person=eq.{}&kind=in.({})",
                    session.user.id,
                    removed.join(",")
                ))
                .header("apikey", &self.config.anon_key)
                .bearer_auth(&session.access_token)
                .send()
                .await
                .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
            if !res.status().is_success() {
                return Err(AuthError::Coded(ErrorCode::D500));
            }
        }
        Ok(())
    }

    /// After GitHub is linked: copies the GitHub username into contacts and returns it.
    pub async fn sync_github(&self, session: &Session) -> Result<Option<String>, AuthError> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/sync_github", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
        if !res.status().is_success() {
            return Err(AuthError::Coded(ErrorCode::D500));
        }
        res.json()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D500))
    }

    /// P0.22: the person's suspension not yet read (R12), without the log reason.
    pub async fn my_suspension(&self, session: &Session) -> Result<Option<Suspension>, AuthError> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/my_suspension", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&serde_json::json!({}))
            .send()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
        if !res.status().is_success() {
            return Err(AuthError::Coded(ErrorCode::D500));
        }
        res.json()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D500))
    }

    /// P0.22 "Understood": it never shows again.
    pub async fn suspension_seen(&self, session: &Session, id: &str) -> Result<(), AuthError> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/suspension_seen", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&serde_json::json!({ "suspension": id }))
            .send()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
        if !res.status().is_success() {
            return Err(AuthError::Coded(ErrorCode::D500));
        }
        Ok(())
    }

    pub async fn save_profile(
        &self,
        session: &Session,
        answers: &Value,
    ) -> Result<Saved, AuthError> {
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/save_profile", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .json(&serde_json::json!({ "answers": answers }))
            .send()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D503))?;
        if !res.status().is_success() {
            return Err(AuthError::Coded(ErrorCode::D500));
        }
        res.json()
            .await
            .map_err(|_| AuthError::Coded(ErrorCode::D500))
    }
}

/// What `public.my_suspension` returns (supabase/migrations/..._standing.sql).
#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize)]
pub struct Suspension {
    pub id: String,
    /// `2026-12-03`, a day in Algeria.
    pub since: String,
    #[serde(default)]
    pub until: Option<String>,
    pub message: String,
    pub from_name: String,
    #[serde(default)]
    pub from_title: Option<String>,
}

#[cfg(test)]
mod tests {
    #[test]
    fn missing_or_blank_languages_show_the_english() {
        let only_en: super::Words =
            serde_json::from_str(r#"{"en": "Why do you want to join?"}"#).unwrap();
        assert_eq!(only_en.get("fr"), "Why do you want to join?");
        assert_eq!(only_en.get("ar"), "Why do you want to join?");
        let nulls: super::Words =
            serde_json::from_str(r#"{"en": "Yes", "fr": null, "ar": "  "}"#).unwrap();
        assert_eq!(nulls.get("fr"), "Yes");
        assert_eq!(nulls.get("ar"), "Yes");
        let all: super::Words =
            serde_json::from_str(r#"{"en": "Yes", "fr": "Oui", "ar": "نعم"}"#).unwrap();
        assert_eq!(all.get("ar"), "نعم");
        // Words stored without English don't break the page.
        let none: super::Words = serde_json::from_str(r#"{"fr": "Oui"}"#).unwrap();
        assert_eq!(none.get("fr"), "Oui");
    }

    use super::*;

    #[test]
    fn reads_a_question_row() {
        let q: Question = serde_json::from_str(
            r#"{"id":"x","key":"level","kind":"dropdown","label":{"en":"Level","fr":"Niveau","ar":"المستوى"},
                "hint":null,"options":[{"value":"L1","en":"L1","fr":"L1","ar":"L1"}],"pattern":null,
                "required":true,"locks":false}"#,
        )
        .unwrap();
        assert_eq!(q.kind, QuestionKind::Dropdown);
        assert_eq!(q.label.get("fr"), "Niveau");
        assert_eq!(q.options.unwrap()[0].value, "L1");
    }

    #[test]
    fn missing_words_fall_back_to_english() {
        let w = Words {
            en: "Photo".into(),
            fr: None,
            ar: Some(String::new()),
        };
        assert_eq!(w.get("fr"), "Photo");
        assert_eq!(w.get("ar"), "Photo");
    }

    #[test]
    fn reads_every_answer_of_save_profile() {
        let s = |j: &str| serde_json::from_str::<Saved>(j).unwrap();
        assert_eq!(s(r#"{"status":"ok"}"#), Saved::Ok);
        assert_eq!(
            s(r#"{"status":"taken","key":"username","suggestions":["amina.bk","amina2324"]}"#),
            Saved::Taken {
                key: "username".into(),
                suggestions: vec!["amina.bk".into(), "amina2324".into()]
            }
        );
        assert_eq!(
            s(r#"{"status":"invalid","key":"student_id"}"#),
            Saved::Invalid {
                key: "student_id".into()
            }
        );
        assert_eq!(s(r#"{"status":"locked"}"#), Saved::Locked);
    }

    #[test]
    fn contacts_read_with_and_without_a_value() {
        let c: Vec<Contact> = serde_json::from_str(
            r#"[{"kind":"phone","value":null,"public":false},{"kind":"linkedin","value":"linkedin.com/in/amina","public":true}]"#,
        )
        .unwrap();
        assert_eq!(c[0].value, None);
        assert!(c[1].public);
    }
}
