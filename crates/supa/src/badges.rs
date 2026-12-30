//! P8.01 Badges and stars: the club's badges and their rules, what waits to be confirmed, the
//! star rules, the stars to give, and what a member has and can still get.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::inactive::Held;

fn once() -> u32 {
    1
}

/// One condition: `when` ("scan", "check_in", "certificate", "helped", "ticket",
/// "handed_in") at `at` ("any", "workshop" or a workshop's id), at least `times`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub when: String,
    pub at: String,
    #[serde(default = "once")]
    pub times: u32,
    #[serde(default)]
    pub year: bool,
    /// That workshop's name, for whoever only reads it.
    #[serde(default, skip_serializing)]
    pub place: Option<String>,
}

impl Default for Rule {
    fn default() -> Self {
        Self {
            when: "check_in".into(),
            at: "any".into(),
            times: 1,
            year: false,
            place: None,
        }
    }
}

/// What met a rule: the nth deed, and where.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Why {
    pub kind: String,
    pub n: u32,
    pub year: bool,
    pub place: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Badge {
    pub id: String,
    pub name: String,
    /// One the app came with, said in the reader's language.
    pub builtin: Option<String>,
    pub icon: String,
    /// Its own mark, and the file's name.
    pub picture: Option<String>,
    pub file: Option<String>,
    pub about: Option<String>,
    /// In Still to get before it is earned.
    pub early: bool,
    pub by_hand: bool,
    pub rules: Vec<Rule>,
    /// Shows without approval.
    pub silent: bool,
    pub active: bool,
    pub people: u32,
}

/// Someone who met a badge's rule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Waiting {
    pub badge: String,
    pub name: String,
    pub builtin: Option<String>,
    pub person: String,
    pub who: String,
    pub why: Why,
    pub day: String,
}

