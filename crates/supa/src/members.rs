//! Members (P6.22): the club's teams, whose people come from the titles, and everyone in it.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// Somebody in a team, by the title that puts them there.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Place {
    pub id: String,
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Team {
    /// "board" for the board.
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin: Option<String>,
    pub name: String,
    /// Who leads it first.
    #[serde(default)]
    pub people: Vec<Place>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// The first of their titles.
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub builtin: Option<String>,
    /// Only what everyone may see.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub skills: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Members {
    #[serde(default)]
    pub teams: Vec<Team>,
    /// From A to Z.
    #[serde(default)]
    pub people: Vec<Member>,
}

/// A team a title can be in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct TeamName {
    pub id: String,
    #[serde(default)]
    pub builtin: Option<String>,
    pub name: String,
}

impl Supa {
    /// None: it isn't for who asks.
    pub async fn members_page(&self, session: &Session) -> Result<Option<Members>, ErrorCode> {
        let v = self.rpc(session, "members_page", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn team_names(&self, session: &Session) -> Result<Vec<TeamName>, ErrorCode> {
        self.select(session, "teams?select=id,builtin,name&order=sort,name")
            .await
    }
}
