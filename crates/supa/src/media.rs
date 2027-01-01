//! Media and its albums (P5.01): the albums for the pictures power, and one album as this
//! person may see it. The files themselves come from the server functions, never a Drive link.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::people::FoundPerson;

/// One picture or video as a tile, with what the filter asks of it (P5.12).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct Tile {
    pub id: String,
    /// "picture" or "video".
    pub kind: String,
    /// A video's length, when known.
    #[serde(default)]
    pub seconds: Option<u32>,
    #[serde(default)]
    pub session: Option<String>,
    /// Its album, where pictures of several show together (P5.16).
    #[serde(default)]
    pub album: Option<String>,
    /// The file's, in bytes.
    #[serde(default)]
    pub size: Option<u64>,
    /// Who took it.
    #[serde(default)]
    pub by: Option<String>,
    /// These three only for the pictures power.
    #[serde(default)]
    pub rating: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub people: Vec<Tagged>,
}

/// P8.10: an album with the pictures and videos of it someone is tagged in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct MyAlbum {
    pub album: String,
    /// "workshop", "event", "competition", "trip" or "folder".
    pub kind: String,
    pub name: String,
    /// The session's number, when they are all from one.
    #[serde(default)]
    pub n: Option<u32>,
    /// The days of the first and the last of them.
    pub first: String,
    pub last: String,
    pub items: Vec<Tile>,
}

/// An album on Media: its line and its four newest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct AlbumCard {
    pub id: String,
    /// "workshop", "event", "competition", "trip" or "folder".
    pub kind: String,
    pub name: String,
    /// "2026-12-06"; the line shows its month.
    pub day: String,
    pub pictures: u32,
    pub videos: u32,
    /// How many sessions have pictures.
    pub sessions: u32,
    #[serde(default)]
    pub strip: Vec<Tile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct MediaHome {
    pub to_review: u32,
    pub hidden: u32,
    /// Names guests typed that wait (P5.09).
    #[serde(default)]
    pub tags: u32,
    /// Every folder by name, for All's filter and the count on Folders' row (P5.15).
    #[serde(default)]
    pub folders: Vec<FolderName>,
    pub albums: Vec<AlbumCard>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FolderName {
    pub id: String,
    pub name: String,
    /// The folder it is in; none for the outermost.
    #[serde(default)]
    pub parent: Option<String>,
}

/// P5.15 Folders: the outermost ones.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Folders {
    /// May make, change and delete them.
    pub edits: bool,
    pub folders: Vec<FolderCard>,
}

/// A folder as a card: what is straight in it, every picture under it, its three newest.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FolderCard {
    pub id: String,
    pub name: String,
    pub folders: u32,
    pub pictures: u32,
    pub videos: u32,
    #[serde(default)]
    pub strip: Vec<Tile>,
}

/// What a folder adds to its album.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Folder {
    pub folders: u32,
    /// Under it, deeper ones included.
    pub pictures: u32,
    pub videos: u32,
    /// From the outermost down to itself.
    #[serde(default)]
    pub path: Vec<Step>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub inside: Vec<FolderCard>,
    /// Its own people first, then those on its pictures.
    #[serde(default)]
    pub people: Vec<FolderPerson>,
}

/// Something with a name: a folder on the way down to another, a person picked.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Step {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct FolderPerson {
    pub id: String,
    pub name: String,
    /// Chosen for the folder itself, not only on one of its pictures.
    pub tagged: bool,
}

/// A folder to make (no `id`) or change.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FolderChange {
    pub id: Option<String>,
    /// Where a new one goes; none is outermost.
    pub parent: Option<String>,
    pub name: String,
    pub description: String,
    pub people: Vec<String>,
}

