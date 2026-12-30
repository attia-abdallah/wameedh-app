//! Tasks and tickets (P7.01 to P7.03, P7.12, P7.13): one thing, a conversation. The database
//! decides who reads and changes each; these are its functions.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::text::{Block, from_plain};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Who {
    pub id: String,
    pub name: String,
}

/// Who a ticket is to: a person by `id`, or a title by `title`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct To {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Todo,
    Doing,
    Done,
}

impl Status {
    pub fn key(self) -> &'static str {
        match self {
            Status::Todo => "todo",
            Status::Doing => "doing",
            Status::Done => "done",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskFile {
    pub id: String,
    pub name: String,
    pub mime: String,
    pub size: u64,
}

/// An album of Media in a reply, with how many of its pictures the reader sees.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Album {
    pub id: String,
    pub name: String,
    pub pictures: Option<u32>,
}

/// One thing in the conversation: a `reply`, or `took`, `left`, `added`, `joined`,
/// `offered`, `status`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub kind: String,
    /// None once the account is gone.
    pub by: Option<Who>,
    pub person: Option<Who>,
    pub status: Option<Status>,
    pub body: Option<String>,
    pub files: Vec<TaskFile>,
    pub album: Option<Album>,
    pub day: String,
    pub time: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Item {
    pub text: String,
    pub on: bool,
}

/// A part added to a ticket; each kind has its own fields, the others stay empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Part {
    pub id: String,
    pub kind: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub text: String,
    /// The text, formatted; `text` has its plain words.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub said: Vec<Block>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Item>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub day: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub url: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub person: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub album: String,
    /// A person's or an album's name.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// A file's id; what it is comes back in `of`, which isn't written.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub file: String,
    #[serde(skip_serializing)]
    pub of: Option<TaskFile>,
    /// How many pictures of the album the reader sees.
    #[serde(skip_serializing)]
    pub pictures: Option<u32>,
}

