//! The learning space of someone taking part (P3.01, P3.02, P3.03, P3.07): the workshop's
//! sessions and tasks, their work and their team. What manages them is in `tasks`.

use serde::{Deserialize, Serialize, Serializer};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::session_content::{Attached, Limits};
use crate::text::Block;

/// Files as they were read, names and all: a page is kept on the device whole, while
/// `Attached` alone is written as the database keeps it.
pub(crate) fn whole<S: Serializer>(files: &[Attached], s: S) -> Result<S::Ok, S::Error> {
    s.collect_seq(files.iter().map(|f| {
        json!({ "file": f.file, "link": f.link, "name": f.name, "pages": f.pages,
            "mime": f.mime, "size": f.size })
    }))
}

/// Whose tasks they are: a workshop's, or a project's (P6.19). Both are handed in and sent
/// the same way, each to functions of its own.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Whose {
    #[default]
    Workshop,
    Project,
    /// What an achievement shows (P6.05): the same files, and no tasks.
    Achievement,
    /// What a post in News has (P6.23).
    News,
}

impl Whose {
    fn name(self) -> &'static str {
        match self {
            Whose::Workshop => "workshop",
            Whose::Project => "project",
            Whose::Achievement => "achievement",
            Whose::News => "news",
        }
    }

    /// What the server is asked for: `workshop_task_file`, `project_task_files_tidy`...
    fn asks(self, end: &str) -> String {
        match self {
            Whose::Achievement | Whose::News => format!("{}_{end}", self.name()),
            _ => format!("{}_task_{end}", self.name()),
        }
    }
}

/// How a task stands, for someone or, for who runs it, for everyone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    #[default]
    Open,
    /// Past its end, and still taken as late.
    Overdue,
    Closed,
    Reopened,
    Handed,
    Done,
}

impl State {
    /// Something can be handed in now.
    pub fn takes(self) -> bool {
        matches!(self, State::Open | State::Overdue | State::Reopened)
    }

