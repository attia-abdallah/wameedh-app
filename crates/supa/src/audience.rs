//! Audience rules (P0.43): who can see something and who can apply to it. The rule is
//! stored next to what it limits; the database checks it (`app.audience_can`) and counts
//! who matches (`public.audience_count`).

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::profile::{Choice, QuestionKind, Words};

/// Who can see it ("anyone", "accounts", "members", "conditions") and who can apply
/// ("same", "members", "conditions").
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudienceRule {
    pub see: Part,
    pub apply: Part,
}

impl Default for AudienceRule {
    fn default() -> Self {
        Self {
            see: Part {
                mode: "accounts".into(),
                groups: Vec::new(),
            },
            apply: Part {
                mode: "same".into(),
                groups: Vec::new(),
            },
        }
    }
}

/// One part of a rule: its mode and, for conditions, groups joined by "or" of
/// conditions joined by "and".
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Part {
    pub mode: String,
    #[serde(default)]
    pub groups: Vec<Vec<Condition>>,
}

/// A condition on a profile answer (`on` = "question" with its `key`), a title, a power, a
/// person or a workshop they were accepted in ("any", or its id). `value` is null while the condition is unfinished.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Condition {
    pub on: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub key: String,
    pub op: String,
    #[serde(default)]
    pub value: Value,
}

impl Condition {
    /// Has what it needs to be checked.
    pub fn ready(&self) -> bool {
        let empty = match &self.value {
            Value::Null => true,
            Value::String(s) => s.is_empty(),
            Value::Array(a) => a.is_empty(),
            _ => false,
        };
        !empty && !self.op.is_empty() && (self.on != "question" || !self.key.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SubjectQuestion {
    pub key: String,
    pub kind: QuestionKind,
    pub label: Words,
    #[serde(default)]
    pub options: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SubjectTitle {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
}

/// An open account, for "Person is one of" (picked people, 851:162790).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SubjectPerson {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub username: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SubjectWorkshop {
    pub id: String,
    pub name: String,
}

/// What a condition can be about.
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct Subjects {
    #[serde(default)]
    pub questions: Vec<SubjectQuestion>,
    #[serde(default)]
    pub titles: Vec<SubjectTitle>,
    #[serde(default)]
    pub people: Vec<SubjectPerson>,
    /// The posted workshops, for "Accepted in a workshop is one of".
    #[serde(default)]
    pub workshops: Vec<SubjectWorkshop>,
}

/// The condition that keeps the most accounts from seeing it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Worst {
    pub key: String,
    pub op: String,
    #[serde(default)]
    pub value: Value,
    pub failed: u32,
    pub unanswered: u32,
}

/// "Matches today".
#[derive(Debug, Clone, PartialEq, Default, Deserialize)]
pub struct AudienceCount {
    pub see: u32,
    pub apply: u32,
    #[serde(default)]
    pub worst: Option<Worst>,
}

impl Supa {
    /// P0.43: the questions and titles a condition can be about.
    pub async fn audience_subjects(&self, session: &Session) -> Result<Subjects, ErrorCode> {
        let v = self.rpc(session, "audience_subjects", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P0.43: how many accounts can see and apply with this rule.
    pub async fn audience_count(
        &self,
        session: &Session,
        rule: &AudienceRule,
    ) -> Result<AudienceCount, ErrorCode> {
        let v = self
            .rpc(session, "audience_count", json!({ "rule": rule }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unfinished_conditions_are_not_ready() {
        let c = Condition {
            on: "question".into(),
            key: "level".into(),
            op: "one_of".into(),
            value: json!([]),
        };
        assert!(!c.ready());
        let c = Condition {
            value: json!(["L2"]),
            ..c
        };
        assert!(c.ready());
        let t = Condition {
            on: "title".into(),
            op: "is".into(),
            ..Default::default()
        };
        assert!(!t.ready());
    }
}
