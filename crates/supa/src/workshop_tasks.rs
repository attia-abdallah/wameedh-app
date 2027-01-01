//! What makes and checks a workshop's tasks (P3.04, P3.05) and follows a team or a group
//! (P3.06): for who edits the workshop, instructors for their group, mentors for their team.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::learning::{Named, SessionLine, State, TaskLine, TeamWords, Work, read, whole};
use crate::session_content::{Attached, Limits};
use crate::text::Block;

/// Who a task is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Scope {
    #[default]
    All,
    Groups,
    Teams,
    People,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Task {
    pub id: String,
    pub n: Option<u32>,
    pub title: String,
    pub scope: Scope,
    /// The groups, teams or people, by their ids; and the people's names.
    pub to: Vec<String>,
    pub names: Vec<String>,
    pub every_team: bool,
    pub one_each: bool,
    pub session: Option<String>,
    pub body: Vec<Block>,
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    pub due: Option<String>,
    pub late: bool,
    pub counts: bool,
    pub state: State,
    pub closed_at: Option<String>,
    pub closed_by: Option<String>,
    pub by: Option<String>,
    pub may_edit: bool,
    pub of: u32,
    pub handed: u32,
    pub to_check: u32,
    pub done: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tasks {
    pub id: String,
    pub name: String,
    pub now: String,
    /// May make tasks for everyone, and order them.
    pub may_all: bool,
    pub groups: Vec<Named>,
    pub teams: Vec<TeamWords>,
    pub sessions: Vec<SessionLine>,
    pub people: Vec<Named>,
    pub tasks: Vec<Task>,
    /// A project's (P6.19): for everyone on it or for some; no session, no certificate.
    pub project: bool,
    #[serde(skip_serializing)]
    pub limits: Limits,
}

/// One person, or one team, in the list of hand-ins.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HandIn {
    /// What opens it: the person's id, or the team's.
    pub who: String,
    pub name: Option<String>,
    pub team: Option<TeamWords>,
    pub people: Vec<String>,
    pub state: State,
    pub at: Option<String>,
    pub by: Option<String>,
    pub late: bool,
    pub done_at: Option<String>,
    pub until: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HandIns {
    #[serde(flatten)]
    pub task: TaskLine,
    pub workshop: String,
    pub name: String,
    pub now: String,
    pub takes_late: bool,
    pub closed_at: Option<String>,
    pub closed_by: Option<String>,
    pub may_edit: bool,
    pub of: u32,
    pub handed: u32,
    pub to_check: u32,
    pub done: u32,
    pub list: Vec<HandIn>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HandInPage {
    #[serde(flatten)]
    pub task: TaskLine,
    pub workshop: String,
    pub name: String,
    pub who: String,
    pub person: Option<String>,
    pub people: Vec<String>,
    pub work: Option<Work>,
}

/// Someone of a team or a group, and how they do.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Follows {
    pub id: String,
    pub name: String,
    pub tasks: u32,
    pub did: u32,
    /// The numbers of the sessions missed.
    pub missed: Vec<u32>,
    pub signed_at: Option<String>,
    pub signed_by: Option<String>,
}

/// A team's task, for its mentor.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamTask {
    #[serde(flatten)]
    pub line: TaskLine,
    pub of: u32,
    pub handed: u32,
    pub to_check: u32,
    pub may_edit: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyPeople {
    pub workshop: String,
    pub name: String,
    pub now: String,
    pub team: Option<TeamWords>,
    pub grp: Option<Named>,
    /// The team's job.
    pub body: Vec<Block>,
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    pub tasks: Vec<TeamTask>,
    pub people: Vec<Follows>,
    #[serde(skip_serializing)]
    pub limits: Limits,
}

/// Which people: a team's or a group's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Of {
    Team(String),
    Group(String),
}

/// A task of one person, and what opens its hand-in.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersonTask {
    #[serde(flatten)]
    pub line: TaskLine,
    pub who: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PersonWork {
    pub workshop: String,
    pub name: String,
    pub id: String,
    pub person: String,
    pub team: Option<TeamWords>,
    pub grp: Option<String>,
    pub tasks_n: u32,
    pub did: u32,
    pub missed: Vec<u32>,
    pub signed_at: Option<String>,
    pub signed_by: Option<String>,
    pub tasks: Vec<PersonTask>,
}

