//! Logistics: the inventory (P9.01), what is in the cabinet, what is lent and who has it.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// "SEN", "Sensors": the letters start its items' codes (R114).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Category {
    pub id: String,
    pub code: String,
    pub name: String,
}

/// Someone who has some of an item now.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Holder {
    pub loan: String,
    /// The person's, or the team's.
    pub name: String,
    pub n: u32,
    /// "Hack It 2027", as it was typed.
    #[serde(default)]
    pub purpose: Option<String>,
    /// "2026-12-07".
    pub since: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Item {
    pub id: String,
    /// "MCU-001".
    pub code: String,
    pub name: String,
    /// Its category's id.
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    /// Everything the club has of it, lent or not.
    pub total: u32,
    pub lent: u32,
    /// Its photo's id: a new photo has a new one.
    #[serde(default)]
    pub photo: Option<String>,
    /// "MCU-001.jpg".
    #[serde(default)]
    pub photo_name: Option<String>,
    #[serde(default)]
    pub who: Vec<Holder>,
}

impl Item {
    pub fn in_cabinet(&self) -> u32 {
        self.total.saturating_sub(self.lent)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Inventory {
    /// The inventory power's edit part.
    pub edits: bool,
    /// How many loans still have something out.
    pub out: u32,
    pub categories: Vec<Category>,
    /// In the order of their codes.
    pub items: Vec<Item>,
}

impl Inventory {
    pub fn category_of(&self, item: &Item) -> Option<&Category> {
        let id = item.category.as_deref()?;
        self.categories.iter().find(|c| c.id == id)
    }
}

impl Supa {
    /// P9.01. Errors: A-403 without the inventory power.
    pub async fn logistics_inventory(&self, session: &Session) -> Result<Inventory, ErrorCode> {
        let v = self.rpc(session, "logistics_inventory", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// An item's photo, the small copy.
    pub async fn item_photo(
        &self,
        session: &Session,
        item: &str,
        photo: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        self.media_bytes(session, crate::drive::item_photo_url(item, photo))
            .await
    }

    /// The photo as it was sent, to keep.
    pub async fn item_photo_original(
        &self,
        session: &Session,
        item: &str,
        photo: &str,
    ) -> Result<Vec<u8>, ErrorCode> {
        let url = crate::drive::item_photo_url(item, photo);
        self.media_bytes(session, format!("{url}&size=original"))
            .await
    }

    /// A one-time link to send an item's photo to. Errors: F-413, F-415, A-403, F-502.
    pub async fn item_photo_link(
        &self,
        session: &Session,
        item: &str,
        name: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "item_photo", "item": item, "name": name, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once sent: the server records it, in place of the one before. `thumb` is the small
    /// copy this device made, when it could.
    pub async fn finish_item_photo(
        &self,
        session: &Session,
        drive_id: &str,
        thumb: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "item_photo", "drive_id": drive_id, "thumb": thumb }),
        )
        .await
        .map(|_| ())
    }

    pub async fn remove_item_photo(&self, session: &Session, item: &str) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "item_photo_remove", "item": item }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_inventory_the_database_answers() {
        let inv: Inventory = serde_json::from_value(json!({
            "edits": true, "out": 2,
            "categories": [{ "id": "c", "code": "MCU", "name": "Microcontrollers" }],
            "items": [
                { "id": "a", "code": "MCU-001", "name": "Arduino Uno", "category": "c", "total": 15, "lent": 3,
                  "photo": "p", "photo_name": "MCU-001.jpg",
                  "who": [{ "loan": "l", "name": "Team Volt", "n": 2, "purpose": "Hack It 2027", "since": "2026-12-07" }] },
                { "id": "b", "code": "X-1", "name": "Tape", "total": 1, "lent": 0 }
            ]
        }))
        .unwrap();
        assert_eq!(inv.items[0].in_cabinet(), 12);
        assert_eq!(
            inv.category_of(&inv.items[0]).map(|c| c.name.as_str()),
            Some("Microcontrollers")
        );
        assert!(inv.items[1].who.is_empty() && inv.category_of(&inv.items[1]).is_none());
    }

    #[test]
    fn a_photo_has_its_own_address() {
        let url = crate::drive::item_photo_url("i", "p");
        assert!(url.ends_with("/api/photo?item=i&v=p"));
    }
}