impl Part {
    /// Its text to read or change, formatted or not.
    pub fn blocks(&self) -> Vec<Block> {
        if self.said.is_empty() {
            from_plain(&self.text)
        } else {
            self.said.clone()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct About {
    pub kind: String,
    pub id: String,
    pub name: String,
    /// A contact the reader can't open.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub closed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Letter {
    pub name: String,
    pub organisation: String,
    pub email: String,
}

/// A row of a list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub id: String,
    pub title: String,
    pub status: Status,
    /// None: the app opened it, or the account is gone.
    pub by: Option<Who>,
    /// Who wrote the letter, for one from the sponsor page.
    pub from: Option<String>,
    pub organisation: Option<String>,
    pub to: Vec<To>,
    pub due: Option<String>,
    pub due_time: Option<String>,
    /// When something last happened in it.
    pub day: String,
    pub time: String,
    pub done: Option<String>,
    pub last: Option<Entry>,
    pub new: u32,
    pub unseen: bool,
}

/// A part of a workshop's draft sent to the reader (P1.12).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DraftPart {
    pub workshop: String,
    pub name: String,
    pub part: String,
    pub by: Option<Who>,
    pub day: String,
    pub time: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lists {
    pub mine: Vec<Row>,
    pub opened: Vec<Row>,
    pub parts: Vec<DraftPart>,
    /// How many are open in Club tickets; none without its power.
    pub club: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    #[serde(flatten)]
    pub row: Row,
    /// The plain words of its text.
    pub body: Option<String>,
    /// The text formatted; empty for one written plain.
    pub said: Vec<Block>,
    pub parts: Vec<Part>,
    pub about: Option<About>,
    pub shown: bool,
    pub letter: Option<Letter>,
    pub opened_on: String,
    /// The reader is one of its people.
    pub on: bool,
    /// They may edit and delete it.
    pub runs: bool,
    pub follows: bool,
    pub offered: bool,
    pub may_take: bool,
    pub taken: Vec<Who>,
    pub people: Vec<Who>,
    pub offers: Vec<Who>,
    pub entries: Vec<Entry>,
}

impl Page {
    /// Its text to read or change, formatted or not.
    pub fn blocks(&self) -> Vec<Block> {
        if self.said.is_empty() {
            from_plain(self.body.as_deref().unwrap_or_default())
        } else {
            self.said.clone()
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TargetTitle {
    pub id: String,
    pub name: String,
    pub builtin: Option<String>,
    pub people: u32,
    /// Its holder, when only one.
    pub only: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Targets {
    /// The reader may open one to any one person.
    pub person: bool,
    pub titles: Vec<TargetTitle>,
}

/// What `save_task` takes. Without an id it opens one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    #[serde(skip_serializing_if = "String::is_empty")]
    pub id: String,
    pub title: String,
    pub body: String,
    /// The text formatted. None: `body` only, and the formatting stays as it was while the
    /// words are the same.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub said: Option<Vec<Block>>,
    pub parts: Vec<Part>,
    pub due: String,
    pub due_time: String,
    pub about: Option<About>,
    pub shown: bool,
    pub follow: bool,
    pub to: Vec<To>,
}

impl Draft {
    /// As the database takes it: `to` by person or title.
    fn entry(&self) -> Value {
        let mut v = serde_json::to_value(self).unwrap_or_default();
        v["to"] = self
            .to
            .iter()
            .map(|t| match &t.title {
                Some(title) => json!({ "title": title }),
                // Oneself, too.
                None => json!({ "person": t.id }),
            })
            .collect();
        v
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct Rule {
    /// None: everyone with an account.
    pub opener: Option<String>,
    /// None: any one person.
    pub target: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub edit: bool,
    pub titles: Vec<TargetTitle>,
    pub targets: Vec<String>,
    pub rules: Vec<Rule>,
}

impl Supa {
    async fn task_call<T: serde::de::DeserializeOwned>(
        &self,
        session: &Session,
        name: &str,
        args: Value,
    ) -> Result<T, ErrorCode> {
        let v = self.rpc(session, name, args).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn tasks_list(&self, session: &Session) -> Result<Lists, ErrorCode> {
        self.task_call(session, "tasks_list", json!({})).await
    }

    pub async fn club_tickets(&self, session: &Session, done: bool) -> Result<Vec<Row>, ErrorCode> {
        self.task_call(session, "club_tickets", json!({ "done": done }))
            .await
    }

    pub async fn task_page(&self, session: &Session, id: &str) -> Result<Page, ErrorCode> {
        self.task_call(session, "task_page", json!({ "task": id }))
            .await
    }

    /// The tickets about a contact that the reader sees, by id and title.
    pub async fn tickets_about(
        &self,
        session: &Session,
        kind: &str,
        id: &str,
    ) -> Result<Vec<(String, String)>, ErrorCode> {
        #[derive(Deserialize)]
        struct One {
            id: String,
            title: String,
        }
        let all: Vec<One> = self
            .task_call(
                session,
                "tickets_about",
                json!({ "kind": kind, "about": id }),
            )
            .await?;
        Ok(all.into_iter().map(|t| (t.id, t.title)).collect())
    }

    pub async fn ticket_targets(&self, session: &Session) -> Result<Targets, ErrorCode> {
        self.task_call(session, "ticket_targets", json!({})).await
    }

    /// Answers its id.
    pub async fn save_task(&self, session: &Session, draft: &Draft) -> Result<String, ErrorCode> {
        self.task_call(session, "save_task", json!({ "entry": draft.entry() }))
            .await
    }

    pub async fn task_reply(
        &self,
        session: &Session,
        id: &str,
        body: &str,
        files: &[String],
        album: Option<&str>,
    ) -> Result<Page, ErrorCode> {
        let mut args = json!({ "task": id, "body": body, "files": files });
        if let Some(a) = album {
            args["album"] = json!(a);
        }
        self.task_call(session, "task_reply", args).await
    }

    /// `take`, `leave`, `follow`, `unfollow`, `join`, `offer`, `withdraw`, `show`, `hide`.
    pub async fn task_do(
        &self,
        session: &Session,
        id: &str,
        what: &str,
    ) -> Result<Page, ErrorCode> {
        self.task_call(session, "task_do", json!({ "task": id, "what": what }))
            .await
    }

    pub async fn task_status(
        &self,
        session: &Session,
        id: &str,
        status: Status,
    ) -> Result<Page, ErrorCode> {
        self.task_call(
            session,
            "task_status",
            json!({ "task": id, "status": status.key() }),
        )
        .await
    }

    pub async fn task_add_people(
        &self,
        session: &Session,
        id: &str,
        people: &[String],
    ) -> Result<Page, ErrorCode> {
        self.task_call(
            session,
            "task_add_people",
            json!({ "task": id, "people": people }),
        )
        .await
    }

    pub async fn task_seen(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "task_seen", json!({ "task": id }))
            .await
            .map(|_| ())
    }

    pub async fn delete_task(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "delete_task", json!({ "task": id }))
            .await
            .map(|_| ())
    }

    pub async fn task_tick(
        &self,
        session: &Session,
        id: &str,
        part: &str,
        item: usize,
        ticked: bool,
    ) -> Result<Page, ErrorCode> {
        self.task_call(
            session,
            "task_tick",
            json!({ "task": id, "part": part, "item": item, "ticked": ticked }),
        )
        .await
    }

    /// A one-time link to send a file to. Errors: F-413, A-403, F-502.
    pub async fn task_file_link(
        &self,
        session: &Session,
        name: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        self.file_link(session, "task_file", name, mime, size).await
    }

    /// Once it is sent: its id, for a part or a reply.
    pub async fn finish_task_file(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        self.finish_file(session, "task_file", drive_id).await
    }

    /// Files sent and not used, or of a ticket that is gone, go to the Drive's trash.
    pub async fn tidy_task_files(
        &self,
        session: &Session,
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "task_files_tidy", "files": files }),
        )
        .await
    }

    /// An address that saves this file, for a few hours.
    pub async fn task_file(&self, session: &Session, id: &str) -> Result<String, ErrorCode> {
        self.file_pass(session, &format!("task_file={id}")).await
    }

    pub async fn ticket_rules(&self, session: &Session) -> Result<Rules, ErrorCode> {
        self.task_call(session, "ticket_rules", json!({})).await
    }

    pub async fn save_ticket_rules(
        &self,
        session: &Session,
        targets: &[String],
        rules: &[Rule],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_ticket_rules",
            json!({ "targets": targets, "rules": rules }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_names_each_by_person_or_title() {
        let d = Draft {
            title: "Lend us the tripod".into(),
            to: vec![
                To {
                    id: Some("p".into()),
                    name: "Ayoub".into(),
                    ..To::default()
                },
                To {
                    title: Some("t".into()),
                    ..To::default()
                },
            ],
            ..Draft::default()
        };
        let v = d.entry();
        assert_eq!(v["to"], json!([{ "person": "p" }, { "title": "t" }]));
        assert_eq!(v.get("id"), None);
    }

    #[test]
    fn a_page_is_its_row_and_more() {
        let p: Page =
            serde_json::from_value(json!({ "id": "a", "title": "Pictures", "status": "doing",
            "to": [{ "title": "t", "name": "Media", "builtin": "media_team" }], "on": true,
            "entries": [{ "id": "e", "kind": "took", "by": { "id": "p", "name": "Amina" } }] }))
            .unwrap();
        assert_eq!(p.row.status, Status::Doing);
        assert_eq!(p.row.to[0].builtin.as_deref(), Some("media_team"));
        assert!(p.on && p.entries[0].body.is_none());
    }
}
