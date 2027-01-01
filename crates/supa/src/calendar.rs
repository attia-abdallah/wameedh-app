//! The club's calendar (P6.24): the coming weeks, read from what exists elsewhere.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::tasks::To;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    Session,
    Meeting,
    /// A ticket with a day.
    Task,
    ProjectTask,
    WorkshopTask,
    /// Of the university's year: holidays, exams, Ramadan.
    #[default]
    Period,
}

/// One thing of a day.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub kind: Kind,
    pub id: String,
    /// `2026-12-14`; today for what began before.
    pub day: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub began: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ends_day: Option<String>,
    /// `18:00`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub place: Option<String>,
    /// They're in it, invited, or it is theirs to do.
    pub mine: bool,
    /// They're in the workshop's own team.
    pub gives: bool,
    /// The workshop's or the project's.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub workshop: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slug: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub project: Option<String>,
    /// Which session, when there are several.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
    pub to: Vec<To>,
    /// Its dates may still move.
    pub about: bool,
    /// Exams without a session of the club in them.
    pub paused: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Calendar {
    pub today: String,
    pub last: String,
    /// In the order of their days.
    pub items: Vec<Item>,
}

impl Supa {
    pub async fn club_calendar(&self, session: &Session) -> Result<Calendar, ErrorCode> {
        let v = self.rpc(session, "club_calendar", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}
