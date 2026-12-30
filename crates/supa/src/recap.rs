//! P8.05, P8.06, P8.09, P8.11 The year recap: a person's own, making and sending a year's, its
//! templates, and one person's screens changed on top.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

/// One thing on a screen. `kind`: "text", "number", "pictures", "trace", "bulb", "moments".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layer {
    pub id: String,
    pub kind: String,
    /// One of the app's own sentences, until someone writes `text`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub say: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// "display", "title", "heading", "body", "caption".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    /// "ink", "copy", "muted", "light".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub colour: Option<String>,
    /// A number: which, and "number" or "stars".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stat: Option<String>,
    #[serde(rename = "as", skip_serializing_if = "Option::is_none")]
    pub shown: Option<String>,
    /// Pictures: "in" (they are on), "one", "took", "chosen", and how many.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub what: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub items: Option<Vec<String>>,
    /// "rise", "count", "stars", "fade", "pile", "none".
    #[serde(skip_serializing_if = "Option::is_none")]
    pub anim: Option<String>,
    /// "trace" (when the trace reaches it) or "after" (the layer before).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starts: Option<String>,
    /// Tenths of a second: 0, 2, 5, 10.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub delay: Option<u32>,
    /// Where it was moved, in hundredths of the screen: from its start edge, from its top, its
    /// width. None: under the layer before.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<[u32; 3]>,
}

/// `kind`: "opening", "year", "numbers", "stars", "pictures", "picture", "took", "light", "own".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Screen {
    pub id: String,
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// "plain", "trace" or "file".
    pub back: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    pub layers: Vec<Layer>,
}

/// A point of the year: "first", "certificate", "helped", "took" or "last".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Moment {
    pub kind: String,
    pub day: String,
    pub place: Option<String>,
    pub n: Option<u32>,
    pub room: Option<String>,
    /// Their first check-in ever, not only of the year.
    pub ever: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Facts {
    /// None that is zero: "evenings", "hours", "tasks"...
    pub numbers: BTreeMap<String, u32>,
    pub moments: Vec<Moment>,
    pub first: Option<String>,
    pub last: Option<String>,
    pub most: Option<String>,
}

