//! Projects (P6.06 to P6.08): what the club builds, who is on each, and who asks to join.
//! The database decides who sees and who may do what; these are its functions.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::audience::AudienceRule;
use crate::auth::Session;
use crate::contacts::Part;
use crate::learning::{TaskLine, TaskPage, read};
use crate::session_content::Limits;
use crate::tasks::Who;
use crate::text::{Block, ready};
use crate::workshop_tasks::Task;

/// A row of the list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub id: String,
    pub name: String,
    /// The first words of its objective.
    pub about: Option<String>,
    pub mentor: Option<Who>,
    pub looking: Option<String>,
    /// How many people it takes, the mentor apart; none: no limit.
    pub places: Option<u32>,
    pub left: Option<u32>,
    /// `2026-12-01`, for one that is hidden.
    pub hidden_on: Option<String>,
    pub show_team: bool,
    pub people: u32,
    /// The reader is on it, or mentors it.
    pub mine: bool,
    /// The task to do next, for who is on it (P6.19).
    pub next: Option<Next>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Next {
    pub title: String,
    pub due: Option<String>,
}

impl Row {
    pub fn open(&self) -> bool {
        self.hidden_on.is_none() && self.left != Some(0)
    }

    pub fn mentored_by(&self, id: Option<&str>) -> bool {
        id.is_some() && self.mentor.as_ref().map(|m| m.id.as_str()) == id
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    /// The reader makes projects.
    pub edits: bool,
    /// The reader sees the hidden ones too.
    pub all: bool,
    pub mentors: bool,
    pub waiting: u32,
    pub projects: Vec<Row>,
}

impl Home {
    /// Requests come to them.
    pub fn answers(&self) -> bool {
        self.edits || self.mentors
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mate {
    pub id: String,
    pub name: String,
    pub part: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Refused {
    pub word: Option<String>,
    pub by: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    #[serde(flatten)]
    pub row: Row,
    pub edits: bool,
    /// Its mentor, or whoever makes projects.
    pub runs: bool,
    /// The reader is on its team.
    pub inside: bool,
    pub objective: Vec<Block>,
    pub parts: Vec<Part>,
    /// Only for who makes projects.
    pub audience: Option<AudienceRule>,
    pub repository: Option<String>,
    pub can_ask: bool,
    /// The project the reader is on already.
    pub elsewhere: Option<String>,
    /// The day the reader asked, while it waits.
    pub asked_on: Option<String>,
    pub refused: Option<Refused>,
    pub waiting: u32,
    /// None when it isn't shown to the reader.
    pub team: Option<Vec<Mate>>,
}

/// A project from the inside (P6.19): its tasks, its team and what it is. Times are the
/// club's, "2026-12-13T23:59".
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub now: String,
    pub mentor: Option<Who>,
    /// The reader makes its tasks and checks them.
    pub runs: bool,
    /// The reader is on its team.
    pub inside: bool,
    /// `2026-11-02`.
    pub started: String,
    pub repository: Option<String>,
    pub left: Option<u32>,
    /// Requests to join, for who runs it.
    pub waiting: u32,
    pub objective: Vec<Block>,
    pub parts: Vec<Part>,
    pub team: Vec<Mate>,
    pub tasks: Vec<TaskLine>,
    #[serde(skip_serializing)]
    pub limits: Limits,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Request {
    pub id: String,
    pub person: Option<Who>,
    pub project: String,
    pub project_name: String,
    pub part: Option<String>,
    pub why: Option<String>,
    /// `waiting`, `accepted` or `refused`.
    pub status: String,
    pub word: Option<String>,
    /// The day it was asked, or answered.
    pub on: String,
    pub by: Option<String>,
    pub by_me: bool,
    /// It waits, and no place is left.
    pub full: bool,
}

/// What `save_project` takes; the id of a new one is made on the device.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Draft {
    pub id: String,
    pub name: String,
    pub objective: Vec<Block>,
    pub looking: String,
    pub places: Option<u32>,
    pub mentor: Option<String>,
    pub audience: AudienceRule,
    pub shown: bool,
    pub show_team: bool,
    pub parts: Vec<Part>,
}

impl Draft {
    fn entry(&self) -> Value {
        json!({
            "id": self.id, "name": self.name, "objective": ready(self.objective.clone()),
            "looking": self.looking, "places": self.places, "mentor": self.mentor,
            "audience": self.audience, "shown": self.shown, "show_team": self.show_team,
            "parts": self.parts,
        })
    }
}

/// One thing changed from its menu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Shown(bool),
    ShowTeam(bool),
    Mentor(String),
}

impl Change {
    fn entry(&self) -> Value {
        match self {
            Change::Shown(on) => json!({ "shown": on }),
            Change::ShowTeam(on) => json!({ "show_team": on }),
            Change::Mentor(id) => json!({ "mentor": id }),
        }
    }
}

impl Supa {
    async fn project_call<T: serde::de::DeserializeOwned>(
        &self,
        session: Option<&Session>,
        name: &str,
        args: Value,
    ) -> Result<T, ErrorCode> {
        let v = self.rpc_as(session, name, args).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn projects_home(&self, session: Option<&Session>) -> Result<Home, ErrorCode> {
        self.project_call(session, "projects_home", json!({})).await
    }

    pub async fn project_page(
        &self,
        session: Option<&Session>,
        id: &str,
    ) -> Result<Page, ErrorCode> {
        self.project_call(session, "project_page", json!({ "project": id }))
            .await
    }

    /// Those of one project, or of all the reader answers for.
    pub async fn project_requests(
        &self,
        session: &Session,
        project: Option<&str>,
    ) -> Result<Vec<Request>, ErrorCode> {
        self.project_call(
            Some(session),
            "project_requests",
            json!({ "project": project }),
        )
        .await
    }

    pub async fn save_project(&self, session: &Session, draft: &Draft) -> Result<(), ErrorCode> {
        self.rpc(session, "save_project", json!({ "entry": draft.entry() }))
            .await
            .map(|_| ())
    }

    pub async fn set_project(
        &self,
        session: &Session,
        id: &str,
        change: &Change,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "set_project",
            json!({ "project": id, "entry": change.entry() }),
        )
        .await
        .map(|_| ())
    }