/// A star a rule suggests: `points` in all, `line` the number that was crossed; or `why`,
/// for a rule the club added.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Due {
    pub person: String,
    pub who: String,
    pub titles: Vec<Held>,
    pub step: String,
    pub points: Option<u32>,
    pub line: Option<u32>,
    pub why: Option<Why>,
    pub day: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Added {
    pub id: String,
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct StarRules {
    /// "decide", "suggest" or "give".
    pub mode: String,
    pub every: u32,
    pub most: u32,
    /// What each is worth; 0 doesn't count.
    pub check_in: u32,
    pub ticket: u32,
    pub helped: u32,
    pub more: Vec<Added>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Named {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct BadgesAdmin {
    /// The reader may change them.
    pub may: bool,
    pub badges: Vec<Badge>,
    pub waiting: Vec<Waiting>,
    pub stars: StarRules,
    pub due: Vec<Due>,
    pub workshops: Vec<Named>,
}

/// Who has a badge, since when and from whom.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Holder {
    pub id: String,
    pub name: String,
    pub day: String,
    pub by: Option<String>,
}

/// A badge someone has, as everyone sees it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Had {
    pub id: String,
    pub name: String,
    pub builtin: Option<String>,
    pub icon: String,
    pub picture: Option<String>,
    pub about: Option<String>,
    pub day: String,
    /// Who gave it by hand.
    pub by: Option<String>,
    /// How many have it: only on one's own.
    pub people: Option<u32>,
    /// Still to get: how.
    pub rules: Vec<Rule>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Given {
    pub count: u32,
    pub day: String,
    pub by: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyBadges {
    pub stars: Vec<Given>,
    pub badges: Vec<Had>,
    pub get: Vec<Had>,
}

fn read<T: serde::de::DeserializeOwned>(v: serde_json::Value) -> Result<T, ErrorCode> {
    serde_json::from_value(v).map_err(|_| ErrorCode::D500)
}

impl Supa {
    pub async fn badges_admin(&self, session: &Session) -> Result<BadgesAdmin, ErrorCode> {
        read(self.rpc(session, "badges_admin", json!({})).await?)
    }

    pub async fn my_badges(&self, session: &Session) -> Result<MyBadges, ErrorCode> {
        read(self.rpc(session, "my_badges", json!({})).await?)
    }

    /// A new badge (no id), or one changed. Its id.
    pub async fn badge_save(&self, session: &Session, b: &Badge) -> Result<String, ErrorCode> {
        let badge = json!({ "id": (!b.id.is_empty()).then_some(&b.id), "name": b.name,
            "icon": b.icon, "picture": b.picture, "about": b.about, "early": b.early,
            "by_hand": b.by_hand, "rules": b.rules, "silent": b.silent });
        read(
            self.rpc(session, "badge_save", json!({ "badge": badge }))
                .await?,
        )
    }

    pub async fn badge_active(
        &self,
        session: &Session,
        badge: &str,
        active: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "badge_active",
            json!({ "badge": badge, "active": active }),
        )
        .await
        .map(|_| ())
    }

    pub async fn badge_delete(&self, session: &Session, badge: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "badge_delete", json!({ "badge": badge }))
            .await
            .map(|_| ())
    }

    /// (badge, person) pairs. Gives what `badges_undo` needs.
    pub async fn badges_decide(
        &self,
        session: &Session,
        picks: &[(String, String)],
        give: bool,
    ) -> Result<String, ErrorCode> {
        let picks: Vec<_> = picks
            .iter()
            .map(|(b, p)| json!({ "badge": b, "person": p }))
            .collect();
        read(
            self.rpc(
                session,
                "badges_decide",
                json!({ "picks": picks, "give": give }),
            )
            .await?,
        )
    }

    pub async fn badge_give(
        &self,
        session: &Session,
        badge: &str,
        people: &[String],
    ) -> Result<String, ErrorCode> {
        read(
            self.rpc(
                session,
                "badge_give",
                json!({ "badge": badge, "people": people }),
            )
            .await?,
        )
    }

    pub async fn badges_undo(&self, session: &Session, batch: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "badges_undo", json!({ "batch": batch }))
            .await
            .map(|_| ())
    }

    pub async fn badge_people(
        &self,
        session: &Session,
        badge: &str,
    ) -> Result<Vec<Holder>, ErrorCode> {
        read(
            self.rpc(session, "badge_people", json!({ "badge": badge }))
                .await?,
        )
    }

    pub async fn badge_take(
        &self,
        session: &Session,
        badge: &str,
        person: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "badge_take",
            json!({ "badge": badge, "person": person }),
        )
        .await
        .map(|_| ())
    }

    pub async fn star_rules_save(
        &self,
        session: &Session,
        rules: &StarRules,
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "star_rules_save", json!({ "rules": rules }))
            .await
            .map(|_| ())
    }

    pub async fn star_decide(
        &self,
        session: &Session,
        person: &str,
        step: &str,
        give: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "star_decide",
            json!({ "person": person, "step": step, "give": give }),
        )
        .await
        .map(|_| ())
    }

    pub async fn star_undo(
        &self,
        session: &Session,
        person: &str,
        step: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "star_undo",
            json!({ "person": person, "step": step }),
        )
        .await
        .map(|_| ())
    }

    /// A one-time link to send a mark to. Errors: F-413, F-415, A-403, F-502.
    pub async fn badge_mark_link(
        &self,
        session: &Session,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "badge_mark", "mime": mime, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once sent: its id, for the badge. `name` is the file's on the person's device.
    pub async fn finish_badge_mark(
        &self,
        session: &Session,
        drive_id: &str,
        name: &str,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/complete",
                json!({ "purpose": "badge_mark", "drive_id": drive_id, "name": name }),
            )
            .await?;
        v["picture"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Marks no badge has any more go to the Drive's trash.
    pub async fn tidy_badge_marks(&self, session: &Session) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "badge_marks_tidy" }),
        )
        .await
        .map(|_| ())
    }

    /// A mark as bytes, through the server.
    pub async fn badge_mark(&self, session: &Session, picture: &str) -> Result<Vec<u8>, ErrorCode> {
        let res = self
            .http
            .get(crate::drive::badge_mark_url(picture))
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        Ok(res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rule_is_saved_without_the_name_of_its_place() {
        let r: Rule = serde_json::from_value(
            json!({ "when": "helped", "at": "w1", "times": 2, "place": "Arduino" }),
        )
        .unwrap();
        assert_eq!(r.place.as_deref(), Some("Arduino"));
        assert_eq!(
            serde_json::to_value(&r).unwrap(),
            json!({ "when": "helped", "at": "w1", "times": 2, "year": false })
        );
    }

    #[test]
    fn what_waits_is_read_as_the_database_says_it() {
        let a: BadgesAdmin = serde_json::from_value(json!({
            "may": true,
            "waiting": [{ "badge": "b", "name": "Regular", "builtin": "regular", "person": "p", "who": "Yanis",
                "photo": true, "why": { "kind": "check_in", "n": 10, "year": true, "place": "Embedded" }, "day": "2026-12-07" }],
            "due": [{ "person": "p", "who": "Rami", "step": "points:100", "points": 104, "line": 100, "day": "2026-12-08" }]
        }))
        .unwrap();
        assert_eq!(a.waiting[0].why.n, 10);
        assert_eq!(a.due[0].line, Some(100));
        assert!(a.due[0].titles.is_empty() && a.due[0].why.is_none());
    }
}