/// A picture or video, as a recap shows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shot {
    pub id: String,
    pub kind: String,
    pub seconds: Option<u32>,
    pub album: String,
    pub day: String,
    /// The first names of who else is on it.
    pub with: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Back {
    pub name: String,
    pub video: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Recap {
    pub year: i32,
    pub person: String,
    pub name: String,
    /// Sent, but not shown yet; the day it comes, when one is set.
    pub waits: bool,
    pub on: Option<String>,
    /// Nothing this year: no recap.
    pub nothing: bool,
    pub screens: Vec<Screen>,
    pub facts: Facts,
    pub no_posts: bool,
    pub pictures: u32,
    pub videos: u32,
    #[serde(rename = "in")]
    pub inside: Vec<Shot>,
    pub took: Vec<Shot>,
    pub most_took: Option<String>,
    pub chosen: Vec<Shot>,
    pub files: BTreeMap<String, Back>,
    /// Changed for this person, and the day it was sent.
    pub edited: bool,
    pub posted: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Had {
    pub year: i32,
    pub since: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Template {
    pub id: String,
    /// None: everyone else.
    pub name: Option<String>,
    /// "batch", "title", "people" or "rest".
    pub who: String,
    pub batch: Option<i32>,
    pub title: Option<String>,
    pub title_name: Option<String>,
    pub title_builtin: Option<String>,
    pub picked: Vec<String>,
    pub people: u32,
    pub screens: Vec<Screen>,
    pub changed: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Batch {
    pub batch: i32,
    pub people: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Titled {
    pub id: String,
    pub name: String,
    pub builtin: Option<String>,
    pub people: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Someone {
    pub id: String,
    pub name: String,
    /// They did something this year.
    pub gets: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecapAdmin {
    pub may: bool,
    pub year: i32,
    pub now: i32,
    pub years: Vec<i32>,
    /// "draft", "preparing", "ready" or "sent".
    pub state: String,
    pub total: u32,
    pub done: u32,
    pub sent_to: Option<u32>,
    /// The last sending didn't go through.
    pub failed: bool,
    /// "2027-06-28T10:00", the club's clock.
    pub send_on: Option<String>,
    pub sent_at: Option<String>,
    /// Both or none: none is forever.
    pub from: Option<String>,
    pub until: Option<String>,
    pub people: u32,
    pub templates: Vec<Template>,
    pub batches: Vec<Batch>,
    pub titles: Vec<Titled>,
    pub folk: Vec<Someone>,
}

/// How far making them is.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Making {
    pub state: String,
    pub done: u32,
    pub total: u32,
}

/// A new template: who gets it, and the one it starts from.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewTemplate {
    pub year: i32,
    pub name: String,
    pub who: String,
    pub batch: Option<i32>,
    pub title: Option<String>,
    pub people: Vec<String>,
    pub from: Option<String>,
}

fn read<T: serde::de::DeserializeOwned>(v: serde_json::Value) -> Result<T, ErrorCode> {
    serde_json::from_value(v).map_err(|_| ErrorCode::D500)
}

impl Supa {
    pub async fn my_recaps(&self, session: &Session) -> Result<Vec<Had>, ErrorCode> {
        read(self.rpc(session, "my_recaps", json!({})).await?)
    }

    pub async fn my_recap(&self, session: &Session, year: i32) -> Result<Recap, ErrorCode> {
        read(self.rpc(session, "my_recap", json!({ "y": year })).await?)
    }

    /// None: this club year.
    pub async fn recap_admin(
        &self,
        session: &Session,
        year: Option<i32>,
    ) -> Result<RecapAdmin, ErrorCode> {
        read(
            self.rpc(session, "recap_admin", json!({ "y": year }))
                .await?,
        )
    }

    pub async fn recap_year_save(
        &self,
        session: &Session,
        year: i32,
        send_on: Option<&str>,
        days: Option<(&str, &str)>,
    ) -> Result<(), ErrorCode> {
        let asked = json!({ "year": year, "send_on": send_on,
            "from": days.map(|d| d.0), "until": days.map(|d| d.1) });
        self.rpc(session, "recap_year_save", json!({ "asked": asked }))
            .await
            .map(|_| ())
    }

    /// Its id.
    pub async fn recap_template_add(
        &self,
        session: &Session,
        t: &NewTemplate,
    ) -> Result<String, ErrorCode> {
        let template = json!({ "year": t.year, "name": t.name, "who": t.who, "batch": t.batch,
            "title": t.title, "people": t.people, "from": t.from });
        read(
            self.rpc(
                session,
                "recap_template_save",
                json!({ "template": template }),
            )
            .await?,
        )
    }

    pub async fn recap_template_save(
        &self,
        session: &Session,
        id: &str,
        screens: &[Screen],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "recap_template_save",
            json!({ "template": { "id": id, "screens": screens } }),
        )
        .await
        .map(|_| ())
    }

    pub async fn recap_templates_order(
        &self,
        session: &Session,
        year: i32,
        ids: &[String],
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "recap_templates_order",
            json!({ "y": year, "ids": ids }),
        )
        .await
        .map(|_| ())
    }

    pub async fn recap_template_delete(
        &self,
        session: &Session,
        id: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(session, "recap_template_delete", json!({ "template": id }))
            .await
            .map(|_| ())
    }

    /// Starts making them, or goes on: asked again until the state is "ready".
    pub async fn recap_prepare(&self, session: &Session, year: i32) -> Result<Making, ErrorCode> {
        read(
            self.rpc(session, "recap_prepare", json!({ "y": year }))
                .await?,
        )
    }

    pub async fn recap_again(&self, session: &Session, year: i32) -> Result<(), ErrorCode> {
        self.rpc(session, "recap_again", json!({ "y": year }))
            .await
            .map(|_| ())
    }

    /// To how many people.
    pub async fn recap_send(&self, session: &Session, year: i32) -> Result<u32, ErrorCode> {
        read(
            self.rpc(session, "recap_send", json!({ "y": year }))
                .await?,
        )
    }

    /// One person's, as they see it.
    pub async fn recap_of(
        &self,
        session: &Session,
        person: &str,
        year: i32,
        template: Option<&str>,
    ) -> Result<Recap, ErrorCode> {
        read(
            self.rpc(
                session,
                "recap_of",
                json!({ "person": person, "y": year, "template": template }),
            )
            .await?,
        )
    }

    /// None: back to their template.
    pub async fn recap_edit(
        &self,
        session: &Session,
        person: &str,
        year: i32,
        screens: Option<&[Screen]>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "recap_edit",
            json!({ "person": person, "y": year, "screens": screens }),
        )
        .await
        .map(|_| ())
    }

    /// A one-time link to send a background to. Errors: F-413, F-415, A-403, F-502.
    pub async fn recap_back_link(
        &self,
        session: &Session,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "recap_back", "mime": mime, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once sent: its id, for the screen.
    pub async fn finish_recap_back(
        &self,
        session: &Session,
        drive_id: &str,
        name: &str,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/complete",
                json!({ "purpose": "recap_back", "drive_id": drive_id, "name": name }),
            )
            .await?;
        v["picture"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Backgrounds no recap has any more go to the Drive's trash.
    pub async fn tidy_recap_backs(&self, session: &Session) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "recap_backs_tidy" }),
        )
        .await
        .map(|_| ())
    }

    /// A background as bytes, through the server.
    pub async fn recap_back(&self, session: &Session, file: &str) -> Result<Vec<u8>, ErrorCode> {
        self.media_bytes(session, crate::drive::recap_back_url(file))
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_screen_is_sent_with_only_what_it_has() {
        let s = Screen {
            id: "a".into(),
            kind: "own".into(),
            back: "plain".into(),
            layers: vec![Layer {
                id: "b".into(),
                kind: "number".into(),
                stat: Some("stars".into()),
                shown: Some("stars".into()),
                ..Default::default()
            }],
            ..Default::default()
        };
        let v = serde_json::to_value(&s).unwrap();
        assert_eq!(
            v,
            json!({ "id": "a", "kind": "own", "back": "plain", "layers": [
                { "id": "b", "kind": "number", "stat": "stars", "as": "stars" }] })
        );
        assert_eq!(serde_json::from_value::<Screen>(v).unwrap(), s);
    }
}
