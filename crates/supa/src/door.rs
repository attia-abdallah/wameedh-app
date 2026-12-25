//! Check-in and attendance (P2.06 Scanner, P2.07 Check in by hand, P2.08 Attendance). The
//! door of a workshop is read once and kept on the phone: with it a QR is checked with no
//! connection, and check-ins wait there until they can be sent.

use crate::Supa;
use crate::auth::Session;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use wameedh_core::ErrorCode;

/// A workshop in Check-in's list, with its nearest session.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DoorWorkshop {
    pub id: String,
    pub name: String,
    pub day: String,
    pub starts: Option<String>,
    pub room: Option<String>,
    /// Which session it is; the first is 1.
    pub n: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DoorSession {
    pub id: String,
    pub title: Option<String>,
    pub day: Option<String>,
    pub starts: Option<String>,
    pub ends: Option<String>,
    pub room: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DoorGroup {
    pub id: String,
    pub name: String,
    pub room: Option<String>,
    pub seats: Option<u32>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DoorPerson {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    /// W-0142.
    pub number: Option<String>,
    /// Not so when they were let in without being accepted.
    pub accepted: bool,
    pub grp: Option<String>,
    /// The hash of their QR's secret; only who may check people in has it.
    pub key: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mark {
    pub session: String,
    pub person: String,
    /// "present", "absent" or "justified".
    pub status: String,
    pub at: Option<String>,
    pub how: Option<String>,
    pub reason: Option<String>,
    pub let_in: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Door {
    pub id: String,
    pub name: String,
    pub may_edit: bool,
    /// Algeria's day when it was read.
    pub today: String,
    pub sessions: Vec<DoorSession>,
    pub groups: Vec<DoorGroup>,
    pub people: Vec<DoorPerson>,
    pub attendance: Vec<Mark>,
}

/// One check-in, on its way or waiting for a connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    /// What a scanned QR holds, or `person`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// When, by this phone.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub grp: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    /// Let in without being accepted.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub anyway: bool,
    /// From another group: here for today only, or in this group from now on.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub here: bool,
    #[serde(rename = "move", skip_serializing_if = "std::ops::Not::not")]
    pub moves: bool,
}

/// What became of a check-in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    In,
    Already,
    NotAccepted,
    /// In another group than the one scanned for: `Answer::grp`.
    OtherGroup,
    #[default]
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Answer {
    pub state: State,
    pub person: Option<String>,
    pub name: Option<String>,
    pub at: Option<String>,
    pub grp: Option<String>,
    /// Their place on the waiting list.
    pub waiting: Option<u32>,
}

/// Someone found at the door.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Found {
    pub id: String,
    pub name: String,
    pub username: Option<String>,
    pub number: Option<String>,
    /// Of their application here; none when they never applied.
    pub status: Option<String>,
}

impl Door {
    /// The session to check people in to on `day` at `now` ("2026-12-08", "13:56"): the one
    /// that isn't over, else that day's last, else the next one, else the last of all.
    pub fn session_now(&self, day: &str, now: &str) -> Option<&DoorSession> {
        let on = |s: &DoorSession| s.day.clone().unwrap_or_default();
        let key = |s: &&DoorSession| (on(s), s.starts.clone());
        let dated = || self.sessions.iter().filter(|s| s.day.is_some());
        let today = || dated().filter(|s| on(s) == day);
        today()
            .filter(|s| s.ends.as_deref().is_none_or(|e| e > now))
            .min_by_key(key)
            .or_else(|| today().max_by_key(key))
            .or_else(|| dated().filter(|s| on(s).as_str() > day).min_by_key(key))
            .or_else(|| dated().max_by_key(key))
            .or_else(|| self.sessions.first())
    }

    /// Whether a session is over: from then on, who wasn't marked is absent.
    pub fn is_over(&self, session: &str, day: &str, now: &str) -> bool {
        self.sessions
            .iter()
            .find(|s| s.id == session)
            .is_some_and(|s| match s.day.as_deref() {
                Some(d) if d == day => s.ends.as_deref().is_some_and(|e| e <= now),
                Some(d) => d < day,
                None => false,
            })
    }

    pub fn mark(&self, session: &str, person: &str) -> Option<&Mark> {
        self.attendance
            .iter()
            .find(|m| m.session == session && m.person == person)
    }

    /// How many came to a session.
    pub fn present(&self, session: &str) -> usize {
        self.attendance
            .iter()
            .filter(|m| m.session == session && m.status == "present")
            .count()
    }

    pub fn accepted(&self) -> usize {
        self.people.iter().filter(|p| p.accepted).count()
    }

    pub fn in_group(&self, grp: &str) -> usize {
        self.people
            .iter()
            .filter(|p| p.grp.as_deref() == Some(grp))
            .count()
    }

    /// Whose QR this is, checked with nothing but the list on this phone. The number alone
    /// proves nothing.
    pub fn whose(&self, code: &str) -> Option<&DoorPerson> {
        let (number, secret) = code.trim().split_once('.')?;
        let key = hash(secret);
        self.people
            .iter()
            .find(|p| p.number.as_deref() == Some(number) && p.key.as_deref() == Some(&key))
    }

    /// Whether a QR looks like a member's, for one that isn't on the list.
    pub fn is_member_code(code: &str) -> bool {
        code.trim().split_once('.').is_some_and(|(n, s)| {
            n.strip_prefix("W-")
                .is_some_and(|d| d.len() >= 4 && d.bytes().all(|b| b.is_ascii_digit()))
                && s.len() == 32
                && s.bytes().all(|b| b.is_ascii_hexdigit())
        })
    }

    /// What the server would say to a check-in, from this copy alone. None: someone not on the
    /// list, whom only the server knows.
    pub fn answer(&self, session: &str, e: &Entry) -> Option<Answer> {
        let p = match &e.code {
            Some(code) => self.whose(code),
            None => self
                .people
                .iter()
                .find(|p| Some(&p.id) == e.person.as_ref()),
        }?;
        let before = self
            .mark(session, &p.id)
            .filter(|m| m.status == "present")
            .map(|m| m.at.clone());
        let to = e
            .grp
            .as_ref()
            .filter(|g| self.groups.iter().any(|x| x.id == **g));
        let elsewhere = to.is_some() && p.accepted && p.grp.is_some() && p.grp.as_ref() != to;
        let state = match before {
            Some(_) => State::Already,
            None if !p.accepted && !e.anyway => State::NotAccepted,
            None if elsewhere && !e.here && !e.moves => State::OtherGroup,
            None => State::In,
        };
        let moved =
            p.accepted && to.is_some() && (e.moves || (p.grp.is_none() && state == State::In));
        Some(Answer {
            state,
            person: Some(p.id.clone()),
            name: Some(p.name.clone()),
            at: before.unwrap_or_else(|| e.at.clone()),
            grp: if moved { to.cloned() } else { p.grp.clone() },
            waiting: None,
        })
    }

    /// Writes what an answer (or a check-in without a connection) says in this copy, so the
    /// counts move at once.
    pub fn came(&mut self, session: &str, a: &Answer, how: &str, reason: Option<String>) {
        let (Some(id), State::In | State::Already) = (a.person.clone(), a.state) else {
            return;
        };
        match self.people.iter_mut().find(|p| p.id == id) {
            Some(p) => {
                if a.grp.is_some() {
                    p.grp.clone_from(&a.grp);
                }
            }
            None => self.people.push(DoorPerson {
                id: id.clone(),
                name: a.name.clone().unwrap_or_default(),
                ..DoorPerson::default()
            }),
        }
        let let_in = !self.people.iter().any(|p| p.id == id && p.accepted);
        if self
            .mark(session, &id)
            .is_some_and(|m| m.status == "present")
        {
            return;
        }
        self.attendance
            .retain(|m| !(m.session == session && m.person == id));
        self.attendance.push(Mark {
            session: session.into(),
            person: id,
            status: "present".into(),
            at: a.at.clone(),
            how: Some(how.into()),
            reason,
            let_in,
        });
    }

    /// Marks people by hand in this copy; no status takes back what was written.
    pub fn put(
        &mut self,
        session: &str,
        people: &[String],
        status: Option<&str>,
        reason: Option<&str>,
        at: &str,
    ) {
        for id in people {
            let was = self.mark(session, id).cloned();
            self.attendance
                .retain(|m| !(m.session == session && m.person == *id));
            let Some(status) = status else { continue };
            let kept = was.filter(|m| m.status == "present" && status == "present");
            let here = status == "present";
            self.attendance.push(Mark {
                session: session.into(),
                person: id.clone(),
                status: status.into(),
                at: kept
                    .as_ref()
                    .map_or_else(|| here.then(|| at.to_string()), |m| m.at.clone()),
                how: kept
                    .as_ref()
                    .map_or_else(|| here.then(|| "hand".to_string()), |m| m.how.clone()),
                reason: reason.map(Into::into),
                let_in: kept.is_some_and(|m| m.let_in),
            });
        }
    }

    /// People of the list for what is typed: a name, a username or a card number. Everything
    /// typed has to be there, whatever the accents.
    pub fn look_for(&self, words: &str, plain: impl Fn(&str) -> String) -> Vec<DoorPerson> {
        let q = plain(words.trim().trim_start_matches('@'));
        let parts: Vec<&str> = q.split_whitespace().collect();
        let mut all: Vec<DoorPerson> = self
            .people
            .iter()
            .filter(|p| {
                let name = plain(&p.name);
                let user = p.username.as_deref().unwrap_or_default().to_lowercase();
                let number = p.number.as_deref().unwrap_or_default().to_lowercase();
                parts
                    .iter()
                    .all(|w| name.contains(w) || user.contains(w) || number == *w)
            })
            .cloned()
            .collect();
        all.sort_by_key(|p| (!p.accepted, plain(&p.name)));
        all
    }
}

fn hash(secret: &str) -> String {
    Sha256::digest(secret.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl Supa {
    /// What the QR of this person's card and tickets holds.
    pub async fn my_code(&self, session: &Session) -> Result<Option<String>, ErrorCode> {
        let v = self.rpc(session, "my_code", json!({})).await?;
        Ok(v.as_str().map(str::to_string))
    }

    pub async fn door_workshops(&self, session: &Session) -> Result<Vec<DoorWorkshop>, ErrorCode> {
        let v = self.rpc(session, "door_workshops", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn workshop_door(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Door, ErrorCode> {
        let v = self
            .rpc(session, "workshop_door", json!({ "workshop": workshop }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Checks people in to a session; an answer for each, in the same order.
    pub async fn check_in(
        &self,
        session: &Session,
        to: &str,
        entries: &[Entry],
    ) -> Result<Vec<Answer>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "check_in",
                json!({ "session": to, "entries": entries }),
            )
            .await?;
        let all: Vec<Answer> = serde_json::from_value(v).map_err(|_| ErrorCode::D500)?;
        if all.len() == entries.len() {
            Ok(all)
        } else {
            Err(ErrorCode::D500)
        }
    }

    /// "present", "absent", "justified", or none to take back what was written.
    pub async fn mark_attendance(
        &self,
        session: &Session,
        of: &str,
        people: &[String],
        status: Option<&str>,
        reason: Option<&str>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "mark_attendance",
            json!({ "session": of, "people": people, "status": status, "reason": reason }),
        )
        .await
        .map(|_| ())
    }

    pub async fn door_search(
        &self,
        session: &Session,
        workshop: &str,
        words: &str,
    ) -> Result<Vec<Found>, ErrorCode> {
        let v = self
            .rpc(
                session,
                "door_search",
                json!({ "workshop": workshop, "words": words }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "00112233445566778899aabbccddeeff";

    fn door() -> Door {
        let session = |id: &str, day: &str| DoorSession {
            id: id.into(),
            day: Some(day.into()),
            ..DoorSession::default()
        };
        Door {
            today: "2026-12-08".into(),
            sessions: vec![
                session("s1", "2026-12-07"),
                session("s2", "2026-12-08"),
                session("s3", "2026-12-14"),
            ],
            people: vec![DoorPerson {
                id: "p1".into(),
                name: "Amina Belkacem".into(),
                username: Some("amina.bk".into()),
                number: Some("W-0142".into()),
                accepted: true,
                grp: Some("a".into()),
                key: Some(hash(SECRET)),
            }],
            ..Door::default()
        }
    }

    #[test]
    fn a_qr_is_checked_without_a_connection() {
        let d = door();
        let good = format!("W-0142.{SECRET}");
        assert_eq!(d.whose(&good).map(|p| p.id.as_str()), Some("p1"));
        assert_eq!(d.whose("W-0142"), None);
        assert_eq!(d.whose(&format!("W-0143.{SECRET}")), None);
        assert_eq!(d.whose("W-0142.ffffffffffffffffffffffffffffffff"), None);
        // The hash in the list isn't a QR.
        assert_eq!(d.whose(&format!("W-0142.{}", hash(SECRET))), None);
        assert!(Door::is_member_code(&good));
        assert!(!Door::is_member_code("https://wameedh.tech/a.b"));
    }

    #[test]
    fn the_session_is_the_one_on_now_or_the_next() {
        let mut d = door();
        let at = |d: &Door, day: &str, now: &str| d.session_now(day, now).map(|s| s.id.clone());
        assert_eq!(at(&d, "2026-12-08", "13:00").as_deref(), Some("s2"));
        assert_eq!(at(&d, "2026-12-09", "13:00").as_deref(), Some("s3"));
        assert_eq!(at(&d, "2027-01-01", "13:00").as_deref(), Some("s3"));
        assert_eq!(Door::default().session_now("2026-12-08", "13:00"), None);
        // Two in a day: the morning's until it ends, then the afternoon's.
        d.sessions[0].day = Some("2026-12-08".into());
        for (i, (from, to)) in [("09:00", "12:00"), ("14:00", "16:00")]
            .into_iter()
            .enumerate()
        {
            d.sessions[i].starts = Some(from.into());
            d.sessions[i].ends = Some(to.into());
        }
        assert_eq!(at(&d, "2026-12-08", "08:40").as_deref(), Some("s1"));
        assert_eq!(at(&d, "2026-12-08", "12:30").as_deref(), Some("s2"));
        assert_eq!(at(&d, "2026-12-08", "18:00").as_deref(), Some("s2"));
        assert!(d.is_over("s1", "2026-12-08", "12:30"));
        assert!(!d.is_over("s2", "2026-12-08", "12:30"));
        assert!(!d.is_over("s3", "2026-12-08", "12:30"));
    }

    #[test]
    fn marking_by_hand_keeps_when_they_came() {
        let mut d = door();
        let one = ["p1".to_string()];
        d.put("s2", &one, Some("present"), None, "13:56");
        d.put("s2", &one, Some("present"), Some("Late bus"), "15:00");
        let m = d.mark("s2", "p1").cloned().unwrap_or_default();
        assert_eq!(
            (m.at.as_deref(), m.reason.as_deref()),
            (Some("13:56"), Some("Late bus"))
        );
        d.put("s2", &one, Some("justified"), Some("An exam"), "15:00");
        assert_eq!(d.mark("s2", "p1").and_then(|m| m.at.clone()), None);
        d.put("s2", &one, None, None, "15:00");
        assert_eq!(d.mark("s2", "p1"), None);
    }

    #[test]
    fn who_came_counts_once() {
        let mut d = door();
        let a = Answer {
            state: State::In,
            person: Some("p1".into()),
            name: Some("Amina Belkacem".into()),
            grp: Some("b".into()),
            ..Answer::default()
        };
        d.came("s2", &a, "scan", None);
        d.came("s2", &a, "scan", None);
        assert_eq!((d.present("s2"), d.present("s1")), (1, 0));
        assert_eq!((d.in_group("a"), d.in_group("b")), (0, 1));
        // Let in without being accepted: counted, not among the accepted.
        let b = Answer {
            person: Some("p9".into()),
            ..a
        };
        d.came("s2", &b, "hand", None);
        assert_eq!((d.present("s2"), d.accepted()), (2, 1));
        assert!(d.mark("s2", "p9").is_some_and(|m| m.let_in));
    }

    #[test]
    fn this_copy_answers_as_the_server_does() {
        let mut d = door();
        d.groups = ["a", "b"]
            .map(|g| DoorGroup {
                id: g.into(),
                ..DoorGroup::default()
            })
            .into();
        let e = Entry {
            code: Some(format!("W-0142.{SECRET}")),
            at: Some("13:56".into()),
            grp: Some("b".into()),
            ..Entry::default()
        };
        let say = |d: &Door, e: &Entry| d.answer("s2", e).map(|a| (a.state, a.grp));
        let (a, b) = (Some("a".to_string()), Some("b".to_string()));
        assert_eq!(say(&d, &e), Some((State::OtherGroup, a.clone())));
        let here = Entry {
            here: true,
            ..e.clone()
        };
        assert_eq!(say(&d, &here), Some((State::In, a)));
        let moves = Entry {
            moves: true,
            ..e.clone()
        };
        assert_eq!(say(&d, &moves), Some((State::In, b.clone())));
        // Without a group, the one scanned for.
        d.people[0].grp = None;
        assert_eq!(say(&d, &e), Some((State::In, b)));
        if let Some(a) = d.answer("s2", &e) {
            d.came("s2", &a, "scan", None);
        }
        assert_eq!(
            d.answer("s2", &e).map(|a| (a.state, a.at)),
            Some((State::Already, Some("13:56".into())))
        );
        // Not on the list: only the server knows.
        let other = Entry {
            person: Some("p9".into()),
            ..Entry::default()
        };
        assert_eq!(d.answer("s2", &other), None);
    }

    #[test]
    fn people_are_found_by_name_username_or_number() {
        let d = door();
        let n = |w: &str| d.look_for(w, |s| s.to_lowercase()).len();
        assert_eq!((n("belk ami"), n("@amina.bk"), n("w-0142")), (1, 1, 1));
        assert_eq!((n("w-01"), n("rayan")), (0, 0));
    }

    #[test]
    fn an_entry_says_only_what_it_has() {
        let e = Entry {
            person: Some("p1".into()),
            ..Entry::default()
        };
        assert_eq!(
            serde_json::to_value(&e).ok(),
            Some(json!({ "person": "p1" }))
        );
        let a: Vec<Answer> =
            serde_json::from_value(json!([{ "state": "not_accepted", "waiting": 3 }]))
                .unwrap_or_default();
        assert_eq!(
            a.first().map(|a| (a.state, a.waiting)),
            Some((State::NotAccepted, Some(3)))
        );
    }
}
