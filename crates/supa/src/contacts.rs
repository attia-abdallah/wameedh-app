//! Contacts (P7.04 to P7.06, R117, R118): the book Sponsoring and External relations share,
//! as the signed-in person sees it, its contacts, which whoever writes adds and changes, and
//! its groups, which only the app admin manages.

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Book {
    /// Reads no group: sees what they added and what was shared with them.
    #[serde(default)]
    pub limited: bool,
    #[serde(default)]
    pub groups: Vec<Group>,
    /// The last added first.
    #[serde(default)]
    pub entries: Vec<Entry>,
    /// The titles a contact can be shared with; whoever changes none gets none.
    #[serde(default)]
    pub titles: Vec<GroupTitle>,
    /// The app admin only.
    #[serde(default)]
    pub manage: Option<Manage>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
    #[serde(default)]
    pub read: bool,
    #[serde(default)]
    pub write: bool,
    /// One of their own titles writes in it: a new contact starts there.
    #[serde(default)]
    pub own: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    #[default]
    Person,
    Organisation,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
    pub name: String,
    /// This person may change, share and delete it.
    pub edit: bool,
    /// They added it.
    pub mine: bool,
    pub role: Option<String>,
    /// Its entry, when this person sees it.
    pub organisation: Option<String>,
    pub organisation_name: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub met: Option<String>,
    pub speciality: Option<String>,
    pub interests: Option<String>,
    pub about: Option<String>,
    /// How they said yes, or who to ask.
    pub how: Option<String>,
    pub parts: Vec<Part>,
    pub added_by: Option<String>,
    pub added_on: String,
    pub groups: Vec<String>,
    /// The latest first.
    pub years: Vec<Year>,
    /// The first written first.
    pub notes: Vec<Note>,
    /// People, then titles.
    pub shared: Vec<Reader>,
    /// The titles as the database says them: they are read into `shared`.
    pub shared_titles: Vec<GroupTitle>,
    /// Names of groups to make with it; the app admin's.
    pub new_groups: Vec<String>,
    /// Comes with club tickets (P7.12).
    pub tickets: Vec<String>,
}

/// Someone it is shared with, and their title; or a title, for everyone who holds it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reader {
    pub id: String,
    pub name: String,
    /// `id` and `name` are a title's: whoever holds it reads it.
    #[serde(default)]
    pub everyone: bool,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub builtin: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PartKind {
    #[default]
    Text,
    Link,
    /// Its value is `YYYY-MM-DD`.
    Date,
    /// Its value is the file's name.
    File,
}

