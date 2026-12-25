//! Logistics: the inventory (P9.01), what is in the cabinet, what is lent and who has it; an
//! item's history and writing off (P9.02), adding and editing one (P9.03), the categories (P9.08).
//! Lending and what was lent are in `loans`.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::contacts::PartKind;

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
    /// Its page (P9.07); a copy kept before there was one doesn't have it.
    #[serde(default)]
    pub borrower: String,
    /// The person's, or the team's.
    pub name: String,
    pub n: u32,
    /// "Hack It 2027", as it was typed.
    #[serde(default)]
    pub purpose: Option<String>,
    /// "2026-12-07".
    pub since: String,
}

/// A row of the item's own (R78): "Datasheet", "ww1.microchip.com/…".
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Field {
    pub name: String,
    #[serde(default)]
    pub value: String,
    #[serde(default)]
    pub kind: PartKind,
    /// What could be chosen, for a choice.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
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
    #[serde(default)]
    pub fields: Vec<Field>,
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

    pub fn item(&self, id: &str) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    /// How many kinds of item are in this category.
    pub fn count_in(&self, category: &str) -> u32 {
        let has = |i: &&Item| i.category.as_deref() == Some(category);
        self.items.iter().filter(has).count() as u32
    }

    /// "MCU-005": the number after the category's last one, as the database gives it (R114).
    pub fn next_code(&self, category: Option<&str>) -> String {
        let letters = category
            .and_then(|id| self.categories.iter().find(|c| c.id == id))
            .map_or("ITM", |c| c.code.as_str());
        let last = self
            .items
            .iter()
            .filter_map(|i| {
                let code = i.code.to_uppercase();
                let n = code.strip_prefix(letters)?.strip_prefix('-')?;
                (n.len() <= 8 && n.bytes().all(|b| b.is_ascii_digit()))
                    .then(|| n.parse::<u32>().ok())?
            })
            .max()
            .unwrap_or(0);
        format!("{letters}-{:03}", last + 1)
    }
}

/// What happened to an item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Happened {
    Added,
    Counted,
    WrittenOff,
    Lent,
    Back,
    Pardoned,
    /// Fewer came back than was marked: these are still out.
    Corrected,
    /// What a file added was taken back (P9.10).
    Undone,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Event {
    pub kind: Happened,
    pub n: u32,
    /// How many there were before counting again.
    #[serde(default)]
    pub was: Option<u32>,
    /// Who borrowed it, or gave it back.
    #[serde(default)]
    pub who: Option<String>,
    /// Why it was written off, what it was lent for, how it came back.
    #[serde(default)]
    pub note: Option<String>,
    /// Who in logistics did it.
    #[serde(default)]
    pub by: Option<String>,
    /// The file it came from (P9.10).
    #[serde(default)]
    pub file: Option<String>,
    /// Of a correction: the day of the take back it corrects.
    #[serde(default)]
    pub of: Option<String>,
    /// "2026-12-12".
    pub on: String,
}

/// What P9.03's form sends.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ItemDraft {
    /// None for a new one.
    pub id: Option<String>,
    pub name: String,
    pub category: Option<String>,
    /// None: the category's next one, or the one it has.
    pub code: Option<String>,
    /// None: as many as there are.
    pub total: Option<u32>,
    pub description: String,
    pub fields: Vec<Field>,
}

/// Why it wasn't saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotSaved {
    /// Another one has this name.
    Name(Taken),
    /// Another one has this code.
    Code(Taken),
    /// Fewer than are lent.
    Lent(u32),
    Error(ErrorCode),
}

