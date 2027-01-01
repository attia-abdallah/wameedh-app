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
    /// Has a workshop's ticket: Workshop management shows, power or not (23 Dec).
    #[serde(default)]
    pub asked: bool,
    /// Reads or writes a group of contacts, or was shared one: Contacts shows, power or not.
    #[serde(default)]
    pub contacts: bool,
    /// Changes some of the timetables: Timetables shows, power or not.
    #[serde(default)]
    pub timetables: bool,
    /// Powers held for some workshop only: what they open shows too, with that workshop in it.
    #[serde(default)]
    pub some: Vec<String>,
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
    /// Holds it club-wide or for some workshop.
    pub fn sees_somewhere(&self, key: &str) -> bool {
        self.sees(key) || self.some.iter().any(|k| k == key)
    }
    /// Sees certificates: whoever edits, makes or confirms them (R46; the database's rule).
    pub fn certificates(&self) -> bool {
        CERTIFICATES.iter().any(|k| self.sees(k))
    }
    /// The same, or for some workshop.
    pub fn certificates_somewhere(&self) -> bool {
        CERTIFICATES.iter().any(|k| self.sees_somewhere(k))
    }
    /// Holds at least one part of one power, or a ticket: Manage appears.
    pub fn any(&self) -> bool {
        self.app_admin
            || self.asked
            || self.contacts
            || self.timetables
            || !self.some.is_empty()
            || self.powers.values().any(|p| p.view || p.edit)
    }
    /// May open People: sees people, or gives titles and powers (same rule as the
    /// database).
    pub fn people(&self) -> bool {
        self.sees("people") || self.sees("titles")
    }
}

const CERTIFICATES: [&str; 3] = [
    "certificates",
    "certificates_create",
    "certificates_confirm",
];

/// A word in the app's three languages, as the catalogue stores it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Names {
    pub en: String,
    pub fr: String,
    pub ar: String,
}

impl Names {
    /// The word for this language tag (en, fr, ar); English for any other.
    pub fn pick(&self, lang: &str) -> &str {
        match lang {
            "fr" => &self.fr,
            "ar" => &self.ar,
            _ => &self.en,
        }
    }
}

/// A heading powers are listed under (P0.32, P0.33).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct PowerGroup {
    pub key: String,
    pub sort: i32,
    pub name: Names,
}

/// One power of the catalogue (abdallah, 12 Dec: every power list reads this, so a
/// new power shows up with its words and no new code).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct PowerInfo {
    pub key: String,
    pub sort: i32,
    /// Can also be given for one workshop or event.
    pub per_event: bool,
    pub grp: String,
    pub name: Names,
    /// Not drawn in Figma yet: the app keeps it for when it is.
    #[serde(default)]
    pub description: Option<Names>,
}

/// P0.39: one entry of the audit log, as a kind and the names it needs.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuditEntry {
    pub id: i64,
    /// Algeria time, YYYY-MM-DD HH:MM.
    pub at: String,
    pub kind: String,
    #[serde(default)]
    pub by: Option<String>,
    #[serde(default)]
    pub person: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub builtin: Option<String>,
    #[serde(default)]
    pub old_title: Option<String>,
    #[serde(default)]
    pub power: Option<String>,
    #[serde(default)]
    pub old_view: Option<bool>,
    #[serde(default)]
    pub old_edit: Option<bool>,
    #[serde(default)]
    pub view: Option<bool>,
    #[serde(default)]
    pub edit: Option<bool>,
    #[serde(default)]
    pub until: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub year: Option<i32>,
    /// An unlocked answer's question (P0.42), in the three languages.
    #[serde(default)]
    pub question: Option<crate::profile::Words>,
    /// How many people, or components, it was done to in one go; nothing for one person.
    #[serde(default)]
    pub count: Option<i64>,
    /// The workshop, what a certificate is about, or the component written off.
    #[serde(default)]
    pub place: Option<String>,
    #[serde(default)]
    pub session: Option<i64>,
    /// The attendance, or the name on a certificate, before and after.
    #[serde(default)]
    pub was: Option<String>,
    #[serde(default)]
    pub now: Option<String>,
    /// A power given for one event rather than club-wide.
    #[serde(default)]
    pub event: Option<bool>,
    /// R17: the app admin's private note (only the app admin gets it).
    #[serde(default)]
    pub note: Option<String>,
}

