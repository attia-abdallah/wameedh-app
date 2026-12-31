//! Loans: lending (P9.04), taking back and pardoning (P9.05), everything that is out and what
//! happened (P9.06), one borrower (P9.07), and what someone holds themselves (P9.09).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// How many of an item someone still has.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Out {
    /// The item's id.
    pub item: String,
    #[serde(default)]
    pub code: String,
    pub name: String,
    #[serde(default)]
    pub photo: Option<String>,
    pub n: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Loan {
    pub id: String,
    pub borrower: String,
    /// Who has it.
    pub name: String,
    /// "Hack It 2027".
    #[serde(default)]
    pub purpose: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    /// "2027-01-23".
    #[serde(default)]
    pub back_by: Option<String>,
    /// "2026-12-07".
    pub since: String,
    #[serde(default)]
    pub lent_by: Option<String>,
    pub items: Vec<Out>,
    /// The team it is with, for someone in it (P9.09).
    #[serde(default)]
    pub team: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Loans {
    /// May lend and take back.
    pub edits: bool,
    /// May pardon what won't come back (R141).
    pub pardons: bool,
    /// Late first, then the oldest.
    pub loans: Vec<Loan>,
}

/// "Arduino Uno 2", in the history.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Count {
    /// The item's id.
    #[serde(default)]
    pub item: String,
    pub name: String,
    pub n: u32,
    /// It isn't in the inventory any more: there is no page to open.
    #[serde(default)]
    pub removed: bool,
    /// Of a take back: how many still count, after a correction.
    #[serde(default)]
    pub now: Option<u32>,
    /// And how many of those can still be corrected.
    #[serde(default)]
    pub can: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Move {
    Lent,
    Back,
    Pardoned,
    WrittenOff,
    /// Fewer came back than was marked.
    Corrected,
}

/// What was done at once.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Moved {
    pub kind: Move,
    /// "2026-12-07".
    pub on: String,
    pub items: Vec<Count>,
    #[serde(default)]
    pub borrower: Option<String>,
    #[serde(default)]
    pub who: Option<String>,
    #[serde(default)]
    pub note: Option<String>,
    #[serde(default)]
    pub by: Option<String>,
    /// The loan, on a borrower's page.
    #[serde(default)]
    pub loan: Option<String>,
    /// Of a take back: what a correction names.
    #[serde(default, rename = "move")]
    pub mv: Option<String>,
    /// Of a correction: the day of the take back it corrects.
    #[serde(default)]
    pub of: Option<String>,
}

/// A loan with nothing out any more.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Closed {
    pub id: String,
    #[serde(default)]
    pub purpose: Option<String>,
    pub since: String,
}

/// Someone in a group that borrows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Member {
    /// None for someone without an account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    pub name: String,
    /// To call someone without an account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone: Option<String>,
    #[serde(default)]
    pub lead: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Borrower {
    pub id: String,
    pub name: String,
    /// They have an account.
    pub account: bool,
    /// Whose, to open a ticket to them.
    #[serde(default)]
    pub person: Option<String>,
    /// Of someone without one.
    #[serde(default)]
    pub phone: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub group: Option<String>,
    /// A team or a project, not a person.
    #[serde(default)]
    pub grouped: bool,
    /// A team of the app: its people change there, not here.
    #[serde(default)]
    pub fixed: bool,
    /// Who is in it, for a group, the lead first.
    #[serde(default)]
    pub members: Vec<Member>,
    /// The teams that hold something too.
    #[serde(default)]
    pub teams: Vec<String>,
    /// What they hold, the oldest first.
    pub loans: Vec<Loan>,
    pub closed: Vec<Closed>,
    /// What came back or was pardoned, the latest first.
    pub back: Vec<Moved>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct TitleOf {
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
}

/// Someone to lend to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Found {
    /// An account's id.
    #[serde(default)]
    pub person: Option<String>,
    /// Someone without one who borrowed before.
    #[serde(default)]
    pub borrower: Option<String>,
    pub name: String,
    #[serde(default)]
    pub username: Option<String>,
    #[serde(default)]
    pub level: Option<String>,
    #[serde(default)]
    pub title: Option<TitleOf>,
    #[serde(default)]
    pub phone: Option<String>,
    /// Which team or project of the app it is: its kind and its id.
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    /// Who is in it, for a group, and what it is for.
    #[serde(default)]
    pub members: Option<Vec<Member>>,
    #[serde(default)]
    pub event: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum To {
    Person(String),
    Borrower(String),
    Without {
        name: String,
        phone: String,
    },
    /// A new group.
    Group {
        name: String,
        members: Vec<Member>,
    },
    /// A team or a project of the app.
    Of {
        source: String,
        id: String,
    },
}

impl To {
    fn json(&self) -> Value {
        match self {
            To::Person(id) => json!({ "person": id }),
            To::Borrower(id) => json!({ "borrower": id }),
            To::Without { name, phone } => json!({ "name": name, "phone": phone }),
            To::Group { name, members } => json!({ "name": name, "members": members }),
            To::Of { source, id } => json!({ "source": source, "id": id }),
        }
    }
}

/// An item's id and how many.
pub type Lines = Vec<(String, u32)>;

fn lines_json(l: &Lines) -> Value {
    l.iter()
        .map(|(item, n)| json!({ "item": item, "n": n }))
        .collect()
}

/// What happened to one item of a loan.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct BackLine {
    pub item: String,
    /// How many came back, the broken ones too.
    pub n: u32,
    /// Of those, how many are broken: they leave the stock.
    pub broken: u32,
    /// How many won't come back: pardoned.
    pub gone: u32,
    pub why: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LoanDraft {
    pub to: To,
    pub lines: Lines,
    pub purpose: Option<String>,
    /// The workshop it is for.
    pub workshop: Option<String>,
    pub back_by: Option<String>,
    pub note: Option<String>,
    /// The day it was lent; None is today.
    pub lent_on: Option<String>,
}

/// The loan, and whose it is.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Done {
    pub loan: String,
    pub borrower: String,
}

