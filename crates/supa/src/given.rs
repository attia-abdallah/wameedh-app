//! The certificates people get (P4.02 to P4.07): a workshop's, to confirm, hold, add to or
//! withdraw; the reader's own; and what the check page says of a code. Designs are in
//! `certificates`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use serde_json::json;
use wameedh_core::ErrorCode;

use crate::Supa;
use crate::auth::Session;
use crate::certificates::{Design, Font, ForWorkshop, Layout};
use crate::check_pages::CheckParts;
use crate::session_content::Attached;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Standing {
    #[default]
    ToConfirm,
    Held,
    Confirmed,
    Withdrawn,
}

impl Standing {
    pub fn key(self) -> &'static str {
        match self {
            Standing::ToConfirm => "to_confirm",
            Standing::Held => "held",
            Standing::Confirmed => "confirmed",
            Standing::Withdrawn => "withdrawn",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Status {
    Present,
    Justified,
    Absent,
}

/// Someone in the team a certificate is for (P4.04).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Member {
    pub name: String,
    pub student_id: Option<String>,
}

/// What a certificate shows.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Shown {
    pub name: String,
    /// Who is in the team; none for one person's.
    pub members: Vec<Member>,
    /// What it says under the name; empty when its design says it.
    pub line: Option<String>,
    pub about: String,
    /// `2026-12`.
    pub month: String,
    pub role: String,
    pub design: Option<String>,
    pub layout: Option<Layout>,
    /// In the list of all, which version its zones are, in their place.
    pub drawn: Option<String>,
    pub president: Option<String>,
}

/// A session, as it went for one person.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Attended {
    pub status: Option<Status>,
    pub reason: Option<String>,
    /// `13:58`.
    pub time: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Certificate {
    pub id: String,
    /// `W-2026-0142`.
    pub code: String,
    /// Empty for someone without an account.
    pub person: Option<String>,
    /// `attendee` or `organiser`.
    pub side: String,
    pub role: String,
    pub state: Standing,
    /// Made by the app, not added by hand.
    pub auto: bool,
    pub student_id: Option<String>,
    pub email: Option<String>,
    /// For the log: why it was added, or withdrawn.
    pub reason: Option<String>,
    pub own_layout: bool,
    pub own_line: Option<String>,
    pub now: Shown,
    /// Changed since its person got it.
    pub changed: bool,
    /// `2026-12-13T18:00`.
    pub made: String,
    pub made_by: Option<String>,
    pub profile_name: Option<String>,
    pub decided: Option<String>,
    pub decided_by: Option<String>,
    /// By session; those nobody marked are not in it.
    pub attendance: HashMap<String, Attended>,
    /// By task; those that aren't for them are not in it.
    pub tasks: HashMap<String, TaskStands>,
    pub signed: Option<SignedOff>,
    /// In the list of all: its workshop (none: no event), and whether the reader may change it.
    pub workshop: Option<String>,
    pub may_edit: bool,
    /// Confirming, holding and sending again is a power of its own (R46).
    pub may_confirm: bool,
}

impl Certificate {
    pub fn of_organiser(&self) -> bool {
        self.side == "organiser"
    }

    pub fn of_team(&self) -> bool {
        !self.now.members.is_empty()
    }

    /// Sessions they came to, those missed with a reason, and those missed without.
    pub fn came(&self) -> (usize, usize, usize) {
        let n = |s: Status| {
            self.attendance
                .values()
                .filter(|a| a.status == Some(s))
                .count()
        };
        (n(Status::Present), n(Status::Justified), n(Status::Absent))
    }

    /// Tasks done, and tasks they have.
    pub fn did(&self) -> (usize, usize) {
        let done = self.tasks.values().filter(|t| t.state == "done").count();
        (done, self.tasks.len())
    }

    /// Ticked to begin with: they came, and missed nothing without a reason; whoever has a
    /// role, or was added by hand, too. No rule decides (R44): people tick and untick.
    pub fn ticked_first(&self) -> bool {
        let (came, _, absent) = self.came();
        self.state == Standing::ToConfirm
            && (!self.auto || self.of_organiser() || came > 0 && absent == 0)
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WorkshopSession {
    pub id: String,
    pub title: Option<String>,
    pub day: Option<String>,
}

/// A task that counts for the certificate.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CountedTask {
    pub id: String,
    pub title: String,
    /// "Task 3"; none when it isn't for everybody.
    pub number: Option<u32>,
}

/// How a task stands for somebody.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskStands {
    /// `done`, `handed`, or one of those that mean nothing was handed in.
    pub state: String,
    /// The team that did it together.
    pub team: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SignedOff {
    pub by: Option<String>,
    pub mentor: bool,
}

/// A workshop's certificates.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Certificates {
    pub id: String,
    pub name: String,
    pub may_edit: bool,
    /// Adds one by hand, and makes the teams'.
    pub may_create: bool,
    pub may_confirm: bool,
    /// The app admin's alone.
    pub may_withdraw: bool,
    /// The last session's day; the certificates are made when it ends.
    pub ends: Option<String>,
    /// The day the first ones were made.
    pub made: Option<String>,
    /// How many of its teams have no certificate yet.
    pub teams: usize,
    pub sessions: Vec<WorkshopSession>,
    /// Those that count for the certificate.
    pub tasks: Vec<CountedTask>,
    /// It has mentors, or somebody was signed off already.
    pub signs: bool,
    pub certificates: Vec<Certificate>,
}