/// P0.38: one past mandate's board, in board order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastBoard {
    pub start_year: i32,
    #[serde(default)]
    pub people: Vec<BoardMember>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoardMember {
    /// Their account, while it exists.
    #[serde(default)]
    pub person: Option<String>,
    pub full_name: String,
    pub title: String,
}

/// P0.31b: what Close the account says.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Closing {
    #[serde(default)]
    pub may: bool,
    #[serde(default)]
    pub other: Option<String>,
    #[serde(default)]
    pub closed_on: Option<String>,
    #[serde(default)]
    pub closed_by: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// P0.36: a running suspension (with its end) or a ban.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Standing {
    /// I may suspend them (the president or the app admin, never on themselves).
    #[serde(default)]
    pub may: bool,
    #[serde(default)]
    pub until: Option<String>,
    #[serde(default)]
    pub banned: bool,
}

/// One row of P0.35 Right to grant powers.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Delegate {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub app_admin: bool,
    /// The day the right was given (YYYY-MM-DD); none for the app admin.
    #[serde(default)]
    pub since: Option<String>,
    #[serde(default)]
    pub gender: Option<String>,
}

/// One title of P0.34 Titles.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TitleInfo {
    pub id: String,
    #[serde(default)]
    pub builtin: Option<String>,
    pub name: String,
    #[serde(default)]
    pub on_board: bool,
    /// The team its holders are in.
    #[serde(default)]
    pub team: Option<String>,
    #[serde(default)]
    pub all_powers: bool,
    #[serde(default)]
    pub per_workshop: bool,
    /// President and Member: the app relies on them, they can't be deleted.
    #[serde(default)]
    pub protected: bool,
    #[serde(default)]
    pub holders: u32,
    /// The one holder's name, when exactly one person holds it.
    #[serde(default)]
    pub holder: Option<String>,
    #[serde(default)]
    pub powers: Vec<GivenPower>,
}

/// One row of P0.33 Powers list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerHolders {
    pub key: String,
    /// Who edits it club-wide, by name.
    #[serde(default)]
    pub edit: Vec<String>,
    /// How many view it club-wide.
    #[serde(default)]
    pub view: u32,
    /// Who holds it for one workshop or event only.
    #[serde(default)]
    pub events: Vec<String>,
    /// Names typed by guests that wait, for Pictures and tags.
    #[serde(default)]
    pub waiting: Option<u32>,
}

/// The whole catalogue, groups and powers each in their order.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalogue {
    pub groups: Vec<PowerGroup>,
    pub powers: Vec<PowerInfo>,
}

impl Catalogue {
    /// Each group with its powers, groups without powers left out.
    pub fn grouped(&self) -> Vec<(&PowerGroup, Vec<&PowerInfo>)> {
        self.groups
            .iter()
            .map(|g| {
                (
                    g,
                    self.powers
                        .iter()
                        .filter(|p| p.grp == g.key)
                        .collect::<Vec<_>>(),
                )
            })
            .filter(|(_, ps)| !ps.is_empty())
            .collect()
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
    /// `female` or `male`, only with the people power (P0.32's "She got a note").
    #[serde(default)]
    pub gender: Option<String>,
}

/// A title as P0.32 offers it: the powers it comes with, and whether I may give it.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GivableTitle {
    pub id: String,
    #[serde(default)]
    pub builtin: Option<String>,
    pub name: String,
    #[serde(default)]
    pub per_workshop: bool,
    #[serde(default)]
    pub all_powers: bool,
    pub allowed: bool,
    #[serde(default)]
    pub powers: Vec<GivenPower>,
}

/// A power with its view and edit ticks (a title's defaults, or an extra one).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct GivenPower {
    pub key: String,
    pub view: bool,
    pub edit: bool,
}

/// How long a title lasts (P0.32 step 4, Until).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Lasts {
    /// Until the end of the mandate: the Handover (P0.48) takes it away.
    #[default]
    Mandate,
    /// Across mandates, like Member.
    Always,
    /// Until the workshop it is for ends.
    Event,
}

impl Supa {
    pub(crate) async fn rpc(
        &self,
        session: &Session,
        name: &str,
        body: Value,
    ) -> Result<Value, ErrorCode> {
        self.rpc_as(Some(session), name, body).await
    }