/// Why nothing moved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotMoved {
    /// There are fewer: how many of each there really are.
    Short(Lines),
    Error(ErrorCode),
}

impl From<ErrorCode> for NotMoved {
    fn from(code: ErrorCode) -> Self {
        NotMoved::Error(code)
    }
}

fn moved(v: Value) -> Result<Done, NotMoved> {
    if let Some(short) = v["short"].as_array() {
        return Err(NotMoved::Short(
            short
                .iter()
                .filter_map(|x| Some((x["item"].as_str()?.to_string(), x["n"].as_u64()? as u32)))
                .collect(),
        ));
    }
    serde_json::from_value(v).map_err(|_| ErrorCode::D500.into())
}

/// What a loan can be for: a workshop or an event.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Purpose {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct MyLoans {
    /// They hold something, or did once.
    pub held: bool,
    pub loans: Vec<Loan>,
}

impl Supa {
    async fn read_loans<T: serde::de::DeserializeOwned>(
        &self,
        session: &Session,
        ask: &str,
        body: Value,
    ) -> Result<T, ErrorCode> {
        let v = self.rpc(session, ask, body).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P9.06, out now. Errors: A-403 without the inventory power.
    pub async fn loans(&self, session: &Session) -> Result<Loans, ErrorCode> {
        self.read_loans(session, "logistics_loans", json!({})).await
    }

    /// P9.06, everything that was done, the latest first.
    pub async fn loans_history(&self, session: &Session) -> Result<Vec<Moved>, ErrorCode> {
        self.read_loans(session, "loans_history", json!({})).await
    }

    pub async fn borrower(&self, session: &Session, id: &str) -> Result<Borrower, ErrorCode> {
        self.read_loans(session, "borrower_page", json!({ "borrower": id }))
            .await
    }

    /// A reminder into the Inbox of whoever has the loan (P9.07).
    pub async fn remind_borrower(
        &self,
        session: &Session,
        loan: &str,
        draft: &crate::notify::Draft,
    ) -> Result<crate::notify::Sent, ErrorCode> {
        self.read_loans(
            session,
            "loan_remind",
            json!({ "loan": loan, "tone": draft.tone, "title": draft.title, "body": draft.body }),
        )
        .await
    }

    /// Who to lend to, from two letters of the name or the username.
    pub async fn find_borrowers(
        &self,
        session: &Session,
        words: &str,
    ) -> Result<Vec<Found>, ErrorCode> {
        self.read_loans(session, "borrowers_find", json!({ "words": words }))
            .await
    }

    pub async fn loan_purposes(&self, session: &Session) -> Result<Vec<Purpose>, ErrorCode> {
        self.read_loans(session, "loan_purposes", json!({})).await
    }

    /// Lends; `mv` is this press's own id, so that sending it again lends once.
    pub async fn lend(&self, session: &Session, mv: &str, d: &LoanDraft) -> Result<Done, NotMoved> {
        let body = json!({ "move": mv, "borrower": d.to.json(), "lines": lines_json(&d.lines),
            "purpose": d.purpose, "workshop": d.workshop, "back_by": d.back_by, "note": d.note,
            "lent_on": d.lent_on });
        moved(self.rpc(session, "loan_lend", body).await?)
    }

    pub async fn take_back(
        &self,
        session: &Session,
        mv: &str,
        loan: &str,
        lines: &[BackLine],
    ) -> Result<Done, NotMoved> {
        let body = json!({ "move": mv, "loan": loan, "lines": lines, "note": null });
        moved(self.rpc(session, "loan_take_back", body).await?)
    }

    /// These won't come back: they leave the stock and the borrower.
    pub async fn pardon(
        &self,
        session: &Session,
        mv: &str,
        loan: &str,
        lines: &Lines,
        note: &str,
    ) -> Result<Done, NotMoved> {
        let body = json!({ "move": mv, "loan": loan, "lines": lines_json(lines), "note": note });
        moved(self.rpc(session, "loan_pardon", body).await?)
    }

    /// Fewer came back than the take back `back` marked: `lines` says how many really did.
    /// `Short` is how many can be corrected still.
    pub async fn correct_back(
        &self,
        session: &Session,
        mv: &str,
        back: &str,
        lines: &Lines,
    ) -> Result<Done, NotMoved> {
        let body = json!({ "move": mv, "back": back, "lines": lines_json(lines) });
        moved(self.rpc(session, "loan_correct", body).await?)
    }

    /// As if it never was, for two minutes.
    pub async fn undo_loan(&self, session: &Session, mv: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "loan_undo", json!({ "move": mv }))
            .await
            .map(|_| ())
    }

