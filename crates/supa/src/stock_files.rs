//! A sheet added to the inventory (P9.10): sent once it is checked on the device, looked at
//! again, taken back.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// What a sheet adds to one item: `item` when it is in the inventory, else what it is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct StockRow {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    pub code: String,
    pub name: String,
    /// Its category's letters.
    pub category: Option<String>,
    pub n: u32,
    pub description: String,
}

/// A category the sheet makes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct NewCategory {
    pub code: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Added {
    /// Each row's item, in the order of the rows.
    Items(Vec<String>),
    /// The inventory isn't what the check saw any more: nothing was added.
    Changed,
}

/// What a sheet added.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct StockFile {
    pub id: String,
    /// "stock-2026.xlsx".
    pub name: String,
    /// The new categories' names.
    pub categories: Vec<String>,
    /// The rows with a problem.
    pub left_out: u32,
    /// New items, and items that were there.
    pub made: u32,
    pub added_to: u32,
    pub undone: bool,
}

/// What of a file isn't in the cabinet any more, so it can't be taken back.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Missing {
    pub missing: Vec<MissingItem>,
    /// All of it is only lent: once it is back, the file can be undone.
    pub lent: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct MissingItem {
    pub name: String,
    pub n: u32,
}

impl Supa {
    /// Adds a checked sheet, all of it or nothing. `file` is its id, made here: asked twice,
    /// it is added once.
    pub async fn add_stock_file(
        &self,
        session: &Session,
        file: &str,
        name: &str,
        rows: &[StockRow],
        categories: &[NewCategory],
        left_out: u32,
    ) -> Result<Added, ErrorCode> {
        let v = self
            .rpc(
                session,
                "stock_file_add",
                json!({ "file": file, "name": name, "rows": rows, "categories": categories, "left_out": left_out }),
            )
            .await?;
        if v["changed"] == true {
            return Ok(Added::Changed);
        }
        serde_json::from_value(v["items"].clone())
            .map(Added::Items)
            .map_err(|_| ErrorCode::D500)
    }

    pub async fn stock_file(&self, session: &Session, file: &str) -> Result<StockFile, ErrorCode> {
        let v = self
            .rpc(session, "stock_file", json!({ "file": file }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Takes back what it added; answers what stands in the way, with nothing taken back.
    pub async fn undo_stock_file(
        &self,
        session: &Session,
        file: &str,
    ) -> Result<Option<Missing>, ErrorCode> {
        let v = self
            .rpc(session, "stock_file_undo", json!({ "file": file }))
            .await?;
        if v["missing"].is_null() {
            return Ok(None);
        }
        serde_json::from_value(v)
            .map(Some)
            .map_err(|_| ErrorCode::D500)
    }

    /// The photo a sheet gives as a link: the server brings it. Errors: F-404, F-413, F-415.
    pub async fn item_photo_from_link(
        &self,
        session: &Session,
        item: &str,
        url: &str,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "item_photo_link", "item": item, "url": url }),
        )
        .await
        .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_says_what_the_database_reads() {
        let row = StockRow {
            code: "SEN-005".into(),
            name: "Soil moisture sensor".into(),
            category: Some("SEN".into()),
            n: 10,
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&row).unwrap(),
            json!({ "code": "SEN-005", "name": "Soil moisture sensor", "category": "SEN", "n": 10, "description": "" })
        );
        let m: Missing = serde_json::from_value(
            json!({ "missing": [{ "name": "Flame sensor", "n": 1 }], "lent": true }),
        )
        .unwrap();
        assert!(m.lent && m.missing[0].n == 1);
    }
}