/// A part of the writer's own (R78); its label can be empty.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    #[serde(default)]
    pub kind: PartKind,
    pub label: String,
    pub value: String,
    /// The file itself, and its size in bytes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Year {
    pub year: i32,
    pub what: String,
    /// The club ticket it is about, once there are any (P7.12).
    #[serde(default)]
    pub ticket: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Note {
    #[serde(default)]
    pub id: String,
    /// This person wrote it.
    #[serde(default)]
    pub mine: bool,
    /// Missing once the account is deleted.
    #[serde(default)]
    pub by: Option<String>,
    pub on: String,
    pub body: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manage {
    pub groups: Vec<ManagedGroup>,
    /// Those that can be given a group.
    pub titles: Vec<GroupTitle>,
}

/// `read` and `write` hold titles' ids.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedGroup {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
    /// Whoever writes contacts anywhere writes here.
    #[serde(default)]
    pub write_all: bool,
    pub read: Vec<String>,
    pub write: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupTitle {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub builtin: Option<String>,
}

impl From<GroupTitle> for Reader {
    fn from(t: GroupTitle) -> Self {
        Self {
            id: t.id,
            name: t.name,
            everyone: true,
            title: None,
            builtin: t.builtin,
        }
    }
}

impl Entry {
    /// The titles it is shared with join the people.
    fn readers(mut self) -> Self {
        let titles = std::mem::take(&mut self.shared_titles);
        self.shared.extend(titles.into_iter().map(Reader::from));
        self
    }
}

/// The ids of the people, then those of the titles.
fn ids(shared: &[Reader]) -> (Vec<&str>, Vec<&str>) {
    let of = |everyone: bool| {
        let all = shared.iter().filter(move |r| r.everyone == everyone);
        all.map(|r| r.id.as_str()).collect()
    };
    (of(false), of(true))
}

impl Supa {
    pub async fn contacts_book(&self, session: &Session) -> Result<Book, ErrorCode> {
        let v = self.rpc(session, "contacts_book", json!({})).await?;
        let mut b: Book = serde_json::from_value(v).map_err(|_| ErrorCode::D500)?;
        b.entries = b.entries.into_iter().map(Entry::readers).collect();
        Ok(b)
    }

    /// Makes the group when it has no id yet. D-409: another group has this name.
    pub async fn save_contact_group(
        &self,
        session: &Session,
        g: &ManagedGroup,
    ) -> Result<(), ErrorCode> {
        let id = (!g.id.is_empty()).then_some(&g.id);
        self.rpc(
            session,
            "save_contact_group",
            json!({ "id": id, "name": g.name, "reads": g.read, "writes": g.write,
                    "write_all": g.write_all }),
        )
        .await
        .map(|_| ())
    }

    /// P7.06: adds a contact when it has no id, or changes it, and answers its id. `notes`:
    /// this person's own, `(id, text)`, a new one without an id; one left out is deleted.
    pub async fn save_contact(
        &self,
        session: &Session,
        e: &Entry,
        notes: &[(Option<String>, String)],
    ) -> Result<String, ErrorCode> {
        let entry = json!({
            "id": (!e.id.is_empty()).then_some(&e.id), "kind": e.kind, "name": e.name,
            "groups": e.groups, "new_groups": e.new_groups, "organisation_name": e.organisation_name, "role": e.role,
            "phone": e.phone, "email": e.email, "met": e.met, "speciality": e.speciality,
            "interests": e.interests, "about": e.about, "how": e.how, "parts": e.parts,
            "years": e.years.iter().map(|y| json!({ "year": y.year, "what": y.what })).collect::<Vec<_>>(),
        });
        let notes: Vec<_> = notes
            .iter()
            .map(|(id, body)| json!({ "id": id, "body": body }))
            .collect();
        let (people, titles) = ids(&e.shared);
        let v = self
            .rpc(
                session,
                "save_contact",
                json!({ "entry": entry, "notes": notes, "people": people, "titles": titles }),
            )
            .await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    pub async fn add_contact_note(
        &self,
        session: &Session,
        id: &str,
        body: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "add_contact_note",
            json!({ "entry": id, "body": body }),
        )
        .await
        .map(|_| ())
    }

    /// The whole list of who reads it besides its groups.
    pub async fn share_contact(
        &self,
        session: &Session,
        id: &str,
        shared: &[Reader],
    ) -> Result<(), ErrorCode> {
        let (people, titles) = ids(shared);
        self.rpc(
            session,
            "share_contact",
            json!({ "id": id, "people": people, "titles": titles }),
        )
        .await
        .map(|_| ())
    }

    /// P7.05: deletes a contact, its notes and its files, through the server: the files go to
    /// the club Drive's trash first. F-502: the Drive didn't take one, and nothing is deleted.
    pub async fn delete_contact(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.contact_files(
            json!({ "purpose": "contact_delete", "contact": id }),
            session,
        )
        .await
        .map(|_| ())
    }

    /// The server's part of a contact's files. No answer is no connection here: only the
    /// upload itself "stops" (F-500).
    async fn contact_files(
        &self,
        body: serde_json::Value,
        session: &Session,
    ) -> Result<serde_json::Value, ErrorCode> {
        self.call(session, "drive/complete", body)
            .await
            .map_err(|c| match c {
                ErrorCode::F500 => ErrorCode::D503,
                c => c,
            })
    }

    /// P7.06 A file: a one-time link to send it to. Errors: F-413, A-403 (may not write
    /// contacts), F-502.
    pub async fn contact_file_link(
        &self,
        session: &Session,
        name: &str,
        mime: &str,
        size: u64,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/upload-session",
                json!({ "purpose": "contact_file", "name": name, "mime": mime, "size": size }),
            )
            .await?;
        let url = v["upload_url"].as_str();
        url.map(str::to_string).ok_or(ErrorCode::D500)
    }

    /// Once the file is sent: the server records it and gives its id for the part.
    pub async fn finish_contact_file(
        &self,
        session: &Session,
        drive_id: &str,
    ) -> Result<String, ErrorCode> {
        let v = self
            .call(
                session,
                "drive/complete",
                json!({ "purpose": "contact_file", "drive_id": drive_id }),
            )
            .await?;
        v["file"]
            .as_str()
            .map(str::to_string)
            .ok_or(ErrorCode::D500)
    }

    /// Files taken off a contact, or sent and not saved with one, go to the Drive's trash;
    /// one a contact has stays, whatever is asked.
    pub async fn tidy_contact_files(
        &self,
        session: &Session,
        files: &[String],
    ) -> Result<(), ErrorCode> {
        self.contact_files(
            json!({ "purpose": "contact_files_tidy", "files": files }),
            session,
        )
        .await
        .map(|_| ())
    }

    /// P7.05: an address that saves this file, for a few hours; the browser that opens it
    /// can't say who is asking. W-404: gone, or not a contact they see.
    pub async fn contact_file(&self, session: &Session, file: &str) -> Result<String, ErrorCode> {
        let url = format!(
            "{}/api/photo?contact_file={file}",
            crate::drive::server_url().trim_end_matches('/')
        );
        let res = self
            .http
            .get(&url)
            .bearer_auth(&session.access_token)
            .send()
            .await
            .map_err(|_| ErrorCode::D503)?;
        if !res.status().is_success() {
            return Err(crate::drive::code_of(res).await);
        }
        let v: serde_json::Value = res.json().await.map_err(|_| ErrorCode::D500)?;
        let pass = v["pass"].as_str().ok_or(ErrorCode::D500)?;
        Ok(format!("{url}&pass={pass}"))
    }

    pub async fn delete_contact_group(&self, session: &Session, id: &str) -> Result<(), ErrorCode> {
        self.rpc(session, "delete_contact_group", json!({ "id": id }))
            .await
            .map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_the_database_answers() {
        let b: Book = serde_json::from_value(json!({
            "limited": true,
            "groups": [{ "id": "g", "name": "Sponsoring", "builtin": "sponsoring", "read": false, "write": true }],
            "entries": [
                { "id": "a", "kind": "person", "name": "Samir Haddad", "organisation_name": "Brandt",
                  "added_on": "2026-12-07", "groups": ["g"], "edit": true, "mine": true,
                  "parts": [{ "kind": "date", "label": "Birthday", "value": "1990-03-14" }, { "label": "Speaks", "value": "French" }],
                  "shared": [{ "id": "p", "name": "Rami Ziani", "title": "Media team", "builtin": "media_team" }],
                  "shared_titles": [{ "id": "t", "name": "Learning department", "builtin": "learning" }],
                  "notes": [{ "on": "2026-12-08", "body": "Wants a visit" }] },
                { "id": "b", "kind": "organisation", "name": "Brandt", "added_on": "2026-12-07",
                  "years": [{ "year": 2025, "what": "40 000 DA" }] }
            ]
        }))
        .unwrap();
        assert!(b.limited && b.manage.is_none());
        assert_eq!(b.entries[0].notes[0].by, None);
        assert!(b.entries[0].edit && !b.entries[1].edit);
        assert_eq!(b.entries[0].parts[0].kind, PartKind::Date);
        assert_eq!(b.entries[0].parts[1].kind, PartKind::Text);
        assert_eq!(b.entries[0].shared[0].name, "Rami Ziani");
        let e = b.entries[0].clone().readers();
        assert!(!e.shared[0].everyone && e.shared[1].everyone && e.shared_titles.is_empty());
        assert_eq!(e.shared[1].name, "Learning department");
        assert_eq!(ids(&e.shared), (vec!["p"], vec!["t"]));
        assert_eq!(b.entries[1].kind, Kind::Organisation);
        assert_eq!(b.entries[1].years[0].year, 2025);
    }
}