    /// The loans of someone without an account go to `person`; answers the borrower they are now.
    pub async fn link_borrower(
        &self,
        session: &Session,
        borrower: &str,
        person: &str,
    ) -> Result<String, ErrorCode> {
        let body = json!({ "borrower": borrower, "person": person });
        let v = self.rpc(session, "borrower_link", body).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Changes a group written in Lend.
    pub async fn save_group(
        &self,
        session: &Session,
        borrower: &str,
        name: &str,
        members: &[Member],
    ) -> Result<(), ErrorCode> {
        let body = json!({ "borrower": borrower, "name": name, "members": members });
        self.rpc(session, "borrower_group_save", body)
            .await
            .map(|_| ())
    }

    pub async fn my_loans(&self, session: &Session) -> Result<MyLoans, ErrorCode> {
        self.read_loans(session, "my_loans", json!({})).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_database_answers() {
        let l: Loans = serde_json::from_value(json!({ "edits": true, "pardons": false, "loans": [
            { "id": "l", "borrower": "b", "name": "Karim Bouzid", "since": "2026-11-15", "back_by": "2026-11-30",
              "items": [{ "item": "i", "code": "SEN-001", "name": "Ultrasonic sensor", "n": 2 }] }] }))
        .unwrap();
        assert_eq!((l.loans[0].items[0].n, &l.loans[0].purpose), (2, &None));
        let h: Vec<Moved> = serde_json::from_value(json!([
            { "kind": "written_off", "on": "2026-12-05", "items": [{ "name": "LCD", "n": 1 }], "note": "cracked", "by": "Nassim" }
        ]))
        .unwrap();
        assert_eq!((h[0].kind, h[0].who.as_deref()), (Move::WrittenOff, None));
        let c: Moved =
            serde_json::from_value(json!({ "kind": "back", "on": "2026-12-06", "move": "m",
            "items": [{ "item": "i", "name": "Sensor", "n": 2, "now": 1, "can": 0 }] }))
            .unwrap();
        assert_eq!((c.mv.as_deref(), c.items[0].can), (Some("m"), Some(0)));
        let c: Moved = serde_json::from_value(
            json!({ "kind": "corrected", "on": "2026-12-09", "of": "2026-12-06",
            "items": [{ "item": "i", "name": "Sensor", "n": 1, "removed": true }] }),
        )
        .unwrap();
        assert!(c.kind == Move::Corrected && c.items[0].removed && c.of.is_some());
        let b: Borrower =
            serde_json::from_value(json!({ "id": "b", "name": "Ilyes", "account": false,
            "phone": "0555", "loans": [], "closed": [], "back": [] }))
            .unwrap();
        assert!(!b.account && b.members.is_empty());
    }

    #[test]
    fn says_how_many_there_really_are() {
        assert_eq!(
            moved(json!({ "short": [{ "item": "i", "n": 12 }] })),
            Err(NotMoved::Short(vec![("i".into(), 12)]))
        );
        let done = Done {
            loan: "l".into(),
            borrower: "b".into(),
        };
        assert_eq!(moved(json!({ "loan": "l", "borrower": "b" })), Ok(done));
        assert_eq!(moved(json!(null)), Err(NotMoved::Error(ErrorCode::D500)));
    }

    #[test]
    fn one_way_to_say_who() {
        assert_eq!(To::Person("p".into()).json(), json!({ "person": "p" }));
        let without = To::Without {
            name: "Ilyes".into(),
            phone: String::new(),
        };
        assert_eq!(without.json(), json!({ "name": "Ilyes", "phone": "" }));
        let group = To::Group {
            name: "Volt".into(),
            members: vec![Member {
                name: "Samir".into(),
                ..Default::default()
            }],
        };
        assert_eq!(
            group.json(),
            json!({ "name": "Volt", "members": [{ "name": "Samir", "lead": false }] })
        );
    }
}
