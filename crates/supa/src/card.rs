//! P0.18 Member card and P0.17 Me full: `public.my_card()`.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CardTitle {
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct MyCard {
    /// Holds a club-wide title other than App admin: the card shows.
    #[serde(default)]
    pub member: bool,
    /// W-0142.
    #[serde(default)]
    pub card: Option<String>,
    /// What the QR holds: the number and this person's own secret (`my_code`), so that
    /// a number read off a card doesn't get anyone in.
    #[serde(default)]
    pub code: Option<String>,
    /// YYYY-MM-DD: Joined the club, or the account's day.
    pub since: String,
    /// Me's line: the titles held club-wide, not Member or App admin.
    #[serde(default)]
    pub titles: Vec<CardTitle>,
}

impl MyCard {
    /// What the QR says; the number alone until the code was read once.
    pub fn qr(&self) -> Option<&str> {
        self.code.as_deref().or(self.card.as_deref())
    }
}

impl Supa {
    pub async fn my_card(&self, session: &Session) -> Result<MyCard, ErrorCode> {
        let v = self.rpc(session, "my_card", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_card() {
        let c: MyCard = serde_json::from_value(json!({
            "member": true, "card": "W-0142", "since": "2025-10-01",
            "titles": [{ "name": "Media team", "builtin": "media_team" }]
        }))
        .unwrap();
        assert_eq!(c.card.as_deref(), Some("W-0142"));
        assert_eq!(c.qr(), Some("W-0142"));
        let with = MyCard {
            code: Some("W-0142.s3cret".into()),
            ..c
        };
        assert_eq!(with.qr(), Some("W-0142.s3cret"));
        let none: MyCard =
            serde_json::from_value(json!({ "member": false, "since": "2026-12-01" })).unwrap();
        assert!(!none.member && none.titles.is_empty());
    }
}