/// What a search can be about, besides people (P5.13).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
pub struct Places {
    pub albums: Vec<PlaceAlbum>,
    pub sessions: Vec<PlaceSession>,
    pub days: Vec<PlaceDay>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlaceAlbum {
    pub id: String,
    pub kind: String,
    pub name: String,
    pub day: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlaceSession {
    pub id: String,
    /// Its workshop's.
    pub name: String,
    pub n: u32,
    #[serde(default)]
    pub day: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct PlaceDay {
    pub day: String,
    pub pictures: u32,
    pub videos: u32,
}

/// A session of the album's workshop, with or without pictures.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct AlbumDay {
    pub id: String,
    pub n: u32,
    #[serde(default)]
    pub day: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Album {
    #[serde(flatten)]
    pub card: AlbumCard,
    /// The pictures power's edit part: Upload.
    pub edits: bool,
    /// Only for the pictures power: how many wait for a rating.
    #[serde(default)]
    pub to_review: Option<u32>,
    #[serde(default)]
    pub days: Vec<AlbumDay>,
    /// What it is as a folder, for the pictures power.
    #[serde(default)]
    pub folder: Option<Folder>,
    pub items: Vec<Tile>,
}

/// One picture or video in Review (P5.03), with its marks.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct ReviewItem {
    pub id: String,
    pub kind: String,
    #[serde(default)]
    pub seconds: Option<u32>,
    /// The file's name.
    pub name: String,
    #[serde(default)]
    pub by: Option<String>,
    /// When it was added.
    pub at: String,
    /// The file's, in bytes.
    #[serde(default)]
    pub size: Option<u64>,
    /// "A", "B", "C" or "F".
    #[serde(default)]
    pub rating: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    /// "album", "board", "media", "admin" or "people".
    #[serde(default)]
    pub shared_with: String,
    /// Who sees it when that is "people".
    #[serde(default)]
    pub seen_by: Vec<Step>,
    #[serde(default)]
    pub comment: Option<String>,
    /// Who is on it, for whoever runs Media.
    #[serde(default)]
    pub people: Vec<Tagged>,
}

/// Someone on a picture (P5.06).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Tagged {
    pub id: String,
    pub name: String,
    /// They don't want to appear in posts.
    #[serde(default)]
    pub no_posts: bool,
}

/// A name a guest typed, waiting for someone to say who it is (P5.09).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct GuestName {
    pub id: String,
    pub typed: String,
    pub item: String,
    pub kind: String,
    #[serde(default)]
    pub seconds: Option<u32>,
    pub album: String,
    pub day: String,
    /// The only person it fits.
    #[serde(default)]
    pub guess: Option<FoundPerson>,
}

/// The hidden pictures of one album, or of one of its sessions (P5.05).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct HiddenGroup {
    pub album: String,
    pub name: String,
    #[serde(default)]
    pub n: Option<u32>,
    pub items: Vec<Tile>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Review {
    pub album: String,
    pub name: String,
    pub kind: String,
    #[serde(default)]
    pub session: Option<String>,
    /// The session's number.
    #[serde(default)]
    pub n: Option<u32>,
    pub items: Vec<ReviewItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Comment {
    #[serde(default)]
    pub by: Option<String>,
    pub at: String,
    pub body: String,
}

/// A picture in an album's exported list (P5.10).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct ExportRow {
    pub id: String,
    pub kind: String,
    /// The file's name.
    pub name: String,
    pub size: u64,
    /// Its session's number.
    #[serde(default)]
    pub n: Option<u32>,
    #[serde(default)]
    pub rating: Option<String>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub people: Vec<Tagged>,
    #[serde(default)]
    pub by: Option<String>,
    /// The day it was added.
    pub day: String,
    #[serde(default)]
    pub comments: Vec<Comment>,
}

/// One picture or video on its own page (P5.04). Its marks and comments are sent only to
/// whoever runs Media.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct Picture {
    #[serde(flatten)]
    pub item: ReviewItem,
    pub album: String,
    pub album_kind: String,
    pub album_name: String,
    /// Its session's number and day.
    #[serde(default)]
    pub n: Option<u32>,
    #[serde(default)]
    pub day: Option<String>,
    pub runs: bool,
    pub edits: bool,
    #[serde(default)]
    pub comments: Vec<Comment>,
}

