//! Achievements (P6.03 to P6.05): what the club won, with its pictures, its team, its project
//! and its files. The database decides who sees one and who writes them.

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::audience::AudienceRule;
use crate::auth::Session;
use crate::media::Tile;
use crate::session_content::{Attached, Limits};
use crate::text::{Block, ready};

/// A picture or a video it shows: one of Media (`item`), or one sent for it (`file`).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shot {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// Who took it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub by: Option<String>,
    /// The name of its album.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
}

impl Shot {
    pub fn is_video(&self) -> bool {
        self.kind == "video"
    }

    /// What its small and large copies are asked for by: Media's id, or `file:<id>`.
    pub fn key(&self) -> String {
        match (&self.item, &self.file) {
            (Some(i), _) => i.clone(),
            (None, Some(f)) => file_key(f),
            _ => String::new(),
        }
    }

    fn entry(&self) -> Value {
        let mut v = match &self.item {
            Some(i) => json!({ "item": i }),
            None => json!({ "file": self.file }),
        };
        if let Some(c) = self.caption.as_deref().filter(|c| !c.trim().is_empty()) {
            v["caption"] = c.trim().into();
        }
        v
    }
}

/// How a file sent for an achievement is asked for, beside Media's pictures.
pub fn file_key(file: &str) -> String {
    format!("file:{file}")
}

/// The kinds of a member's project that have their words in each language.
pub const WORK_KINDS: [&str; 4] = ["bachelor", "master", "club", "personal"];

/// The media team's own artwork: in place of the cover and the title.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Poster {
    pub file: String,
    pub name: String,
    pub mime: String,
    pub size: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Row {
    pub id: String,
    pub event: String,
    pub result: Option<String>,
    /// `2026-11-20`.
    pub day: Option<String>,
    pub cover: Option<Shot>,
    pub poster: Option<Poster>,
    /// Not published yet; only whoever writes them gets it.
    pub draft: bool,
    pub project: Option<String>,
    pub names: Vec<String>,
    /// A member's project (P6.20) and its kind: one of [`WORK_KINDS`], their own words, or
    /// nothing said. None: a result.
    pub work: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    /// The reader writes them.
    pub edits: bool,
    /// How big a picture or a video its editor sends can be.
    pub limits: Limits,
    pub results: Vec<Row>,
    /// The members' projects, in their order; a hidden one is a `draft`.
    pub works: Vec<Row>,
}

/// Somebody of the team: an account, or a name from another university.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mate {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<String>,
}

/// What was added to it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Part {
    Text {
        #[serde(default)]
        title: String,
        #[serde(default)]
        body: Vec<Block>,
    },
    Fact {
        #[serde(default)]
        label: String,
        #[serde(default)]
        value: String,
    },
    /// Written by a newer app: kept out of what is drawn.
    #[serde(other)]
    Unknown,
}

/// "1st in 2026": another result in the same competition.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Other {
    pub id: String,
    pub result: String,
    pub year: i32,
}

/// The ticket that asks the Media team for pictures, still open.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Asked {
    pub task: String,
    pub on: String,
    pub mine: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Page {
    #[serde(flatten)]
    pub row: Row,
    pub edits: bool,
    pub location: Option<String>,
    pub strong: Option<String>,
    pub about: Option<String>,
    pub repository: Option<String>,
    pub covers: Vec<Shot>,
    pub moments: Vec<Shot>,
    pub files: Vec<Attached>,
    pub parts: Vec<Part>,
    pub team: Vec<Mate>,
    pub others: Vec<Other>,
    /// Only for whoever writes them.
    pub audience: Option<AudienceRule>,
    pub asked: Option<Asked>,
}

/// What its editor chooses from: the pictures of Media members see.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Choices {
    /// The latest first.
    pub albums: Vec<Album>,
    pub items: Vec<Tile>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Album {
    pub id: String,
    pub name: String,
}

/// What `save_achievement` takes. The id of a new one is made on the device.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Draft {
    pub id: String,
    pub event: String,
    pub result: String,
    pub day: String,
    pub location: String,
    pub strong: String,
    pub about: String,
    pub poster: Option<String>,
    pub project: String,
    pub repository: String,
    pub files: Vec<Attached>,
    pub parts: Vec<Part>,
    pub audience: AudienceRule,
    pub covers: Vec<Shot>,
    pub moments: Vec<Shot>,
    pub team: Vec<Mate>,
    /// A member's project: its kind.
    pub work: Option<String>,
}