impl From<ErrorCode> for NotSaved {
    fn from(code: ErrorCode) -> Self {
        NotSaved::Error(code)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Taken {
    pub id: String,
    pub name: String,
    pub code: String,
}

/// The id it has now, or whose name or code stood in the way.
fn saved(v: serde_json::Value) -> Result<String, NotSaved> {
    let taken = || serde_json::from_value::<Taken>(v.clone()).map_err(|_| ErrorCode::D500);
    match (v["taken"].as_str(), v["lent"].as_u64()) {
        (Some("name"), _) => Err(NotSaved::Name(taken()?)),
        (Some(_), _) => Err(NotSaved::Code(taken()?)),
        (None, Some(n)) => Err(NotSaved::Lent(n as u32)),
        _ => Ok(v["id"].as_str().ok_or(ErrorCode::D500)?.to_string()),
    }
}

impl Supa {
    /// P9.01. Errors: A-403 without the inventory power.
    pub async fn logistics_inventory(&self, session: &Session) -> Result<Inventory, ErrorCode> {
        let v = self.rpc(session, "logistics_inventory", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Everything that happened to an item, the latest first (P9.02).
    pub async fn item_history(
        &self,
        session: &Session,
        item: &str,
    ) -> Result<Vec<Event>, ErrorCode> {
        let v = self
            .rpc(session, "item_history", json!({ "item": item }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Adds an item or changes one; answers its id (P9.03).
    pub async fn save_item(&self, session: &Session, d: &ItemDraft) -> Result<String, NotSaved> {
        let v = self
            .rpc(
                session,
                "item_save",
                json!({ "item": d.id, "name": d.name, "category": d.category, "code": d.code,
                    "total": d.total, "description": d.description, "fields": d.fields }),
            )
            .await?;
        saved(v)
    }

    /// The code is `item`'s already: the count goes there (R131).
    pub async fn add_to_item(
        &self,
        session: &Session,
        item: &str,
        d: &ItemDraft,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "item_add_to",
            json!({ "item": item, "n": d.total.unwrap_or(0), "description": d.description, "fields": d.fields }),
        )
        .await
        .map(|_| ())
    }

    pub async fn write_off_item(
        &self,
        session: &Session,
        item: &str,
        n: u32,
        reason: &str,
    ) -> Result<(), ErrorCode> {
        let body = json!({ "item": item, "n": n, "reason": reason });
        self.rpc(session, "item_write_off", body).await.map(|_| ())
    }

    /// Out of the inventory; its history stays.
    pub async fn remove_item(&self, session: &Session, item: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "item_remove", json!({ "item": item }))
            .await
            .map(|_| ())
    }

    /// Adds a category (`id` none) or renames one; answers its id (P9.08).
    pub async fn save_item_category(
        &self,
        session: &Session,
        id: Option<&str>,
        name: &str,
        code: &str,
    ) -> Result<String, NotSaved> {
        let body = json!({ "category": id, "name": name, "code": code });
        saved(self.rpc(session, "item_category_save", body).await?)
    }

    pub async fn merge_item_category(
        &self,
        session: &Session,
        id: &str,
        into: &str,
    ) -> Result<(), ErrorCode> {
        let body = json!({ "category": id, "into_category": into });
        self.rpc(session, "item_category_merge", body)
            .await
            .map(|_| ())
    }

    pub async fn remove_item_category(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "item_category_remove", json!({ "category": id }))
            .await
            .map(|_| ())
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

    /// A one-time link to send an item's photo to; `item` none while it is being added.
    /// Errors: F-413, F-415, A-403, F-502.
    pub async fn item_photo_link(
        &self,
        session: &Session,
        item: Option<&str>,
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
    /// copy this device made, when it could; `item` is for a photo sent before its item was there.
    pub async fn finish_item_photo(
        &self,
        session: &Session,
        drive_id: &str,
        thumb: Option<&str>,
        item: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "item_photo", "drive_id": drive_id, "thumb": thumb, "item": item }),
        )
        .await
        .map(|_| ())
    }

    /// The item it was sent for wasn't added: off the Drive.
    pub async fn leave_item_photo(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "item_photo_leave", "drive_id": drive_id }),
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
    fn the_next_code_follows_the_last_one() {
        let item = |code: &str| Item {
            code: code.into(),
            ..Default::default()
        };
        let inv = Inventory {
            categories: vec![Category {
                id: "c".into(),
                code: "MCU".into(),
                name: "Microcontrollers".into(),
            }],
            items: [
                "MCU-001", "mcu-004", "MCUX-9", "MCU-A7", "ITM-1200", "BOX 7",
            ]
            .map(item)
            .into(),
            ..Default::default()
        };
        assert_eq!(inv.next_code(Some("c")), "MCU-005");
        assert_eq!(inv.next_code(None), "ITM-1201");
        assert_eq!(Inventory::default().next_code(None), "ITM-001");
    }

    #[test]
    fn says_whose_name_or_code_it_is() {
        let v = |t: &str| json!({ "taken": t, "id": "i", "name": "ESP32", "code": "MCU-002" });
        let t = Taken {
            id: "i".into(),
            name: "ESP32".into(),
            code: "MCU-002".into(),
        };
        assert_eq!(saved(v("name")), Err(NotSaved::Name(t.clone())));
        assert_eq!(saved(v("code")), Err(NotSaved::Code(t)));
        assert_eq!(saved(json!({ "lent": 3 })), Err(NotSaved::Lent(3)));
        assert_eq!(saved(json!({ "id": "i" })), Ok("i".into()));
        assert_eq!(saved(json!(null)), Err(NotSaved::Error(ErrorCode::D500)));
    }

    #[test]
    fn reads_the_history() {
        let l: Vec<Event> = serde_json::from_value(json!([
            { "kind": "written_off", "n": 1, "note": "Burnt", "by": "Ayoub Bensalem", "on": "2026-12-12" },
            { "kind": "counted", "n": 15, "was": 14, "on": "2026-12-01" }
        ]))
        .unwrap();
        assert_eq!(l[0].kind, Happened::WrittenOff);
        assert_eq!((l[1].was, l[1].by.as_deref()), (Some(14), None));
    }

    #[test]
    fn a_photo_has_its_own_address() {
        let url = crate::drive::item_photo_url("i", "p");
        assert!(url.ends_with("/api/photo?item=i&v=p"));
    }
}
