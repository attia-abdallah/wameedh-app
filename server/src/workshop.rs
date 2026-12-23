//! Deleting a workshop (P1.12), a draft or a posted one: what the club Drive holds for it
//! (its cover and artwork, the files applicants sent) goes to the Drive's trash first, then
//! the database deletes it. Its pictures stay in Media.

use serde::Deserialize;
use serde_json::{Value, json};

use crate::drive::Drive;
use crate::photo::is_uuid;
use crate::{BAD_REQUEST, Fail, NOT_ALLOWED, REFUSED, SERVER, Service};

#[derive(Deserialize)]
pub struct Delete {
    pub workshop: String,
}

#[derive(Deserialize)]
struct Of {
    file: String,
    #[serde(default)]
    thumb: Option<String>,
}

pub async fn delete(
    client: &reqwest::Client,
    db: &Service,
    person: &str,
    d: &Delete,
) -> Result<Value, Fail> {
    if !is_uuid(&d.workshop) {
        return Err(BAD_REQUEST);
    }
    let ask = async |gone: bool| {
        let v = db
            .json(
                db.request(reqwest::Method::POST, "rpc/workshop_delete")
                    .json(&json!({ "viewer": person, "workshop": d.workshop, "gone": gone })),
            )
            .await?;
        if v.is_null() {
            return Err(NOT_ALLOWED);
        }
        Ok(v)
    };
    let files: Vec<Of> = serde_json::from_value(ask(false).await?).map_err(|_| SERVER)?;
    if !files.is_empty() {
        let drive = Drive::connect(client).await?;
        for some in files.chunks(10) {
            let sent = futures_util::future::join_all(some.iter().map(|f| async {
                let ok = drive.trash(&f.file).await;
                if let Some(t) = f.thumb.as_ref().filter(|_| ok) {
                    drive.trash(t).await;
                }
                ok
            }))
            .await;
            // What applicants sent isn't left behind on the Drive: it stays, to try again.
            if sent.contains(&false) {
                return Err(REFUSED);
            }
        }
    }
    ask(true).await?;
    Ok(json!({ "deleted": true }))
}
