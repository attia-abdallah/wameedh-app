//! Feedback before the certificate (P4.11, P4.12, P4.05): what a workshop asks and whom, the
//! answers sent, and every answer the reader may see.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::workshops::FormQuestion;

/// What a workshop asks, in its editor.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default)]
pub struct Setup {
    pub on: bool,
    /// Everyone who gets a certificate; the chosen people otherwise.
    pub everyone: bool,
    pub people: Vec<String>,
    pub questions: Vec<FormQuestion>,
    pub may_edit: bool,
}

impl Default for Setup {
    fn default() -> Self {
        Self {
            on: false,
            everyone: true,
            people: Vec::new(),
            questions: Vec::new(),
            may_edit: false,
        }
    }
}

impl Setup {
    /// How many there are to answer: a picture asks nothing.
    pub fn asked(&self) -> usize {
        self.questions
            .iter()
            .filter(|q| q.kind != "picture")
            .count()
    }
}

/// Someone who can be chosen.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Candidate {
    pub id: String,
    pub name: String,
    pub came: u32,
    pub justified: u32,
    pub absent: u32,
    /// What they did, for the team.
    pub role: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Candidates {
    pub sessions: u32,
    pub people: Vec<Candidate>,
}

/// What one person answered, by question.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answered {
    pub person: String,
    pub answers: HashMap<String, Value>,
    /// `2026-12-13`.
    pub sent: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asking {
    pub id: String,
    pub name: String,
    pub everyone: bool,
    /// `2026-12`.
    pub month: String,
    pub questions: Vec<FormQuestion>,
    pub asked: Vec<String>,
    /// The latest first.
    pub answers: Vec<Answered>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AllFeedback {
    /// The latest first.
    pub workshops: Vec<Asking>,
    pub people: BTreeMap<String, String>,
    pub files: HashMap<String, String>,
}

/// Someone who answered, over every workshop.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Answerer {
    pub id: String,
    pub name: String,
    pub answered: usize,
    pub asked: usize,
    /// The days of their first and last feedback.
    pub first: String,
    pub last: String,
}

impl AllFeedback {
    pub fn name(&self, person: &str) -> &str {
        self.people.get(person).map_or("", String::as_str)
    }

    /// Whoever answered at least once, by name.
    pub fn answerers(&self) -> Vec<Answerer> {
        let mut by: BTreeMap<&str, Answerer> = BTreeMap::new();
        for w in &self.workshops {
            for a in &w.answers {
                let p = by.entry(&a.person).or_insert_with(|| Answerer {
                    id: a.person.clone(),
                    name: self.name(&a.person).to_string(),
                    first: a.sent.clone(),
                    ..Answerer::default()
                });
                p.answered += 1;
                if a.sent < p.first {
                    p.first = a.sent.clone();
                }
                if a.sent > p.last {
                    p.last = a.sent.clone();
                }
            }
        }
        for w in &self.workshops {
            let once: HashSet<&str> = w.asked.iter().map(String::as_str).collect();
            for id in once {
                if let Some(p) = by.get_mut(id) {
                    p.asked += 1;
                }
            }
        }
        let mut all: Vec<_> = by.into_values().collect();
        all.sort_by_key(|p| (p.name.to_lowercase(), p.id.clone()));
        all
    }
}

impl Supa {
    /// Whether a workshop asks for feedback, and whom: None is everyone who gets a certificate.
    pub async fn save_feedback(
        &self,
        session: &Session,
        workshop: &str,
        ask: bool,
        people: Option<&[String]>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_feedback",
            json!({ "workshop": workshop, "ask": ask, "people": people }),
        )
        .await
        .map(|_| ())
    }

    /// Its questions, whole; their ids come back in order.
    pub async fn save_feedback_questions(
        &self,
        session: &Session,
        workshop: &str,
        questions: &[FormQuestion],
    ) -> Result<Vec<String>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "save_feedback_questions",
                json!({ "workshop": workshop, "questions": questions }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn feedback_candidates(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Candidates, ErrorCode> {
        let v = self
            .rpc(
                session,
                "feedback_candidates",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// The answers before a certificate; None skips them.
    pub async fn send_feedback(
        &self,
        session: &Session,
        workshop: &str,
        answers: Option<&HashMap<String, Value>>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "send_feedback",
            json!({ "workshop": workshop, "answers": answers }),
        )
        .await
        .map(|_| ())
    }

    pub async fn all_feedback(&self, session: &Session) -> Result<AllFeedback, ErrorCode> {
        let v = self.rpc(session, "all_feedback", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_are_counted_over_every_workshop() {
        let all: AllFeedback = serde_json::from_value(json!({
            "people": { "a": "Sara", "b": "Amina", "c": "Karim" },
            "workshops": [
                { "id": "1", "asked": ["a", "b", "c"], "answers": [
                    { "person": "a", "sent": "2026-12-13" }, { "person": "b", "sent": "2026-12-12" }] },
                { "id": "2", "asked": ["b", "c"], "answers": [{ "person": "b", "sent": "2026-10-02" }] },
                { "id": "3", "asked": ["b"], "answers": [] }
            ]
        }))
        .unwrap();
        let p = all.answerers();
        assert_eq!(p.len(), 2);
        assert_eq!(
            (p[0].name.as_str(), p[0].answered, p[0].asked),
            ("Amina", 2, 3)
        );
        assert_eq!(
            (p[0].first.as_str(), p[0].last.as_str()),
            ("2026-10-02", "2026-12-12")
        );
        assert_eq!((p[1].answered, p[1].asked), (1, 1));
    }
}