    /// As `rpc`, or as a visitor without an account when `session` is `None`.
    pub(crate) async fn rpc_as(
        &self,
        session: Option<&Session>,
        name: &str,
        body: Value,
    ) -> Result<Value, ErrorCode> {
        let token = session.map_or(self.config.anon_key.as_str(), |s| s.access_token.as_str());
        let res = self
            .http
            .post(format!("{}/rest/v1/rpc/{name}", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(token)
            .json(&body)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        match res.status().as_u16() {
            // A function that returns nothing answers 204 with no body.
            204 => Ok(Value::Null),
            200..=299 => res.json().await.map_err(|_| ErrorCode::D500),
            401 => Err(ErrorCode::A401),
            403 => Err(ErrorCode::A403),
            502..=504 => Err(ErrorCode::D503),
            _ => {
                // PostgREST answers 42501 (no power) as 403, older versions as 400.
                let body: Value = res.json().await.unwrap_or_default();
                // P0002: what was asked for isn't there (a closed or deleted account).
                Err(if body["code"] == "42501" {
                    ErrorCode::A403
                } else if body["code"] == "P0002" {
                    ErrorCode::W404
                } else if body["code"] == "23505" || body["code"] == "23P01" {
                    // A unique name already taken (a workshop draft), a room taken then.
                    ErrorCode::D409
                } else {
                    ErrorCode::D500
                })
            }
        }
    }

    async fn insert(&self, session: &Session, table: &str, row: Value) -> Result<(), ErrorCode> {
        let res = self
            .http
            .post(format!("{}/rest/v1/{table}", self.config.url))
            .header("apikey", &self.config.anon_key)
            .header("Prefer", "return=minimal")
            .bearer_auth(&session.access_token)
            .json(&row)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        match res.status().as_u16() {
            200..=299 => Ok(()),
            401 => Err(ErrorCode::A401),
            403 => Err(ErrorCode::A403),
            502..=504 => Err(ErrorCode::D503),
            _ => Err(ErrorCode::D500),
        }
    }

    pub(crate) async fn select<T: serde::de::DeserializeOwned>(
        &self,
        session: &Session,
        path: &str,
    ) -> Result<T, ErrorCode> {
        let res = self
            .http
            .get(format!("{}/rest/v1/{path}", self.config.url))
            .header("apikey", &self.config.anon_key)
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        match res.status().as_u16() {
            200..=299 => res.json().await.map_err(|_| ErrorCode::D500),
            401 => Err(ErrorCode::A401),
            502..=504 => Err(ErrorCode::D503),
            _ => Err(ErrorCode::D500),
        }
    }

    /// The power catalogue with its names (P0.32, P0.33 and every power picker).
    pub async fn power_catalogue(&self, session: &Session) -> Result<Catalogue, ErrorCode> {
        Ok(Catalogue {
            groups: self
                .select(session, "power_groups?select=key,sort,name&order=sort")
                .await?,
            powers: self
                .select(
                    session,
                    "powers?select=key,sort,per_event,grp,name,description&order=sort",
                )
                .await?,
        })
    }

    pub async fn my_powers(&self, session: &Session) -> Result<MyPowers, ErrorCode> {
        let v = self.rpc(session, "my_powers", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.30 inspector: one person's titles and powers. A-403 without the power to open
    /// People.
    pub async fn person_card(&self, session: &Session, person: &str) -> Result<Card, ErrorCode> {
        let v = self
            .rpc(session, "person_card", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.47 Past years: one year (2022 is 2022–2023), a someone at a time. A-403 for
    /// anyone but the app admin.
    pub async fn past_year(
        &self,
        session: &Session,
        year: i32,
    ) -> Result<Vec<PastSomeone>, ErrorCode> {
        let v = self.rpc(session, "past_year", json!({ "y": year })).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.47: replaces someone's titles in a past year; no titles removes them.
    pub async fn save_past_someone(
        &self,
        session: &Session,
        save: &PastSave,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_past_someone",
            json!({
                "y": save.year, "old_person": save.old_person, "old_name": save.old_name,
                "full_name": save.full_name, "person": save.person, "titles": save.titles,
            }),
        )
        .await
        .map(|_| ())
    }

    /// P0.45: someone's public profile, for everyone signed in. W-404 when the account
    /// doesn't exist or is closed.
    pub async fn public_profile(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<PublicProfile, ErrorCode> {
        let v = self
            .rpc(session, "public_profile", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.31 Person tab: one person's page. A-403 without the people power (view).
    pub async fn person_page(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<PersonPage, ErrorCode> {
        let v = self
            .rpc(session, "person_page", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.31: adds an internal note (the people power, edit).
    pub async fn add_note(
        &self,
        session: &Session,
        person: &str,
        body: &str,
    ) -> Result<(), ErrorCode> {
        self.insert(
            session,
            "person_notes",
            json!({ "person": person, "body": body }),
        )
        .await
    }

    /// P0.32 step 2. A-403 without the titles power (edit).
    pub async fn titles_to_give(&self, session: &Session) -> Result<Vec<GivableTitle>, ErrorCode> {
        let v = self.rpc(session, "titles_to_give", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.32 step 4: the workshops a title can be given for, the soonest over first.
    pub async fn workshops_to_give_in(
        &self,
        session: &Session,
    ) -> Result<Vec<GivePlace>, ErrorCode> {
        let v = self.rpc(session, "workshops_to_give_in", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.32 step 5: the titles, the parts of their powers unticked (`cuts`) and the extra
    /// powers, at once; the person gets a note in Inbox. `event` is for one workshop
    /// only.
    #[allow(clippy::too_many_arguments)]
    pub async fn give_titles(
        &self,
        session: &Session,
        person: &str,
        titles: &[String],
        extras: &[GivenPower],
        cuts: &[GivenPower],
        event: Option<&str>,
        lasts: Lasts,
    ) -> Result<(), ErrorCode> {
        let lasts = match lasts {
            Lasts::Mandate => "mandate",
            Lasts::Always => "always",
            Lasts::Event => "event",
        };
        self.rpc(
            session,
            "give_titles",
            json!({ "target": person, "titles": titles, "extras": extras, "event": event, "lasts": lasts, "cuts": cuts }),
        )
        .await
        .map(|_| ())
    }

    /// P0.30. A-403 without the power to open People.
    /// P0.36: suspend until a date (YYYY-MM-DD), or ban (`until` None).
    pub async fn suspend_person(
        &self,
        session: &Session,
        person: &str,
        until: Option<&str>,
        reason: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "suspend_person",
            json!({ "target": person, "until": until, "reason": reason }),
        )
        .await?;
        Ok(())
    }

    /// P0.36: end a suspension or a ban now.
    pub async fn end_suspension(&self, session: &Session, person: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "end_suspension", json!({ "target": person }))
            .await?;
        Ok(())
    }

    /// P0.36: may I suspend them, and are they suspended (until when) or banned.
    pub async fn standing_of(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<Standing, ErrorCode> {
        let v = self
            .rpc(session, "standing_of", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.39: the newest entries of the audit log.
    pub async fn audit_entries(&self, session: &Session) -> Result<Vec<AuditEntry>, ErrorCode> {
        let v = self.rpc(session, "audit_entries", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.31 Log tab: the entries about one person, newest first (the audit log power).
    pub async fn person_log(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<Vec<AuditEntry>, ErrorCode> {
        let v = self
            .rpc(session, "person_log", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// R17: the app admin's note on a log entry; an empty note removes it.
    pub async fn set_log_note(
        &self,
        session: &Session,
        entry: i64,
        note: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_log_note",
            json!({ "entry": entry, "note": note }),
        )
        .await
        .map(|_| ())
    }

    /// "Doesn't want to appear in posts": on needs a reason, for the log.
    pub async fn set_no_posts(
        &self,
        session: &Session,
        person: &str,
        on: bool,
        why: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_no_posts",
            json!({ "target": person, "turn_on": on, "why": if on { Some(why) } else { None } }),
        )
        .await
        .map(|_| ())
    }

    /// P0.31: fills, changes or clears (an empty answer) a field admins fill in.
    pub async fn set_admin_answer(
        &self,
        session: &Session,
        person: &str,
        field: &str,
        answer: &serde_json::Value,
        why: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_admin_answer",
            json!({ "target": person, "field_key": field, "answer": answer,
                    "why": if why.trim().is_empty() { None } else { Some(why) } }),
        )
        .await
        .map(|_| ())
    }

    /// P0.19 From the club: the fields admins fill in that the person sees.
    pub async fn my_club_fields(&self, session: &Session) -> Result<Vec<AdminField>, ErrorCode> {
        let v = self.rpc(session, "my_club_fields", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D503)
    }

    /// P0.40: the profile questions and the admin fields, in order (the app admin).
    pub async fn profile_lists(&self, session: &Session) -> Result<ProfileLists, ErrorCode> {
        let v = self
            .rpc(session, "profile_questions_admin", json!({}))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.40: puts a whole list (`questions` or `fields`) in a new order.
    pub async fn reorder_profile(
        &self,
        session: &Session,
        list: &str,
        keys: &[String],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "reorder_profile",
            json!({ "list": list, "keys": keys }),
        )
        .await?;
        Ok(())
    }

    /// P0.42: lets one locked answer be changed once, with a reason for the log.
    pub async fn unlock_answer(
        &self,
        session: &Session,
        person: &str,
        key: &str,
        reason: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "unlock_answer",
            json!({ "target": person, "question_key": key, "reason": reason }),
        )
        .await?;
        Ok(())
    }

    /// P0.41: adds or edits a profile question (`list` = questions) or an admin field
    /// (`fields`); gives back its key. `item` carries `key` (none for a new one), `label`
    /// and the rules.
    pub async fn save_profile_item(
        &self,
        session: &Session,
        list: &str,
        item: serde_json::Value,
    ) -> Result<String, ErrorCode> {
        let name = if list == "fields" {
            "save_admin_field"
        } else {
            "save_profile_question"
        };
        let v = self.rpc(session, name, json!({ "item": item })).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// P0.40: deletes a profile question or an admin field, with its answers.
    pub async fn delete_profile_item(
        &self,
        session: &Session,
        list: &str,
        key: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "delete_profile_item",
            json!({ "list": list, "item": key }),
        )
        .await?;
        Ok(())
    }

    /// P0.38: every past board, newest first.
    pub async fn past_boards(&self, session: &Session) -> Result<Vec<PastBoard>, ErrorCode> {
        let v = self.rpc(session, "past_boards", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.31b: may I close this account, the other one with the same student ID, and
    /// when, by whom and why it was closed.
    pub async fn account_closing(
        &self,
        session: &Session,
        person: &str,
    ) -> Result<Closing, ErrorCode> {
        let v = self
            .rpc(session, "account_closing", json!({ "target": person }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.31b: close the account, with a reason for the log.
    pub async fn close_account(
        &self,
        session: &Session,
        person: &str,
        reason: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "close_account",
            json!({ "target": person, "reason": reason }),
        )
        .await?;
        Ok(())
    }

    /// P0.31b "Open it again".
    pub async fn reopen_account(&self, session: &Session, person: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "reopen_account", json!({ "target": person }))
            .await?;
        Ok(())
    }

    /// P0.35: the app admin, then everyone given the right to grant.
    pub async fn grant_right_list(&self, session: &Session) -> Result<Vec<Delegate>, ErrorCode> {
        let v = self.rpc(session, "grant_right_list", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.35: let someone give titles and powers.
    pub async fn give_grant_right(&self, session: &Session, person: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "give_grant_right", json!({ "person": person }))
            .await?;
        Ok(())
    }

    /// P0.35: take the right back; what they gave stays.
    pub async fn take_grant_right(&self, session: &Session, person: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "take_grant_right", json!({ "person": person }))
            .await?;
        Ok(())
    }

    /// P0.34: every title but App admin, with its holders and powers.
    pub async fn titles_overview(&self, session: &Session) -> Result<Vec<TitleInfo>, ErrorCode> {
        let v = self.rpc(session, "titles_overview", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// What titles are called in French and in Arabic, by their English name; only those that
    /// have one.
    pub async fn title_names(
        &self,
        session: &Session,
    ) -> Result<BTreeMap<String, [Option<String>; 2]>, ErrorCode> {
        #[derive(Deserialize)]
        struct Named {
            name: String,
            name_fr: Option<String>,
            name_ar: Option<String>,
        }
        let path =
            "titles?select=name,name_fr,name_ar&or=(name_fr.not.is.null,name_ar.not.is.null)";
        let rows: Vec<Named> = self.select(session, path).await?;
        let named = |r: Named| (r.name, [r.name_fr, r.name_ar]);
        Ok(rows.into_iter().map(named).collect())
    }

    /// P0.34: create (`id` None) or change a title with its powers; returns its id and
    /// how many hold it.
    #[allow(clippy::too_many_arguments)]
    pub async fn save_title(
        &self,
        session: &Session,
        id: Option<&str>,
        name: &str,
        [fr, ar]: [&str; 2],
        on_board: bool,
        team: &str,
        powers: &[GivenPower],
    ) -> Result<(String, u32), ErrorCode> {
        let v = self
            .rpc(
                session,
                "save_title",
                json!({ "id": id, "name": name, "fr": fr, "ar": ar, "on_board": on_board, "team": team, "powers": powers }),
            )
            .await?;
        let id = v["id"].as_str().ok_or(ErrorCode::D500)?.to_string();
        Ok((id, v["holders"].as_u64().unwrap_or(0) as u32))
    }

    /// P0.34: delete a title; its holders lose it and the powers it gave.
    pub async fn delete_title(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "delete_title", json!({ "id": id }))
            .await?;
        Ok(())
    }

    /// P0.33: per power, who edits it club-wide, how many view it, who holds it for one event.
    pub async fn powers_list(&self, session: &Session) -> Result<Vec<PowerHolders>, ErrorCode> {
        let v = self.rpc(session, "powers_list", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn people_list(&self, session: &Session) -> Result<Vec<Person>, ErrorCode> {
        let v = self.rpc(session, "people_list", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.11: who doesn't want to appear in posts, newest first.
    pub async fn no_posts_list(&self, session: &Session) -> Result<Vec<NoPosts>, ErrorCode> {
        let v = self.rpc(session, "no_posts_list", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.06, P5.11: up to 8 people for what was typed (a name, username, student ID,
    /// email or phone); nothing under 3 characters (4 digits).
    pub async fn find_people(
        &self,
        session: &Session,
        words: &str,
    ) -> Result<Vec<FoundPerson>, ErrorCode> {
        let v = self
            .rpc(session, "find_people", json!({ "words": words }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

/// A workshop a title can be given for (P0.32 step 4).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GivePlace {
    pub id: String,
    pub name: String,
}

/// A title someone holds (P0.30 inspector).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HeldTitle {
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
    /// `YYYY-MM-DD`, Algeria time.
    pub since: String,
    /// Set when held for one workshop or event only.
    #[serde(default)]
    pub event: Option<String>,
    /// That workshop's name.
    #[serde(default)]
    pub place: Option<String>,
}

/// A power someone holds, from a title or given to them alone.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HeldPower {
    pub key: String,
    #[serde(default)]
    pub event: Option<String>,
    /// The name of the workshop it is for.
    #[serde(default)]
    pub place: Option<String>,
    pub view: bool,
    pub edit: bool,
}

/// What the P0.30 inspector shows about one person.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Default)]
pub struct Card {
    pub titles: Vec<HeldTitle>,
    pub powers: Vec<HeldPower>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_card_reads() {
        let c: Card = serde_json::from_value(json!({
            "titles": [{ "name": "Media team", "builtin": "media_team", "since": "2026-10-01" }],
            "powers": [{ "key": "workshops", "view": true, "edit": false },
                       { "key": "workshops", "event": "e1", "view": true, "edit": true }]
        }))
        .unwrap();
        assert_eq!(c.titles[0].event, None);
        assert_eq!(c.powers[1].event.as_deref(), Some("e1"));
    }

    #[test]
    fn the_catalogue_groups_and_names_itself() {
        let c = Catalogue {
            groups: serde_json::from_value(json!([
                { "key": "workshops", "sort": 10, "name": { "en": "Workshops", "fr": "Ateliers", "ar": "الورشات" } },
                { "key": "club", "sort": 40, "name": { "en": "Club", "fr": "Club", "ar": "النادي" } }
            ]))
            .unwrap(),
            powers: serde_json::from_value(json!([
                { "key": "certificates", "sort": 15, "per_event": true, "grp": "workshops",
                  "name": { "en": "Certificates", "fr": "Certificats", "ar": "الشهادات" }, "description": null }
            ]))
            .unwrap(),
        };
        let g = c.grouped();
        assert_eq!(g.len(), 1, "a group without powers is left out");
        assert_eq!(g[0].1[0].name.pick("fr"), "Certificats");
        assert_eq!(g[0].1[0].name.pick("xx"), "Certificates");
    }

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

/// One profile answer on a person's page (P0.31).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageAnswer {
    pub key: String,
    pub kind: crate::profile::QuestionKind,
    pub label: crate::profile::Words,
    #[serde(default)]
    pub options: Vec<crate::profile::Choice>,
    #[serde(default)]
    pub follows: Option<String>,
    pub value: serde_json::Value,
    #[serde(default)]
    pub locks: bool,
    #[serde(default)]
    pub unlocked: bool,
}

/// P0.40: a profile question as the app admin sees it in the list.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ListedQuestion {
    pub key: String,
    pub kind: crate::profile::QuestionKind,
    pub label: crate::profile::Words,
    #[serde(default)]
    pub hint: Option<crate::profile::Words>,
    #[serde(default)]
    pub options: Option<Vec<crate::profile::Choice>>,
    #[serde(default)]
    pub pattern: Option<String>,
    pub required: bool,
    pub locks: bool,
    /// `everyone` or `admins`.
    pub seen_by: String,
    pub fills_applications: bool,
    #[serde(default)]
    pub follows: Option<String>,
    /// Asked only when each listed question has the listed answer.
    #[serde(default)]
    pub shown_when: Option<serde_json::Map<String, serde_json::Value>>,
    /// How many people answered it.
    pub answered: u32,
}

/// P0.40b: a field admins fill in, as the app admin sees it in the list.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct ListedField {
    pub key: String,
    /// short_text, choice, month or switch.
    pub kind: String,
    pub label: crate::profile::Words,
    #[serde(default)]
    pub options: Vec<crate::profile::Choice>,
    pub person_sees: bool,
    pub person_changes: bool,
    /// P0.41: changing it asks for a reason, kept in the log.
    #[serde(default)]
    pub asks_reason: bool,
    /// P0.41: the media team sees it where the person is tagged.
    #[serde(default)]
    pub tag_note: bool,
    /// P0.41: `people` or `people_media`.
    #[serde(default = "people_only")]
    pub changed_by: String,
    pub answered: u32,
}

fn people_only() -> String {
    "people".into()
}

/// P0.40: both lists.
#[derive(Debug, Clone, PartialEq, Deserialize, Default)]
pub struct ProfileLists {
    pub questions: Vec<ListedQuestion>,
    pub fields: Vec<ListedField>,
}

/// A field admins fill in (R58), with its answer for this person if any.
#[derive(Debug, Clone, PartialEq, Deserialize, serde::Serialize)]
pub struct AdminField {
    pub key: String,
    /// short_text, choice, month or switch.
    pub kind: String,
    pub label: crate::profile::Words,
    #[serde(default)]
    pub options: Vec<crate::profile::Choice>,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
    /// Why it was set ("Doesn't want to appear in posts" asks).
    #[serde(default)]
    pub reason: Option<String>,
    /// Who set it, and the day (YYYY-MM-DD).
    #[serde(default)]
    pub set_by: Option<String>,
    #[serde(default)]
    pub since: Option<String>,
    /// Set through the pictures power (the media team), not the people one.
    #[serde(default)]
    pub via_media: Option<bool>,
    /// Changing it asks why (kept in the log).
    #[serde(default)]
    pub asks_reason: bool,
    /// `people` or `people_media`: who may change it.
    #[serde(default = "people_only")]
    pub changed_by: String,
    /// The person changes it themselves, from Edit profile.
    #[serde(default)]
    pub changes: bool,
}

/// An internal note (R14).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Note {
    pub id: String,
    pub body: String,
    #[serde(default)]
    pub author: Option<String>,
    /// `YYYY-MM-DD`, Algeria time.
    pub at: String,
}

/// One contact method on a person's page.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PageContact {
    pub kind: String,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub public: bool,
}

/// P0.47: someone in a past year: their account, or their name as written then.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PastSomeone {
    #[serde(default)]
    pub person: Option<String>,
    pub full_name: String,
    #[serde(default)]
    pub has_account: bool,
    #[serde(default)]
    pub titles: Vec<PastTitle>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PastTitle {
    pub title: String,
    #[serde(default)]
    pub builtin: Option<String>,
    #[serde(default)]
    pub title_id: Option<String>,
    #[serde(default)]
    pub on_board: bool,
    #[serde(default)]
    pub member: bool,
}

/// P0.47: what Save sends. `old_person` and `old_name` say who is replaced (neither for
/// someone new).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PastSave {
    pub year: i32,
    pub old_person: Option<String>,
    pub old_name: Option<String>,
    pub full_name: String,
    pub person: Option<String>,
    pub titles: Vec<String>,
}

/// One of the club's results somebody was part of, and what they did.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct PersonResult {
    pub id: String,
    pub event: String,
    pub result: Option<String>,
    /// YYYY-MM-DD.
    pub day: Option<String>,
    pub part: Option<String>,
    /// It is a project of theirs, and its kind (P6.20).
    pub work: Option<String>,
}

/// P0.45: what everyone signed in sees of someone.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct PublicProfile {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub photo: bool,
    #[serde(default)]
    pub titles: Vec<TitleName>,
    #[serde(default)]
    pub level: Option<String>,
    /// YYYY-MM-DD: Joined the club, or the account's day.
    pub since: String,
    /// Only the public ones, in the order they show.
    #[serde(default)]
    pub contacts: Vec<PublicContact>,
    /// What they answered to the questions everyone sees (P0.41).
    #[serde(default)]
    pub answers: Vec<PageAnswer>,
    /// The viewer holds the people power (view): Admin view opens P0.31.
    #[serde(default)]
    pub admin_view: bool,
    /// Each star's day (YYYY-MM-DD), newest first, never what it was for (R151).
    #[serde(default)]
    pub stars: Option<Vec<String>>,
    /// Oldest first (P8.01).
    #[serde(default)]
    pub badges: Vec<crate::badges::Had>,
    /// The club's results they were part of, the latest first (P6.04).
    #[serde(default)]
    pub results: Vec<PersonResult>,
    /// The workshops they gave, the latest first (P6.22).
    #[serde(default)]
    pub given: Vec<Given>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Given {
    pub name: String,
    #[serde(default)]
    pub day: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PublicContact {
    pub kind: String,
    pub value: String,
}

/// P0.31, the Person tab.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct PersonPage {
    pub id: String,
    pub full_name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub email: Option<String>,
    #[serde(default)]
    pub photo: bool,
    pub account_since: String,
    #[serde(default)]
    pub closed: bool,
    #[serde(default)]
    pub answers: Vec<PageAnswer>,
    #[serde(default)]
    pub admin: Vec<AdminField>,
    #[serde(default)]
    pub notes: Vec<Note>,
    #[serde(default)]
    pub contacts: Vec<PageContact>,
}

impl Standing {
    /// Suspended or banned right now.
    pub fn active(&self) -> bool {
        self.banned || self.until.is_some()
    }
}

impl PersonPage {
    /// What an admin filled in for one field, as text (a switch is "true" or "false").
    pub fn admin_value(&self, key: &str) -> Option<String> {
        self.admin
            .iter()
            .find(|f| f.key == key)
            .and_then(|f| f.value.as_ref())
            .map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            })
    }
}

#[cfg(test)]
mod page_tests {
    use super::*;

    #[test]
    fn a_page_reads() {
        let p: PersonPage = serde_json::from_value(json!({
            "id": "p", "full_name": "Amina Belkacem", "username": "amina.bk",
            "account_since": "2025-10-04", "photo": true,
            "answers": [{ "key": "level", "kind": "dropdown", "label": { "en": "Level" },
                          "options": [{ "value": "L3", "en": "L3" }], "value": "L3" }],
            "admin": [{ "key": "member_card", "kind": "short_text", "label": { "en": "Member card" }, "value": "W-0142" },
                      { "key": "no_posts", "kind": "switch", "label": { "en": "No posts" }, "value": false },
                      { "key": "joined", "kind": "month", "label": { "en": "Joined" } }],
            "notes": [{ "id": "n", "body": "Reliable.", "author": "Yacine Ouali", "at": "2026-11-14" }],
            "contacts": [{ "kind": "linkedin", "value": "linkedin.com/in/amina", "public": true }]
        }))
        .unwrap();
        assert_eq!(p.admin_value("member_card").as_deref(), Some("W-0142"));
        assert_eq!(p.admin_value("no_posts").as_deref(), Some("false"));
        assert_eq!(p.admin_value("joined"), None);
        assert_eq!(p.notes[0].author.as_deref(), Some("Yacine Ouali"));
    }
}

/// Someone who doesn't want to appear in posts (P5.11).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct NoPosts {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default)]
    pub set_by: Option<String>,
    /// `YYYY-MM-DD`, Algeria time.
    #[serde(default)]
    pub since: Option<String>,
}

/// A person found by the people search: the name, the username and a title only (P5.06, P7.03).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct FoundPerson {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub username: Option<String>,
    /// Their first title in the club, and which of the app's own it is.
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub builtin: Option<String>,
}
