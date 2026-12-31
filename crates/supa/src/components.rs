//! Public components (P9.11): what the club has for members' projects, read from the inventory
//! as it stands, and what logistics changes about it for the public.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::audience::AudienceRule;
use crate::auth::Session;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Category {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Component {
    /// Its item's, or its own when the club doesn't have it.
    pub id: String,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub category: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub photo: Option<String>,
    /// How many the club has: only for who holds the power, and none for one it doesn't have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub n: Option<u32>,
    /// While managing: the item's name in the inventory. None for one the club doesn't have.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_name: Option<String>,
    /// While managing: who sees it, when it isn't whoever sees the list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<AudienceRule>,
    #[serde(default)]
    pub hidden: bool,
}

impl Component {
    /// While managing: the club doesn't have it, it was only put on the list.
    pub fn added(&self) -> bool {
        self.own_name.is_none()
    }
    /// What it says already, shown or not.
    pub fn saying(&self, shown: bool) -> Saying {
        Saying {
            shown,
            name: self.name.clone(),
            note: self.note.clone().unwrap_or_default(),
            category: self.category.clone(),
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Components {
    /// May change the list.
    #[serde(default)]
    pub edits: bool,
    /// While managing: who sees the list; none: every account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub who: Option<AudienceRule>,
    pub categories: Vec<Category>,
    pub components: Vec<Component>,
}

impl Components {
    pub fn category_of(&self, c: &Component) -> Option<&Category> {
        let id = c.category.as_ref()?;
        self.categories.iter().find(|x| x.id == *id)
    }
    pub fn get(&self, id: &str) -> Option<&Component> {
        self.components.iter().find(|c| c.id == id)
    }
}

/// What is typed about one: an item's name left empty is its own again.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Saying {
    pub shown: bool,
    pub name: String,
    pub note: String,
    /// Only of one the club doesn't have.
    pub category: Option<String>,
}

impl Supa {
    /// `managing`: with the hidden ones. Errors: A-403 without the power.
    pub async fn public_components(
        &self,
        session: &Session,
        managing: bool,
    ) -> Result<Components, ErrorCode> {
        let v = self
            .rpc(
                session,
                "public_components",
                json!({ "managing": managing }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Whether the list has something for this person.
    pub async fn sees_components(&self, session: &Session) -> Result<bool, ErrorCode> {
        let v = self.rpc(session, "sees_components", json!({})).await?;
        v.as_bool().ok_or(ErrorCode::D500)
    }

    /// Who sees the list, or one component of it. No rule: every account, or like the list.
    pub async fn components_who_save(
        &self,
        session: &Session,
        id: Option<&str>,
        rule: Option<&AudienceRule>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "components_who_save",
            json!({ "component": id, "rule": rule }),
        )
        .await
        .map(|_| ())
    }

    pub async fn component_save(
        &self,
        session: &Session,
        id: &str,
        says: &Saying,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "component_save",
            json!({
                "component": id, "shown": says.shown, "name": says.name, "note": says.note,
                "category": says.category,
            }),
        )
        .await
        .map(|_| ())
    }

    /// One the club doesn't have. `id` is made on the device: asked twice, it is added once.
    pub async fn component_add(
        &self,
        session: &Session,
        id: &str,
        says: &Saying,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "component_add",
            json!({
                "component": id, "shown": says.shown, "name": says.name, "note": says.note,
                "category": says.category,
            }),
        )
        .await
        .map(|_| ())
    }

    pub async fn component_remove(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "component_remove", json!({ "component": id }))
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn showing_or_hiding_one_keeps_what_it_says() {
        let c = Component {
            id: "i1".into(),
            name: "Arduino".into(),
            note: Some("Ask first".into()),
            category: Some("c1".into()),
            own_name: Some("Arduino Uno".into()),
            hidden: true,
            ..Default::default()
        };
        let s = c.saying(true);
        assert!(s.shown);
        assert_eq!((s.name.as_str(), s.note.as_str()), ("Arduino", "Ask first"));
        assert_eq!(s.category.as_deref(), Some("c1"));
    }

    #[test]
    fn reads_the_list_the_database_answers() {
        let all: Components = serde_json::from_value(json!({
            "edits": true,
            "categories": [{ "id": "c1", "name": "Motors" }],
            "components": [
                { "id": "i1", "name": "Mini servo", "category": "c1", "photo": "p1", "n": 13, "own_name": "Micro servo", "hidden": true },
                { "id": "x1", "name": "Raspberry Pi", "note": "Ask us" },
            ],
        }))
        .unwrap();
        assert_eq!(all.category_of(&all.components[0]).unwrap().name, "Motors");
        assert!(all.components[0].hidden && !all.components[0].added());
        let pi = all.get("x1").unwrap();
        assert!(pi.added() && !pi.hidden && pi.n.is_none());
    }
}
