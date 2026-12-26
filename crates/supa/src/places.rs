//! Groups and teams of a workshop (P2.05): who is in which, locked there or not. The seats and
//! the people per team are what Shuffle fills up to; a move by hand is never refused for them.

use crate::Supa;
use crate::auth::Session;
use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub room: Option<String>,
    #[serde(default)]
    pub seats: Option<u32>,
    /// Who teaches it, the lead first (P2.13).
    #[serde(default)]
    pub instructors: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Mentor {
    pub id: String,
    pub name: String,
}

/// A team of a group, or of the workshop when `grp` is none. Without a name it is shown by
/// its number.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Team {
    pub id: String,
    #[serde(default)]
    pub grp: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub mentor: Option<Mentor>,
    pub people: u32,
}

/// Where a person is; also what puts them there, and what undoes it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// Their application.
    pub id: String,
    #[serde(default)]
    pub grp: Option<String>,
    #[serde(default)]
    pub grp_locked: bool,
    #[serde(default)]
    pub team: Option<String>,
    #[serde(default)]
    pub team_locked: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Placed {
    #[serde(flatten)]
    pub place: Place,
    pub person: String,
    pub name: String,
    #[serde(default)]
    pub level: Option<String>,
    /// Their group at the institute, not in the workshop.
    #[serde(default)]
    pub class: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Places {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub may_edit: bool,
    pub groups: Vec<Group>,
    pub teams: Vec<Team>,
    pub people: Vec<Placed>,
}

impl Places {
    /// The teams of a group, or those of the workshop itself.
    pub fn teams_of<'a>(&'a self, grp: Option<&'a str>) -> impl Iterator<Item = &'a Team> {
        self.teams.iter().filter(move |t| t.grp.as_deref() == grp)
    }

    pub fn in_group<'a>(&'a self, grp: Option<&'a str>) -> impl Iterator<Item = &'a Placed> {
        self.people
            .iter()
            .filter(move |p| p.place.grp.as_deref() == grp)
    }
}

impl Supa {
    pub async fn workshop_people(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Places, ErrorCode> {
        let v = self
            .rpc(session, "workshop_people", json!({ "workshop": workshop }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Puts each one exactly there. W-404 when someone isn't accepted any more, or a group
    /// or a team is gone: then nobody moves.
    pub async fn place_people(
        &self,
        session: &Session,
        workshop: &str,
        places: &[Place],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "place_people",
            json!({ "workshop": workshop, "places": places }),
        )
        .await
        .map(|_| ())
    }

    /// Deals everyone who isn't locked into the groups, or into the teams of `grp`. Answers
    /// how many didn't fit.
    pub async fn shuffle_people(
        &self,
        session: &Session,
        workshop: &str,
        teams: bool,
        grp: Option<&str>,
    ) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(
                session,
                "shuffle_people",
                json!({ "workshop": workshop, "teams": teams, "grp": grp }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Makes a team (an empty id) or changes one.
    pub async fn save_workshop_team(
        &self,
        session: &Session,
        workshop: &str,
        team: &Team,
    ) -> Result<String, ErrorCode> {
        let new = team.id.is_empty();
        let v = self
            .rpc(
                session,
                "save_workshop_team",
                json!({ "workshop": workshop, "team": (!new).then_some(&team.id), "grp": team.grp,
                        "name": team.name, "mentor": team.mentor.as_ref().map(|m| &m.id),
                        "people": (team.people > 0).then_some(team.people) }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Splits a group, or a workshop without groups, into teams of that many. Answers how
    /// many teams.
    pub async fn make_workshop_teams(
        &self,
        session: &Session,
        workshop: &str,
        grp: Option<&str>,
        people: u32,
    ) -> Result<u32, ErrorCode> {
        let v = self
            .rpc(
                session,
                "make_workshop_teams",
                json!({ "workshop": workshop, "grp": grp, "people": people }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Removes one team, or all those of `grp`; their people stay.
    pub async fn remove_workshop_teams(
        &self,
        session: &Session,
        workshop: &str,
        team: Option<&str>,
        grp: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "remove_workshop_teams",
            json!({ "workshop": workshop, "team": team, "grp": grp }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_places() {
        let p: Places = serde_json::from_value(json!({
            "id": "w", "name": "Embedded Systems", "may_edit": true,
            "groups": [{ "id": "a", "name": "A", "room": "A103", "seats": 30 }],
            "teams": [{ "id": "t", "grp": "a", "people": 5 }, { "id": "u", "people": 3 }],
            "people": [{ "id": "1", "person": "p", "name": "Amina", "level": "L3", "grp": "a", "grp_locked": true },
                       { "id": "2", "person": "q", "name": "Rania" }]
        }))
        .unwrap();
        assert!(p.people[0].place.grp_locked);
        assert_eq!(p.in_group(Some("a")).count(), 1);
        assert_eq!(p.in_group(None).next().unwrap().name, "Rania");
        assert_eq!(p.teams_of(Some("a")).next().unwrap().id, "t");
        assert_eq!(p.teams_of(None).next().unwrap().id, "u");
    }
}