impl Draft {
    fn entry(&self, publish: bool) -> Value {
        let parts: Vec<Value> = self
            .parts
            .iter()
            .filter_map(|p| match p {
                Part::Text { title, body } => {
                    let body = ready(body.clone());
                    (!body.is_empty())
                        .then(|| json!({ "kind": "text", "title": title.trim(), "body": body }))
                }
                Part::Fact { label, value } => (!label.trim().is_empty()
                    && !value.trim().is_empty())
                .then(|| json!({ "kind": "fact", "label": label.trim(), "value": value.trim() })),
                Part::Unknown => None,
            })
            .collect();
        let team: Vec<Value> = self
            .team
            .iter()
            .map(|m| {
                let mut v = match &m.id {
                    Some(id) => json!({ "person": id }),
                    None => json!({ "name": m.name }),
                };
                if let Some(p) = m.part.as_deref().filter(|p| !p.trim().is_empty()) {
                    v["part"] = p.trim().into();
                }
                v
            })
            .collect();
        let shots = |v: &[Shot]| v.iter().map(Shot::entry).collect::<Vec<_>>();
        let mut entry = json!({
            "id": self.id, "event": self.event, "result": self.result, "day": self.day,
            "location": self.location, "strong": self.strong, "about": self.about,
            "poster": self.poster, "project": self.project, "repository": self.repository,
            "files": self.files, "parts": parts, "audience": self.audience, "publish": publish,
            "covers": shots(&self.covers), "moments": shots(&self.moments), "team": team,
        });
        if let Some(w) = &self.work {
            entry["work"] = w.trim().into();
        }
        entry
    }
}

impl Supa {
    pub async fn achievements_home(&self, session: Option<&Session>) -> Result<Home, ErrorCode> {
        let v = self.rpc_as(session, "achievements_home", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// W-404: gone, or not theirs to see.
    pub async fn achievement_page(
        &self,
        session: Option<&Session>,
        id: &str,
    ) -> Result<Page, ErrorCode> {
        let of = json!({ "achievement": id });
        let v = self.rpc_as(session, "achievement_page", of).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn save_achievement(
        &self,
        session: &Session,
        draft: &Draft,
        publish: bool,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "entry": draft.entry(publish) });
        self.rpc(session, "save_achievement", of).await.map(|_| ())
    }

    pub async fn show_member_work(
        &self,
        session: &Session,
        id: &str,
        shown: bool,
    ) -> Result<(), ErrorCode> {
        let of = json!({ "work": id, "shown": shown });
        self.rpc(session, "show_member_work", of).await.map(|_| ())
    }

    pub async fn order_member_works(
        &self,
        session: &Session,
        ids: &[String],
    ) -> Result<(), ErrorCode> {
        let of = json!({ "works": ids });
        self.rpc(session, "order_member_works", of)
            .await
            .map(|_| ())
    }

    pub async fn achievement_media_choices(&self, session: &Session) -> Result<Choices, ErrorCode> {
        let name = "achievement_media_choices";
        let v = self.rpc(session, name, json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// A ticket to the Media team. `due`: `2026-12-12`, or nothing.
    pub async fn ask_achievement_pictures(
        &self,
        session: &Session,
        (id, event): (&str, &str),
        title: &str,
        what: &str,
        due: Option<&str>,
    ) -> Result<(), ErrorCode> {
        let of =
            json!({ "achievement": id, "event": event, "title": title, "what": what, "due": due });
        self.rpc(session, "ask_achievement_pictures", of)
            .await
            .map(|_| ())
    }

    /// Its own files go to the Drive's trash first; Media's pictures stay in their albums.
    pub async fn delete_achievement(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.with_files(
            session,
            json!({ "purpose": "achievement_delete", "task": id }),
        )
        .await
    }

    /// What a [`Shot::key`] or a poster's [`file_key`] shows, for a visitor too.
    pub async fn achievement_picture(
        &self,
        session: Option<&Session>,
        key: &str,
        large: bool,
    ) -> Result<Vec<u8>, ErrorCode> {
        let url = match key.strip_prefix("file:") {
            Some(f) => format!(
                "{}/api/photo?achievement_file={f}&size=large",
                crate::drive::server_url().trim_end_matches('/')
            ),
            None if large => format!("{}&size=large", crate::drive::media_url(key)),
            None => crate::drive::media_url(key),
        };
        self.media_bytes(session, url).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_read_and_what_is_empty_is_not_sent() {
        let p: Page = serde_json::from_value(json!({
            "id": "a", "event": "Roboko 2026", "result": "1st place", "day": "2026-11-20",
            "covers": [{ "item": "m", "kind": "picture" }, { "file": "f", "kind": "video", "seconds": 48 }],
            "parts": [{ "kind": "fact", "label": "Prize", "value": "A kit" }, { "kind": "later" }],
            "team": [{ "name": "Sara", "part": "Code" }]
        }))
        .unwrap();
        assert_eq!(p.covers[1].key(), "file:f");
        assert!(p.covers[1].is_video() && !p.row.draft);
        assert_eq!(p.parts[1], Part::Unknown);
        let again: Page = serde_json::from_value(serde_json::to_value(&p).unwrap()).unwrap();
        assert_eq!(again, p);
        let d = Draft {
            id: "a".into(),
            event: "Roboko".into(),
            parts: vec![Part::Fact {
                label: "Prize".into(),
                value: " ".into(),
            }],
            team: vec![Mate {
                name: "Sara".into(),
                ..Mate::default()
            }],
            covers: p.covers,
            ..Draft::default()
        };
        let v = d.entry(true);
        assert!(v.get("work").is_none());
        assert_eq!(v["parts"], json!([]));
        assert_eq!(v["team"], json!([{ "name": "Sara" }]));
        assert_eq!(v["covers"], json!([{ "item": "m" }, { "file": "f" }]));
    }
}
