//! The team of a workshop (P2.13): who runs it, what each one is in it, and their powers there.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::people::{Names, Parts};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamGroup {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamSession {
    pub id: String,
    pub title: Option<String>,
}

/// A power that can be given for one workshop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamPower {
    pub key: String,
    pub name: Names,
}

/// A team (P2.05) someone mentors: its name, or its number.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mentors {
    pub name: Option<String>,
    pub n: u32,
    pub grp: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Member {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    /// The person signed in.
    pub me: bool,
    pub lead: bool,
    /// "instructor", "teacher", "organiser", "volunteer", or words of their own.
    pub role: Option<String>,
    /// The groups and the sessions they take; empty is all of them.
    pub groups: Vec<String>,
    pub sessions: Vec<String>,
    pub mentors: Vec<Mentors>,
    /// Titles given for this workshop only (P0.32).
    pub titles: Vec<HeldHere>,
    /// What they hold for this workshop only.
    pub powers: BTreeMap<String, Parts>,
    /// The person signed in may change those, and make them lead.
    pub empower: bool,
}

/// A title held for one workshop.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HeldHere {
    pub name: String,
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Team {
    pub id: String,
    pub name: String,
    pub may_edit: bool,
    pub may_empower: bool,
    pub groups: Vec<TeamGroup>,
    pub sessions: Vec<TeamSession>,
    pub powers: Vec<TeamPower>,
    pub people: Vec<Member>,
}

impl Supa {
    pub async fn workshop_team(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Team, ErrorCode> {
        let v = self
            .rpc(session, "workshop_team", json!({ "workshop": workshop }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Adds someone, or changes them. Their powers and whether they lead are left alone unless
    /// `empower` says so: only who may give powers sends them.
    pub async fn save_team_member(
        &self,
        session: &Session,
        workshop: &str,
        who: &Member,
        empower: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_team_member",
            json!({
                "workshop": workshop, "person": who.id, "role": who.role,
                "groups": who.groups, "sessions": who.sessions,
                "lead": empower.then_some(who.lead),
                "powers": empower.then_some(&who.powers),
            }),
        )
        .await
        .map(|_| ())
    }

    pub async fn remove_team_member(
        &self,
        session: &Session,
        workshop: &str,
        person: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "remove_team_member",
            json!({ "workshop": workshop, "person": person }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_team() {
        let t: Team = serde_json::from_value(json!({
            "id": "w", "name": "Embedded Systems", "may_edit": true, "may_empower": false,
            "groups": [{ "id": "g1", "name": "A" }], "sessions": [{ "id": "s1" }],
            "powers": [{ "key": "attendance", "name": { "en": "Attendance", "fr": "Présences", "ar": "الحضور" } }],
            "people": [{ "id": "u1", "name": "Lina Kaci", "lead": true, "role": "instructor", "groups": ["g1"],
                "powers": { "attendance": { "view": true, "edit": false } }, "mentors": [{ "n": 1 }] }]
        }))
        .unwrap();
        assert!(t.people[0].lead && t.people[0].powers["attendance"].view);
        assert!(t.people[0].sessions.is_empty() && !t.people[0].empower);
    }
}
