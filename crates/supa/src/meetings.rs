//! Meetings (P7.14, R136): calling one, adding to it, its report, who came and who sees it.
//! The database decides who may do each; these are its functions.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::tasks::{TaskFile, Who};
use crate::text::{Block, ready};
use crate::workshops::FormQuestion;

/// A row of the list.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub id: String,
    pub title: String,
    /// `2026-12-14`, `18:00`.
    pub day: String,
    pub time: String,
    pub place: String,
    pub invited: u32,
    /// Closed to everyone: only its caller and the app admin still find it.
    pub closed: bool,
    pub reported: bool,
    /// None once their account is gone.
    pub report_by: Option<String>,
    /// Who called it and who was invited, and the report's words: what the search reads.
    pub names: Vec<String>,
    pub words: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Lists {
    /// The reader may call one.
    pub call: bool,
    /// The soonest first.
    pub upcoming: Vec<Row>,
    /// The latest first.
    pub history: Vec<Row>,
}

/// Who it was called for: a person by `id`, or a title by `title` with how many it brought.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct For {
    pub id: Option<String>,
    pub title: Option<String>,
    pub name: String,
    pub builtin: Option<String>,
    pub people: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Invited {
    pub id: String,
    pub name: String,
    pub came: bool,
}

/// What someone answered to a question asked in it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    pub name: String,
    pub answer: Value,
}

/// What someone added: words, files, or a question for everyone.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Added {
    pub id: String,
    pub by: Option<Who>,
    pub body: Vec<Block>,
    pub files: Vec<TaskFile>,
    /// The reader may take it off.
    pub mine: bool,
    /// Its id is what was added's.
    pub question: Option<FormQuestion>,
    /// The reader's own answer, and everyone's, the first first.
    pub my: Option<Value>,
    pub answers: Vec<Answer>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SeenBy {
    #[default]
    Invited,
    Board,
    Members,
    Nobody,
}

impl SeenBy {
    pub const ALL: [SeenBy; 4] = [
        SeenBy::Invited,
        SeenBy::Board,
        SeenBy::Members,
        SeenBy::Nobody,
    ];

    pub fn key(self) -> &'static str {
        match self {
            SeenBy::Invited => "invited",
            SeenBy::Board => "board",
            SeenBy::Members => "members",
            SeenBy::Nobody => "nobody",
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    #[serde(flatten)]
    pub row: Row,
    /// Called by the reader, or they are the app admin.
    pub runs: bool,
    /// The reader was invited.
    pub mine: bool,
    pub seen_by: SeenBy,
    pub called_by: Option<Who>,
    pub closed_by: Option<Who>,
    pub closed_on: Option<String>,
    pub begun: bool,
    pub over: bool,
    pub to: Vec<For>,
    pub people: Vec<Invited>,
    pub programme: Vec<Block>,
    pub report: Vec<Block>,
    /// `2026-12-14T19:20`.
    pub report_on: Option<String>,
    pub added: Vec<Added>,
}

impl Page {
    pub fn came(&self) -> usize {
        self.people.iter().filter(|p| p.came).count()
    }

    /// Adds to it, writes its report, says who came.
    pub fn takes_part(&self) -> bool {
        self.runs || self.mine
    }
}

/// A title to invite, and who holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Title {
    pub id: String,
    pub name: String,
    pub builtin: Option<String>,
    pub people: Vec<String>,
}

/// What `save_meeting` takes. Without an id it calls one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Draft {
    pub id: String,
    pub title: String,
    pub day: String,
    pub time: String,
    pub place: String,
    pub to: Vec<For>,
    pub programme: Vec<Block>,
}

impl Draft {
    fn entry(&self) -> Value {
        let to: Vec<Value> = self
            .to
            .iter()
            .map(|t| match &t.title {
                Some(title) => json!({ "title": title }),
                None => json!({ "person": t.id }),
            })
            .collect();
        let mut v = json!({
            "title": self.title, "day": self.day, "time": self.time, "place": self.place,
            "to": to, "programme": ready(self.programme.clone()),
        });
        if !self.id.is_empty() {
            v["id"] = json!(self.id);
        }
        v
    }
}