/// Where pictures can go (P5.02 step 1).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct UploadAlbum {
    /// The workshop's id, or the album's own.
    pub id: String,
    pub kind: String,
    pub name: String,
    #[serde(default)]
    pub day: Option<String>,
    #[serde(default)]
    pub sessions: Vec<AlbumDay>,
    /// A folder's: the way down to it, itself last.
    #[serde(default)]
    pub path: Vec<Step>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct TeamMember {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct UploadForm {
    pub albums: Vec<UploadAlbum>,
    /// The media team for the photographer list, the uploader first.
    #[serde(default)]
    pub team: Vec<TeamMember>,
    /// Photographers written by name before, the last used first.
    #[serde(default)]
    pub names: Vec<String>,
    /// In bytes; none is no limit.
    #[serde(default)]
    pub pictures_limit: Option<u64>,
    #[serde(default)]
    pub videos_limit: Option<u64>,
}

/// What step 1 answered, the same for every file of one upload.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UploadPlace {
    pub album: String,
    pub session: Option<String>,
    /// "album", "board", "media", "admin" or "people".
    pub shared_with: String,
    /// Their ids, when that is "people".
    pub seen_by: Vec<String>,
    pub photographer: Option<String>,
    pub photographer_name: Option<String>,
}

impl Supa {
    pub async fn media_home(&self, session: &Session) -> Result<MediaHome, ErrorCode> {
        let v = self.rpc(session, "media_home", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.15: the outermost folders.
    pub async fn media_folders(&self, session: &Session) -> Result<Folders, ErrorCode> {
        let v = self.rpc(session, "media_folders", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.15: makes or changes a folder; its id. D-409: the name is taken there.
    pub async fn save_folder(
        &self,
        session: &Session,
        folder: &FolderChange,
    ) -> Result<String, ErrorCode> {
        let body = json!({ "folder": folder.id, "parent": folder.parent, "name": folder.name,
            "description": folder.description, "people": folder.people });
        let v = self.rpc(session, "save_folder", body).await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// P5.15: deletes an empty folder.
    pub async fn delete_folder(&self, session: &Session, folder: &str) -> Result<(), ErrorCode> {
        let body = json!({ "folder": folder });
        self.rpc(session, "delete_folder", body).await.map(|_| ())
    }

    /// P5.16: every picture of the club this person sees, newest first.
    pub async fn media_all(&self, session: &Session) -> Result<Vec<Tile>, ErrorCode> {
        let v = self.rpc(session, "media_all", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P8.10: what this person is tagged in and may see, by album, newest first.
    pub async fn my_pictures(&self, session: &Session) -> Result<Vec<MyAlbum>, ErrorCode> {
        let v = self.rpc(session, "my_pictures", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// `album`: the album's id, or its workshop's.
    pub async fn media_album(&self, session: &Session, album: &str) -> Result<Album, ErrorCode> {
        let v = self
            .rpc(session, "media_album", json!({ "album": album }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.03: an album's pictures with their marks, or one session's. No album: the one with
    /// the newest picture still waiting; `None` when nothing waits.
    pub async fn media_review(
        &self,
        session: &Session,
        album: Option<&str>,
        of: Option<&str>,
    ) -> Result<Option<Review>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "media_review",
                json!({ "album": album, "session": of }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.06: this person is on this picture.
    pub async fn tag_person(
        &self,
        session: &Session,
        item: &str,
        person: &str,
    ) -> Result<(), ErrorCode> {
        let body = json!({ "item": item, "person": person });
        self.rpc(session, "tag_person", body).await.map(|_| ())
    }

    /// P5.06: a name a guest typed; the media team checks it.
    pub async fn tag_name(&self, item: &str, typed: &str) -> Result<(), ErrorCode> {
        let body = json!({ "item": item, "typed": typed });
        self.rpc_as(None, "tag_name", body).await.map(|_| ())
    }

    pub async fn untag_person(
        &self,
        session: &Session,
        item: &str,
        person: &str,
    ) -> Result<(), ErrorCode> {
        let body = json!({ "item": item, "person": person });
        self.rpc(session, "untag_person", body).await.map(|_| ())
    }

    /// P5.09: the names guests typed.
    pub async fn media_names(&self, session: &Session) -> Result<Vec<GuestName>, ErrorCode> {
        let v = self.rpc(session, "media_names", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.09: says who a name is, or drops it.
    pub async fn settle_name(
        &self,
        session: &Session,
        name: &str,
        person: Option<&str>,
    ) -> Result<(), ErrorCode> {
        let body = json!({ "name": name, "person": person });
        self.rpc(session, "settle_name", body).await.map(|_| ())
    }

    /// P5.05: the hidden pictures.
    pub async fn media_hidden(&self, session: &Session) -> Result<Vec<HiddenGroup>, ErrorCode> {
        let v = self.rpc(session, "media_hidden", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.13: the albums, sessions and days with pictures.
    pub async fn media_places(&self, session: &Session) -> Result<Places, ErrorCode> {
        let v = self.rpc(session, "media_places", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.13: the pictures of these terms, each a kind ("album", "session", "day", "person")
    /// and its id; all of them, or any.
    pub async fn media_search(
        &self,
        session: &Session,
        terms: &[(&str, String)],
        every: bool,
    ) -> Result<Vec<Tile>, ErrorCode> {
        let terms: Vec<_> = terms
            .iter()
            .map(|(kind, id)| json!({ "kind": kind, "id": id }))
            .collect();
        let args = json!({ "terms": terms, "every": every });
        let v = self.rpc(session, "media_search", args).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.04: one picture or video, as this person may see it.
    pub async fn media_item(&self, session: &Session, item: &str) -> Result<Picture, ErrorCode> {
        let v = self
            .rpc(session, "media_item", json!({ "item": item }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.04: an address for the original file, for a player or a download, which can't say
    /// who is asking. It works for this file only, for a few hours.
    pub async fn media_original<'a>(
        &self,
        session: impl Into<Option<&'a Session>>,
        item: &str,
    ) -> Result<String, ErrorCode> {
        #[derive(Deserialize)]
        struct Pass {
            pass: String,
        }
        let url = crate::drive::media_url(item);
        let bytes = self
            .media_bytes(session, format!("{url}&size=original"))
            .await?;
        let p: Pass = serde_json::from_slice(&bytes).map_err(|_| ErrorCode::D500)?;
        Ok(format!("{url}&pass={}", p.pass))
    }

    /// P5.10: what an album's list says of each of its pictures, hidden ones too.
    pub async fn media_export(
        &self,
        session: &Session,
        album: &str,
    ) -> Result<Vec<ExportRow>, ErrorCode> {
        let v = self
            .rpc(session, "media_export", json!({ "album": album }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// P5.10: the bytes `from..to` of a file, from its `media_original` address. Fewer than
    /// asked for is a failure.
    pub async fn media_part(&self, url: &str, from: u64, to: u64) -> Result<Vec<u8>, ErrorCode> {
        let res = self
            .http
            .get(format!("{url}&save=1"))
            .header("Range", format!("bytes={from}-{}", to - 1))
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        let bytes = res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec();
        if bytes.len() as u64 != to - from {
            return Err(ErrorCode::F500);
        }
        Ok(bytes)
    }

    /// P5.03: one change (`rating`, `hidden`, `shared_with`, `comment` or `say`) for these
    /// pictures.
    pub async fn media_mark(
        &self,
        session: &Session,
        items: &[String],
        change: &serde_json::Value,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "media_mark",
            json!({ "items": items, "change": change }),
        )
        .await?;
        Ok(())
    }

    /// P5.02 step 1: the albums this person adds to, who took them, and the limits.
    pub async fn media_upload_form(&self, session: &Session) -> Result<UploadForm, ErrorCode> {
        let v = self.rpc(session, "media_upload_form", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// A one-time link to send one file to. Errors: F-413, F-415, A-403, F-502.
    pub async fn media_link(
        &self,
        session: &Session,
        place: &UploadPlace,
        name: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "media", "album": place.album, "session": place.session,
                    "name": name, "mime": mime, "size": size }),
            )
            .await?;
        v["upload_url"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Once the file is sent: the server adds it to its album. `thumb` is its small copy, a
    /// JPEG in base64; without one the server makes it.
    pub async fn media_finish(
        &self,
        session: &Session,
        place: &UploadPlace,
        drive_id: &str,
        seconds: Option<u32>,
        thumb: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.call(
            session,
            "drive/complete",
            json!({ "purpose": "media", "drive_id": drive_id, "seconds": seconds, "thumb": thumb,
                "photographer": place.photographer, "photographer_name": place.photographer_name,
                "shared_with": place.shared_with, "seen_by": place.seen_by }),
        )
        .await?;
        Ok(())
    }

    /// P5.17: deletes pictures, their files to the club Drive's trash. Answers the ones that
    /// are gone, and why the others aren't.
    pub async fn media_delete(
        &self,
        session: &Session,
        items: &[String],
    ) -> (Vec<String>, Option<ErrorCode>) {
        let (mut gone, mut why) = (Vec::new(), None);
        for some in items.chunks(50) {
            let v = self
                .call(
                    session,
                    "drive/complete",
                    json!({ "purpose": "media_delete", "items": some }),
                )
                .await;
            match v {
                Ok(v) => {
                    let ids: Vec<String> =
                        serde_json::from_value(v["deleted"].clone()).unwrap_or_default();
                    // The Drive kept some of them.
                    if ids.len() < some.len() {
                        why = Some(ErrorCode::F502);
                    }
                    gone.extend(ids);
                }
                Err(code) => {
                    why = Some(code);
                    break;
                }
            }
        }
        (gone, why)
    }

    /// A picture's small copy as bytes, through the server (never a Drive link).
    pub async fn media_thumb(&self, session: &Session, item: &str) -> Result<Vec<u8>, ErrorCode> {
        self.media_bytes(session, crate::drive::media_url(item))
            .await
    }

    /// The same picture drawn large, 1600 on its longest side, to judge or look at it.
    pub async fn media_large(&self, session: &Session, item: &str) -> Result<Vec<u8>, ErrorCode> {
        let url = format!("{}&size=large", crate::drive::media_url(item));
        self.media_bytes(session, url).await
    }

    /// Without a session, as a visitor.
    pub(crate) async fn media_bytes<'a>(
        &self,
        session: impl Into<Option<&'a Session>>,
        url: String,
    ) -> Result<Vec<u8>, ErrorCode> {
        let mut ask = self.http.get(url);
        if let Some(s) = session.into() {
            ask = ask.bearer_auth(&s.access_token);
        }
        let res = ask.send().await.map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        Ok(res.bytes().await.map_err(|_| ErrorCode::D503)?.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_album_as_a_member_gets_it() {
        let a: Album = serde_json::from_value(json!({
            "id": "a", "kind": "workshop", "name": "Embedded Systems", "day": "2026-12-06",
            "pictures": 1, "videos": 1, "sessions": 1, "edits": false,
            "days": [{ "id": "s1", "n": 1, "day": "2026-12-06" }, { "id": "s2", "n": 2 }],
            "items": [{ "id": "p", "kind": "picture", "session": "s1" },
                      { "id": "v", "kind": "video", "seconds": 75 }],
        }))
        .unwrap();
        assert_eq!(a.to_review, None);
        assert_eq!(a.items[1].seconds, Some(75));
        assert_eq!(a.days[1].day, None);
    }
}