    pub async fn delete_project(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "delete_project", json!({ "project": id }))
            .await
            .map(|_| ())
    }

    pub async fn ask_project(
        &self,
        session: &Session,
        id: &str,
        part: &str,
        why: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "ask_project",
            json!({ "project": id, "part": part, "why": why }),
        )
        .await
        .map(|_| ())
    }

    pub async fn withdraw_project_request(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "withdraw_project_request",
            json!({ "project": id }),
        )
        .await
        .map(|_| ())
    }

    pub async fn answer_project_request(
        &self,
        session: &Session,
        request: &str,
        accept: bool,
        word: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "answer_project_request",
            json!({ "request": request, "accept": accept, "word": word }),
        )
        .await
        .map(|_| ())
    }

    /// W-404: not one of theirs.
    pub async fn project_space(&self, session: &Session, id: &str) -> Result<Space, ErrorCode> {
        let of = json!({ "project": id });
        read(self.rpc(session, "project_space", of).await?)
    }

    pub async fn project_task_page(
        &self,
        session: &Session,
        task: &str,
    ) -> Result<TaskPage, ErrorCode> {
        let of = json!({ "task": task });
        read(self.rpc(session, "project_task_page", of).await?)
    }

    /// Makes it, or changes it when it has an id. Who it is new for gets a note.
    pub async fn save_project_task(
        &self,
        session: &Session,
        project: &str,
        t: &Task,
    ) -> Result<(), ErrorCode> {
        let task = json!({ "id": t.id, "title": t.title, "body": t.body, "files": t.files,
            "to": t.to, "due": t.due });
        let of = json!({ "project": project, "task": task });
        self.rpc(session, "save_project_task", of).await.map(|_| ())
    }

    /// Validated, or opened again so that it is changed.
    pub async fn check_project_task(
        &self,
        session: &Session,
        task: &str,
        good: bool,
        comment: &str,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "task": task, "good": good, "comment": comment });
        self.rpc(session, "check_project_task", of)
            .await
            .map(|_| ())
    }

    /// Its files go to the Drive's trash, then the task and its hand-in.
    pub async fn delete_project_task(
        &self,
        session: &Session,
        task: &str,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "purpose": "project_task_delete", "task": task });
        self.with_files(session, of).await
    }

    /// Adds somebody to the team, or writes the part they do. D-409: no place left, or they
    /// are on a project already.
    pub async fn project_mate(
        &self,
        session: &Session,
        project: &str,
        person: &str,
        part: &str,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "project": project, "person": person, "part": part });
        self.rpc(session, "project_mate", of).await.map(|_| ())
    }

    pub async fn project_mate_off(
        &self,
        session: &Session,
        project: &str,
        person: &str,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "project": project, "person": person });
        self.rpc(session, "project_mate_off", of).await.map(|_| ())
    }

    pub async fn leave_project(&self, session: &Session, project: &str) -> Result<(), ErrorCode> {
        let of = json!({ "project": project });
        self.rpc(session, "leave_project", of).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_as_the_database_sends_it() {
        let p: Page = serde_json::from_value(json!({
            "id": "p1", "name": "Smart greenhouse", "about": "Water the garden", "mentor": { "id": "u1", "name": "Yacine Ouali" },
            "looking": "Embedded C, mechanics", "places": 6, "left": 3, "show_team": true, "people": 3,
            "objective": [{ "k": "p", "c": [{ "t": "Water the garden" }] }], "parts": [{ "kind": "link", "label": "Notes", "value": "x.org" }],
            "can_ask": true, "team": [{ "id": "u2", "name": "Omar", "part": "Firmware" }]
        }))
        .unwrap();
        assert!(p.row.open() && p.row.mentored_by(Some("u1")) && !p.row.mentored_by(None));
        assert_eq!(
            (p.row.left, p.team.as_ref().map(Vec::len)),
            (Some(3), Some(1))
        );
        assert!(!p.runs && p.asked_on.is_none() && p.parts.len() == 1);
        let again: Page = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(again, p);
    }

    #[test]
    fn a_space_as_the_database_sends_it() {
        let s: Space = serde_json::from_value(json!({
            "id": "p1", "name": "Smart greenhouse", "now": "2026-12-08T10:00", "runs": true, "waiting": 1,
            "started": "2026-11-02", "objective": [], "parts": [], "team": [{ "id": "u2", "name": "Omar" }],
            "tasks": [{ "id": "t", "title": "Wire it", "state": "handed", "to": [{ "id": "u2", "name": "Omar" }] }]
        }))
        .unwrap();
        assert!(s.runs && !s.inside && s.tasks[0].state.is_in());
        let again: Space = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        assert_eq!(again, s);
    }

    #[test]
    fn what_the_menu_changes() {
        assert_eq!(Change::Shown(false).entry(), json!({ "shown": false }));
        assert_eq!(Change::Mentor("u".into()).entry(), json!({ "mentor": "u" }));
        let d = Draft::default().entry();
        assert_eq!(
            (d["places"].clone(), d["mentor"].clone()),
            (Value::Null, Value::Null)
        );
    }
}