impl Supa {
    async fn meeting_call<T: serde::de::DeserializeOwned>(
        &self,
        session: &Session,
        name: &str,
        args: Value,
    ) -> Result<T, ErrorCode> {
        let v = self.rpc(session, name, args).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn meetings_list(&self, session: &Session) -> Result<Lists, ErrorCode> {
        self.meeting_call(session, "meetings_list", json!({})).await
    }

    pub async fn meeting_page(&self, session: &Session, id: &str) -> Result<Page, ErrorCode> {
        self.meeting_call(session, "meeting_page", json!({ "meeting": id }))
            .await
    }

    pub async fn meeting_titles(&self, session: &Session) -> Result<Vec<Title>, ErrorCode> {
        self.meeting_call(session, "meeting_titles", json!({}))
            .await
    }

    /// Answers its id.
    pub async fn save_meeting(
        &self,
        session: &Session,
        draft: &Draft,
    ) -> Result<String, ErrorCode> {
        self.meeting_call(session, "save_meeting", json!({ "entry": draft.entry() }))
            .await
    }

    /// Cancels one to come; its people are told.
    pub async fn delete_meeting(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "delete_meeting", json!({ "meeting": id }))
            .await
            .map(|_| ())
    }

    pub async fn meeting_add(
        &self,
        session: &Session,
        id: &str,
        body: Vec<Block>,
        files: &[String],
    ) -> Result<Page, ErrorCode> {
        self.meeting_call(
            session,
            "meeting_add",
            json!({ "meeting": id, "body": ready(body), "files": files }),
        )
        .await
    }

    pub async fn meeting_take_off(
        &self,
        session: &Session,
        added: &str,
    ) -> Result<Page, ErrorCode> {
        self.meeting_call(session, "meeting_take_off", json!({ "added": added }))
            .await
    }

    /// A question for everyone (407:50555).
    pub async fn meeting_ask(
        &self,
        session: &Session,
        id: &str,
        question: &FormQuestion,
    ) -> Result<Page, ErrorCode> {
        self.meeting_call(
            session,
            "meeting_ask",
            json!({ "meeting": id, "question": question }),
        )
        .await
    }

    /// The reader's answer to one; an empty one takes it back.
    pub async fn meeting_answer(
        &self,
        session: &Session,
        added: &str,
        answer: &Value,
    ) -> Result<Page, ErrorCode> {
        self.meeting_call(
            session,
            "meeting_answer",
            json!({ "added": added, "answer": answer }),
        )
        .await
    }

    /// The report, with who came.
    pub async fn meeting_report(
        &self,
        session: &Session,
        id: &str,
        body: Vec<Block>,
        people: &[String],
    ) -> Result<Page, ErrorCode> {
        self.meeting_call(
            session,
            "meeting_report",
            json!({ "meeting": id, "body": ready(body), "people": people }),
        )
        .await
    }

    pub async fn meeting_shown_to(
        &self,
        session: &Session,
        id: &str,
        who: SeenBy,
    ) -> Result<Page, ErrorCode> {
        self.meeting_call(
            session,
            "meeting_shown_to",
            json!({ "meeting": id, "who": who.key() }),
        )
        .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_as_the_database_sends_it() {
        let p: Page = serde_json::from_value(json!({
            "id": "m1", "title": "Board meeting", "day": "2026-12-14", "time": "18:00", "place": "Club room",
            "invited": 2, "reported": true, "report_by": "Meriem Kaci", "runs": true, "mine": false,
            "seen_by": "board", "begun": true, "over": false,
            "to": [{ "title": "t1", "name": "Board", "builtin": "board_member", "people": 9 }, { "id": "u2", "name": "Karim" }],
            "people": [{ "id": "u1", "name": "Meriem", "came": true }, { "id": "u2", "name": "Karim" }],
            "report": [{ "k": "p", "c": [{ "t": "The bus" }] }], "report_on": "2026-12-14T19:20",
            "added": [{ "id": "a1", "by": { "id": "u1", "name": "Meriem" }, "files": [{ "id": "f1", "name": "bus.pdf", "mime": "application/pdf", "size": 9 }] }]
        }))
        .unwrap();
        assert_eq!(p.row.title, "Board meeting");
        assert_eq!((p.came(), p.people.len()), (1, 2));
        assert_eq!(p.seen_by, SeenBy::Board);
        assert!(p.takes_part() && p.programme.is_empty() && p.added[0].body.is_empty());
        // Kept on the device, it comes back the same.
        let again: Page = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(again, p);
    }

    #[test]
    fn a_draft_says_people_and_titles() {
        let d = Draft {
            to: vec![
                For {
                    title: Some("t1".into()),
                    ..For::default()
                },
                For {
                    id: Some("u2".into()),
                    ..For::default()
                },
            ],
            ..Draft::default()
        };
        let v = d.entry();
        assert_eq!(v["to"], json!([{ "title": "t1" }, { "person": "u2" }]));
        assert_eq!(v["programme"], json!([]));
        assert!(v.get("id").is_none());
    }
}