impl Certificates {
    pub fn of(&self, organisers: bool, state: Standing) -> usize {
        self.certificates
            .iter()
            .filter(|c| c.of_organiser() == organisers && !c.of_team() && c.state == state)
            .count()
    }

    pub fn organisers(&self) -> usize {
        self.certificates
            .iter()
            .filter(|c| c.of_organiser() && !c.of_team() && c.state != Standing::Withdrawn)
            .count()
    }
}

/// Every certificate the reader may see (P4.10), and what a new one is made from.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AllCertificates {
    pub may_create: bool,
    /// Club-wide: one for no event is given at once.
    pub may_confirm: bool,
    /// The app admin's alone.
    pub may_withdraw: bool,
    pub certificates: Vec<Certificate>,
    /// Those one can be made for.
    pub workshops: Vec<ForWorkshop>,
    pub designs: Vec<Design>,
    pub fonts: Vec<Font>,
    pub president: Option<String>,
}

/// The one the editor has open (P4.03, P4.09).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OneCertificate {
    pub id: String,
    pub code: String,
    pub state: Standing,
    pub own_layout: bool,
    pub own_line: Option<String>,
    pub now: Shown,
}

/// What it would be with nothing of its own.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Usual {
    /// None: the standard one.
    pub design: Option<String>,
    /// None: what the design says.
    pub line: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OneEditor {
    pub may_edit: bool,
    /// None: for no event.
    pub workshop: Option<ForWorkshop>,
    /// The design it is on; none is the standard one.
    pub design: Option<Design>,
    pub certificate: OneCertificate,
    pub usual: Usual,
    /// Those it could have instead.
    pub designs: Vec<Design>,
    pub president: Option<String>,
    pub fonts: Vec<Font>,
}

/// One made by hand, for a workshop or for no event (P4.10 Create).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MadeByHand {
    pub workshop: Option<String>,
    /// None: the standard one.
    pub design: Option<String>,
    /// Their account; without one, their name and what is known of them.
    pub person: Option<String>,
    pub name: String,
    pub student_id: String,
    pub email: String,
    pub line: String,
    pub reason: String,
    /// The standard page itself, for a workshop that has a design of its own.
    pub layout: Option<Layout>,
    /// A team's; its name is `name`.
    pub members: Vec<NewMember>,
    pub page: Option<NewPage>,
}

/// Someone put in a team: their account, or a name without one.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct NewMember {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub student_id: Option<String>,
}

/// What a new one's check page shows.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct NewPage {
    pub text: String,
    pub files: Vec<Attached>,
}

/// Someone added by hand (P4.02 Add someone).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NewCertificate {
    /// Their account; without one, their name and what is known of them.
    pub person: Option<String>,
    pub name: String,
    pub student_id: String,
    pub email: String,
    pub role: String,
    pub line: String,
    pub reason: String,
}

/// One of the reader's own (P4.06), as it was given.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MyCertificate {
    pub id: String,
    pub code: String,
    pub workshop: Option<String>,
    pub now: Shown,
    /// The day it was confirmed.
    pub on: String,
    /// Given again after a fix, that day.
    pub updated: Option<String>,
    /// Not revealed yet (P4.05).
    pub new: bool,
    /// Its check page shows a project too (P4.08).
    pub project: bool,
    /// What the organisers ask before its first look (P4.05).
    pub questions: Option<Vec<crate::workshops::FormQuestion>>,
}

/// What the check page says of a code (P4.07).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Checked {
    pub code: String,
    pub withdrawn: bool,
    pub name: String,
    pub student_id: Option<String>,
    pub members: Vec<Member>,
    pub about: String,
    pub month: String,
    pub line: Option<String>,
    pub role: String,
    pub president: Option<String>,
    /// On the club's own page, so it can be drawn without a file.
    pub plain: bool,
    /// What the admins chose to show under it.
    pub page: CheckParts,
}

impl Supa {
    pub async fn workshop_certificates(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<Certificates, ErrorCode> {
        let v = self
            .rpc(
                session,
                "workshop_certificates",
                json!({ "workshop": workshop }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Confirms or holds them, all or none.
    pub async fn decide_certificates(
        &self,
        session: &Session,
        certificates: &[String],
        outcome: Standing,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "decide_certificates",
            json!({ "certificates": certificates, "outcome": outcome.key() }),
        )
        .await
        .map(|_| ())
    }

    pub async fn send_certificate_again(
        &self,
        session: &Session,
        certificate: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "send_certificate_again",
            json!({ "certificate": certificate }),
        )
        .await
        .map(|_| ())
    }

    pub async fn withdraw_certificate(
        &self,
        session: &Session,
        certificate: &str,
        reason: &str,
        tell: bool,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "withdraw_certificate",
            json!({ "certificate": certificate, "reason": reason, "tell": tell }),
        )
        .await
        .map(|_| ())
    }

    pub async fn add_certificate(
        &self,
        session: &Session,
        workshop: &str,
        new: &NewCertificate,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "add_certificate",
            json!({ "workshop": workshop, "role": new.role, "line": new.line, "reason": new.reason,
                    "person": new.person, "name": new.name, "student_id": new.student_id, "email": new.email }),
        )
        .await
        .map(|_| ())
    }