impl Supa {
    pub async fn workshop_tasks(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Tasks, ErrorCode> {
        let of = json!({ "workshop": workshop });
        read(self.rpc(session, "workshop_tasks", of).await?)
    }

    /// Makes it, or changes it when it has an id; its id. Who it is new for gets a note.
    pub async fn save_workshop_task(
        &self,
        session: &Session,
        workshop: &str,
        t: &Task,
    ) -> Result<String, ErrorCode> {
        let v = self
            .rpc(
                session,
                "save_workshop_task",
                json!({ "workshop": workshop, "task": {
                    "id": t.id, "title": t.title, "body": t.body, "files": t.files,
                    "scope": t.scope, "to": t.to, "every_team": t.every_team,
                    "one_each": t.one_each, "session": t.session, "due": t.due,
                    "late": t.late, "counts": t.counts } }),
            )
            .await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    pub async fn order_tasks(
        &self,
        session: &Session,
        workshop: &str,
        tasks: &[String],
    ) -> Result<(), ErrorCode> {
        let of = json!({ "workshop": workshop, "tasks": tasks });
        self.rpc(session, "order_tasks", of).await.map(|_| ())
    }

    pub async fn close_task(&self, session: &Session, task: &str) -> Result<(), ErrorCode> {
        let of = json!({ "task": task });
        self.rpc(session, "close_task", of).await.map(|_| ())
    }

    /// Until then, for everyone or for the people or teams in `who`.
    pub async fn reopen_task(
        &self,
        session: &Session,
        task: &str,
        until: &str,
        who: Option<&[String]>,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "task": task, "until": until, "who": who });
        self.rpc(session, "reopen_task", of).await.map(|_| ())
    }

    /// Its files go to the Drive's trash, then the task, its hand-ins and its marks.
    pub async fn delete_workshop_task(
        &self,
        session: &Session,
        task: &str,
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "workshop_task_delete", "task": task }),
        )
        .await
    }

    pub async fn task_hand_ins(&self, session: &Session, task: &str) -> Result<HandIns, ErrorCode> {
        let of = json!({ "task": task });
        read(self.rpc(session, "task_hand_ins", of).await?)
    }

    pub async fn hand_in_page(
        &self,
        session: &Session,
        task: &str,
        who: &str,
    ) -> Result<HandInPage, ErrorCode> {
        let of = json!({ "task": task, "who": who });
        read(self.rpc(session, "hand_in_page", of).await?)
    }

    pub async fn check_work(
        &self,
        session: &Session,
        task: &str,
        who: &str,
        comment: &str,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "task": task, "who": who, "comment": comment });
        self.rpc(session, "check_work", of).await.map(|_| ())
    }

    pub async fn my_people(&self, session: &Session, of: &Of) -> Result<MyPeople, ErrorCode> {
        let of = match of {
            Of::Team(id) => json!({ "team": id }),
            Of::Group(id) => json!({ "grp": id }),
        };
        read(self.rpc(session, "my_people", of).await?)
    }

    pub async fn person_work(
        &self,
        session: &Session,
        workshop: &str,
        person: &str,
    ) -> Result<PersonWork, ErrorCode> {
        let of = json!({ "workshop": workshop, "person": person });
        read(self.rpc(session, "person_work", of).await?)
    }

    pub async fn sign_off(
        &self,
        session: &Session,
        workshop: &str,
        people: &[String],
        signed: bool,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "workshop": workshop, "people": people, "signed": signed });
        self.rpc(session, "sign_off", of).await.map(|_| ())
    }

    pub async fn save_team_job(
        &self,
        session: &Session,
        team: &str,
        title: &str,
        body: &[Block],
        files: &[Attached],
    ) -> Result<(), ErrorCode> {
        let of = json!({ "team": team, "title": title, "body": body, "files": files });
        self.rpc(session, "save_team_job", of).await.map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_lists_are_read() {
        let v = json!({ "id": "t", "title": "Pick a sensor", "state": "open", "for_team": true,
            "team": { "id": "d", "n": 3 }, "workshop": "w", "of": 10, "handed": 3, "to_check": 2,
            "done": 1, "list": [{ "who": "d", "team": { "id": "d", "n": 3 }, "state": "handed",
                "people": ["a", "b"], "by": "Sara" }] });
        let h: HandIns = serde_json::from_value(v).unwrap();
        assert!(h.task.for_team && h.of == 10 && h.list[0].people.len() == 2);
        let t: Task =
            serde_json::from_value(json!({ "id": "t", "scope": "groups", "to": ["g"] })).unwrap();
        assert_eq!(t.scope, Scope::Groups);
    }
}