    /// Handed in, checked or not.
    pub fn is_in(self) -> bool {
        matches!(self, State::Handed | State::Done)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Named {
    pub id: String,
    pub name: String,
}

/// A team: its name, or its number in its group.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamWords {
    pub id: String,
    pub name: Option<String>,
    pub n: u32,
    pub grp: Option<String>,
    /// The title of its job.
    pub job: Option<String>,
    pub mentor: Option<Named>,
    /// Hand-ins waiting, for who checks them.
    pub to_check: u32,
}

/// A task in a list. The times are the club's, "2026-12-12T23:59".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskLine {
    pub id: String,
    /// "Task 3": only those for everyone are numbered.
    pub n: Option<u32>,
    pub title: String,
    pub session: Option<String>,
    /// One hand-in for the whole team.
    pub for_team: bool,
    pub team: Option<TeamWords>,
    pub due: Option<String>,
    pub state: State,
    pub until: Option<String>,
    pub reopened_by: Option<String>,
    pub at: Option<String>,
    pub late: bool,
    pub done_at: Option<String>,
    /// A project's (P6.19): for everyone on it, or for these; and for the reader.
    pub everyone: bool,
    pub to: Vec<Named>,
    pub mine: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionLine {
    pub id: String,
    pub n: u32,
    pub title: Option<String>,
    pub day: Option<String>,
    pub ends_day: Option<String>,
    pub starts: Option<String>,
    pub room: Option<String>,
    pub begun: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Space {
    pub id: String,
    pub name: String,
    pub slug: Option<String>,
    pub now: String,
    /// They help to run it, and hand nothing in.
    pub runs: bool,
    pub repo: Option<String>,
    pub team: Option<TeamWords>,
    /// The teams they mentor.
    pub mentors: Vec<TeamWords>,
    pub sessions: Vec<SessionLine>,
    pub tasks: Vec<TaskLine>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SessionPage {
    #[serde(flatten)]
    pub line: SessionLine,
    pub workshop: String,
    pub name: String,
    pub prepare: Option<String>,
    pub body: Vec<Block>,
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    pub tasks: Vec<TaskLine>,
}

/// What was handed in, and what the organisers said of it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Work {
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    pub note: Option<String>,
    pub by: Option<String>,
    pub comment: Option<String>,
    pub done_by: Option<String>,
    pub done_at: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskPage {
    #[serde(flatten)]
    pub line: TaskLine,
    pub workshop: String,
    /// Instead of the workshop, when it is a project's (P6.19).
    pub project: Option<String>,
    pub name: String,
    pub now: String,
    pub runs: bool,
    /// The number of its session.
    pub session_n: Option<u32>,
    pub body: Vec<Block>,
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    pub may: bool,
    pub work: Option<Work>,
    pub draft: Option<Draft>,
    #[serde(skip_serializing)]
    pub limits: Limits,
}

impl TaskPage {
    /// What it belongs to: a workshop or a project, by its id.
    pub fn place(&self) -> (Whose, String) {
        match &self.project {
            Some(id) => (Whose::Project, id.clone()),
            None => (Whose::Workshop, self.workshop.clone()),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TeamPage {
    #[serde(flatten)]
    pub team: TeamWords,
    pub workshop: String,
    pub body: Vec<Block>,
    #[serde(serialize_with = "whole")]
    pub files: Vec<Attached>,
    /// The others of the team.
    pub people: Vec<Named>,
    pub tasks: Vec<TaskLine>,
}

/// A file about to be sent. `task`: it is handed in for it; without, it goes with a task or
/// a team's job.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskFile {
    /// A workshop's or a project's, and its id.
    pub of: (Whose, String),
    pub task: Option<String>,
    pub name: String,
    pub mime: String,
    pub size: u64,
}

pub(crate) fn read<T: serde::de::DeserializeOwned>(v: Value) -> Result<T, ErrorCode> {
    serde_json::from_value(v).map_err(|_| ErrorCode::D500)
}

impl Supa {
    /// Errors: W-404 (no such workshop), A-403 (not taking part).
    pub async fn learning_space(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Space, ErrorCode> {
        let of = json!({ "workshop": workshop });
        read(self.rpc(session, "learning_space", of).await?)
    }

    pub async fn learning_session(
        &self,
        session: &Session,
        of: &str,
    ) -> Result<SessionPage, ErrorCode> {
        let of = json!({ "session": of });
        read(self.rpc(session, "learning_session", of).await?)
    }

    pub async fn workshop_task_page(
        &self,
        session: &Session,
        task: &str,
    ) -> Result<TaskPage, ErrorCode> {
        let of = json!({ "task": task });
        read(self.rpc(session, "workshop_task_page", of).await?)
    }

    /// Adds to what is put together and takes off it; `note` none leaves the note. The page
    /// as it is then, with what the rest of the team did meanwhile.
    pub async fn change_work(
        &self,
        session: &Session,
        whose: Whose,
        task: &str,
        add: &[Attached],
        remove: &[String],
        note: Option<&str>,
    ) -> Result<TaskPage, ErrorCode> {
        let of = json!({ "task": task, "add": add, "remove": remove, "note": note });
        let name = match whose {
            Whose::Project => "change_project_work",
            _ => "change_work",
        };
        read(self.rpc(session, name, of).await?)
    }

    pub async fn hand_in(
        &self,
        session: &Session,
        whose: Whose,
        task: &str,
    ) -> Result<TaskPage, ErrorCode> {
        let of = json!({ "task": task });
        let name = match whose {
            Whose::Project => "hand_in_project_task",
            _ => "hand_in",
        };
        read(self.rpc(session, name, of).await?)
    }

    pub async fn team_page(&self, session: &Session, team: &str) -> Result<TeamPage, ErrorCode> {
        let of = json!({ "team": team });
        read(self.rpc(session, "team_page", of).await?)
    }

    /// A one-time link to send it to. Errors: F-413, A-403, F-502.
    pub async fn workshop_task_file_link(
        &self,
        session: &Session,
        f: &TaskFile,
    ) -> Result<String, ErrorCode> {
        let (whose, id) = &f.of;
        let body = json!({ "purpose": whose.asks("file"), whose.name(): id, "task": f.task,
            "name": f.name, "mime": f.mime, "size": f.size });
        let v = self.call(session, "drive/upload-session", body).await?;
        let url = v["upload_url"].as_str();
        url.map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Once it is sent: the server records it and gives its id.
    pub async fn finish_workshop_task_file(
        &self,
        session: &Session,
        whose: Whose,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        self.finish_file(session, &whose.asks("file"), drive_id)
            .await
    }

    /// Those of `files` nothing has any more go to the Drive's trash.
    pub async fn tidy_workshop_task_files(
        &self,
        session: &Session,
        (whose, id): &(Whose, String),
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": whose.asks("files_tidy"), whose.name(): id, "files": files }),
        )
        .await
    }

    /// An address that opens it, for a few hours; an achievement's, for a visitor too. F-404: gone, or not theirs to open.
    pub async fn workshop_task_file<'a>(
        &self,
        session: impl Into<Option<&'a Session>>,
        whose: Whose,
        file: &str,
    ) -> Result<String, ErrorCode> {
        self.file_pass(session, &format!("{}={file}", whose.asks("file")))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_kept_whole() {
        let v = json!({ "id": "t", "title": "Read it", "state": "overdue", "n": 3, "may": true,
            "files": [{ "file": "a", "name": "sheet.pdf", "size": 5, "pages": 2 }],
            "draft": { "files": [{ "file": "b", "name": "mine.zip" }], "note": "Hello" } });
        let p: TaskPage = serde_json::from_value(v).unwrap();
        assert!(p.line.state.takes() && p.line.n == Some(3));
        let again: TaskPage = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(again, p);
        assert_eq!(again.files[0].name.as_deref(), Some("sheet.pdf"));
        let v = json!({ "id": "t", "state": "handed", "project": "p", "for_team": true, "to": [{ "id": "a", "name": "Omar" }] });
        let p: TaskPage = serde_json::from_value(v).unwrap();
        assert_eq!(p.place(), (Whose::Project, "p".into()));
        assert_eq!(p.line.to[0].name, "Omar");
        assert_eq!(Whose::Project.asks("files_tidy"), "project_task_files_tidy");
    }

    #[test]
    fn a_space_says_who_mentors() {
        let v = json!({ "id": "w", "name": "Embedded", "now": "2026-12-11T10:00",
            "team": { "id": "d", "n": 3, "mentor": { "id": "m", "name": "Nour" } },
            "sessions": [{ "id": "s", "n": 1, "begun": true }],
            "tasks": [{ "id": "t", "title": "x", "state": "reopened", "until": "2026-12-14T23:59" }] });
        let s: Space = serde_json::from_value(v).unwrap();
        assert_eq!(s.team.unwrap().mentor.unwrap().name, "Nour");
        assert!(s.sessions[0].begun && s.tasks[0].state == State::Reopened);
    }
}