    /// One for each team that has none yet; how many were made.
    pub async fn add_team_certificates(
        &self,
        session: &Session,
        workshop: &str,
    ) -> Result<usize, ErrorCode> {
        let of = json!({ "workshop": workshop });
        let v = self.rpc(session, "add_team_certificates", of).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    pub async fn all_certificates(&self, session: &Session) -> Result<AllCertificates, ErrorCode> {
        let v = self.rpc(session, "all_certificates", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Answers its id.
    pub async fn create_certificate(
        &self,
        session: &Session,
        new: &MadeByHand,
    ) -> Result<String, ErrorCode> {
        let v = self
            .rpc(
                session,
                "create_certificate",
                json!({ "line": new.line, "reason": new.reason, "workshop": new.workshop, "design": new.design, "layout": new.layout,
                        "person": new.person, "name": new.name, "student_id": new.student_id, "email": new.email,
                        "members": (!new.members.is_empty()).then_some(&new.members), "page": new.page }),
            )
            .await?;
        v.as_str().map(str::to_string).ok_or(ErrorCode::D500)
    }

    pub async fn certificate_one(
        &self,
        session: &Session,
        certificate: &str,
    ) -> Result<OneEditor, ErrorCode> {
        let v = self
            .rpc(
                session,
                "certificate_one",
                json!({ "certificate": certificate }),
            )
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// Its name, its line, and its zones with the design they are on. Without zones it follows
    /// its workshop's design.
    pub async fn save_certificate(
        &self,
        session: &Session,
        certificate: &str,
        name: &str,
        line: Option<&str>,
        zones: Option<(Option<&str>, &Layout)>,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "save_certificate",
            json!({ "certificate": certificate, "name": name, "line": line,
                    "design": zones.and_then(|z| z.0), "layout": zones.map(|z| z.1) }),
        )
        .await
        .map(|_| ())
    }

    pub async fn my_certificates(
        &self,
        session: &Session,
    ) -> Result<Vec<MyCertificate>, ErrorCode> {
        let v = self.rpc(session, "my_certificates", json!({})).await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }

    /// It was revealed: never again (P4.05).
    pub async fn open_certificate(
        &self,
        session: &Session,
        certificate: &str,
    ) -> Result<(), ErrorCode> {
        self.rpc(
            session,
            "open_certificate",
            json!({ "certificate": certificate }),
        )
        .await
        .map(|_| ())
    }

    /// Its page as a picture, or its PDF.
    pub async fn certificate_file(
        &self,
        session: &Session,
        certificate: &str,
        as_pdf: bool,
    ) -> Result<Vec<u8>, ErrorCode> {
        let part = if as_pdf { "certificate" } else { "picture" };
        self.certificate_part(session, part, certificate).await
    }

    /// For anyone, signed in or not. None: no certificate has this code.
    pub async fn check_certificate(&self, code: &str) -> Result<Option<Checked>, ErrorCode> {
        let v = self
            .rpc_as(None, "check_certificate", json!({ "which": code }))
            .await?;
        serde_json::from_value(v).map_err(|_| ErrorCode::D500)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_workshops_certificates_are_read_and_counted() {
        let all: Certificates = serde_json::from_value(json!({
            "id": "w", "name": "Embedded Systems", "may_edit": true, "may_withdraw": false,
            "sessions": [{ "id": "1", "day": "2026-12-08" }, { "id": "2" }],
            "certificates": [
                { "id": "a", "code": "W-2026-0001", "side": "attendee", "role": "attendee", "state": "to_confirm", "auto": true,
                  "now": { "name": "Sara", "about": "Embedded Systems", "month": "2026-12" },
                  "attendance": { "1": { "status": "present", "time": "13:58" },
                                  "2": { "status": "justified", "reason": "exam" } } },
                { "id": "b", "side": "attendee", "state": "held", "attendance": { "1": { "status": "absent" } } },
                { "id": "c", "side": "organiser", "role": "mentor", "state": "to_confirm" },
                { "id": "d", "side": "organiser", "state": "withdrawn" }] }))
        .unwrap();
        assert_eq!(all.of(false, Standing::ToConfirm), 1);
        assert_eq!(all.of(false, Standing::Held), 1);
        assert_eq!(all.organisers(), 1);
        let c = &all.certificates;
        assert_eq!(c[0].came(), (1, 1, 0));
        assert_eq!(
            [&c[0], &c[1], &c[2]].map(|c| c.ticked_first()),
            [true, false, true]
        );
    }
}
