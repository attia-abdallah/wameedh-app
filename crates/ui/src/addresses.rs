//! The web version's addresses (abdallah, 23 Dec): every section, workshop, album, person and
//! draft has its own, so a link opens it, Back goes back and a reload stays. Anything else is
//! P0.03, "This page has a cold solder joint" (W-404).

use crate::screens::shell::Tool;
use wameedh_supa::club::PARTS;

/// What is open in a workshop's learning space (P3.01); the space itself is `Space`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Learn {
    Space,
    Session(String),
    Task(String),
    /// The reader's team (P3.03).
    Team(String),
    /// The team someone mentors, or the group they teach (P3.06).
    MyTeam(String),
    MyGroup(String),
    /// Somebody of it.
    Person(String),
    /// A task's hand-ins, and one of them: whose.
    HandIns(String),
    HandIn(String, String),
}

impl Learn {
    /// After "/w/embedded-systems/learn/"; none when nothing is there.
    fn at(parts: &[&str], id: impl Fn(&str) -> Option<String>) -> Option<Learn> {
        Some(match parts {
            [] => Learn::Space,
            ["session", s] => Learn::Session(id(s)?),
            ["task", t] => Learn::Task(id(t)?),
            ["task", t, "hand-ins"] => Learn::HandIns(id(t)?),
            ["task", t, "hand-ins", who] => Learn::HandIn(id(t)?, id(who)?),
            ["team", t] => Learn::Team(id(t)?),
            ["my-team", t] => Learn::MyTeam(id(t)?),
            ["my-group", g] => Learn::MyGroup(id(g)?),
            ["person", p] => Learn::Person(id(p)?),
            _ => return None,
        })
    }

    fn path(&self) -> String {
        match self {
            Learn::Space => String::new(),
            Learn::Session(s) => format!("/session/{s}"),
            Learn::Task(t) => format!("/task/{t}"),
            Learn::HandIns(t) => format!("/task/{t}/hand-ins"),
            Learn::HandIn(t, who) => format!("/task/{t}/hand-ins/{who}"),
            Learn::Team(t) => format!("/team/{t}"),
            Learn::MyTeam(t) => format!("/my-team/{t}"),
            Learn::MyGroup(g) => format!("/my-group/{g}"),
            Learn::Person(p) => format!("/person/{p}"),
        }
    }
}

/// What of one certificate is changed: its name (P4.03), everything on it (P4.09), or what its
/// check page shows (P4.08).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Change {
    Name,
    Everything,
    CheckPage,
}

impl Change {
    fn of(word: &str) -> Self {
        match word {
            "name" => Self::Name,
            "check-page" => Self::CheckPage,
            _ => Self::Everything,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Everything => "edit",
            Self::CheckPage => "check-page",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A sidebar section or a tab, by its key: "workshops", "me", "media"…
    Section(&'static str),
    /// A workshop's page, by its address's end or its id.
    Workshop(String),
    /// Its pictures.
    WorkshopPictures(String),
    /// Its learning space, for who takes part and who runs it.
    Learning(String, Learn),
    Profile(String),
    Person(String),
    Contact(String),
    Paper(String),
    /// A group's timetable, by its name: "l3-2".
    Timetable(String),
    YearCalendar,
    /// A workshop in Workshop management.
    Draft(String),
    /// What there is to manage in a published workshop, and its applications.
    Managed(String),
    Applications(String),
    /// Its results to send.
    Results(String),
    /// Its tasks, and one's hand-ins.
    WorkshopTasks(String),
    HandIns(String, String),
    /// Its door: by hand, with the camera, and who came.
    CheckIn(String),
    Scan(String),
    Attendance(String),
    /// What is written to its people, and what reminds them.
    Message(String),
    Reminders(String),
    /// Who runs it.
    Team(String),
    Activity(String),
    /// Who comes to its next session.
    Coming(String),
    EmailPeople(String),
    /// Its groups and teams.
    Groups(String),
    CertificateDesign(String),
    /// Its certificates to confirm (P4.02).
    Certificates(String),
    /// A design from the list, the standard one, or a new one (P4.10).
    Design(String),
    StandardDesign,
    NewDesign,
    WorkshopArchive,
    Album(String),
    AllPictures,
    Folders,
    HiddenPictures,
    Review,
    Upload,
    Picture(String),
    /// An item of the inventory.
    Item(String),
    ItemCategories,
    /// Adding a stock sheet, and what one added.
    StockSheet,
    StockFile(String),
    Tickets,
    /// Your pictures and videos.
    MyPictures,
    MyLoans,
    /// P4.06, and one of them.
    MyCertificates,
    MyCertificate(String),
    /// P4.10, the designs beside the list.
    Designs,
    /// The feedback answers (P4.12).
    Feedback,
    /// One certificate changed alone: from its workshop's or from the list of all, and
    /// whether only its name is (P4.03, else P4.09).
    OneCertificate(Option<String>, String, Change),
    /// What the club has for projects, for members; and where the list is changed.
    Components,
    ComponentsManage,
    /// The same, from Logistics.
    PublicComponents,
    /// What is out, in Logistics.
    Loans,
    Borrower(String),
    MyPicture(String),
    /// Your own week.
    MySchedule,
    /// A note open in Inbox, on a phone.
    Note(String),
    WhoIsFree,
    /// Tasks and tickets, the club's, and one of them.
    Tasks,
    ClubTickets,
    Task(String),
    TicketRules,
    /// Inactive members (P8.02, P8.03).
    Inactive,
    /// Badges and stars (P8.01), the club's and the reader's own.
    Badges,
    /// Making and sending the year recaps (P8.06).
    RecapAdmin,
    MyBadges,
    /// The reader's recap of a year (P8.05).
    MyRecap(i32),
    /// One project (P6.07), and who asks to join (P6.08).
    Project(String),
    ProjectRequests,
    /// The project space and one of its tasks (P6.19), and whichever project they are on.
    ProjectSpace(String),
    ProjectTask(String, String),
    MyProject,
    /// Meetings, and one of them.
    Meetings,
    Meeting(String),
    Card,
    EditMe,
    LogIn,
    CreateAccount,
    Forgot,
    Search,
    Terms,
    /// P8.08.
    Alumni,
    /// P0.38.
    PastBoards,
    /// P6.02.
    About,
    /// P6.03, and one of them, P6.04.
    Achievements,
    Achievement(String),
    /// Our members' projects (P6.20).
    MemberWorks,
    MemberWork(String),
    /// P6.22 and P6.23.
    Members,
    News,
    /// The club's calendar (P6.24).
    Calendar,
    /// P6.17, or one of its parts.
    Guide(Option<&'static str>),
    DeleteAccount,
}

/// Each section's key in the app and its address.
const SECTIONS: [(&str, &str); 18] = [
    ("workshops", "workshops"),
    ("projects", "projects"),
    ("club", "club"),
    ("inbox", "inbox"),
    ("me", "me"),
    ("manage", "manage"),
    ("settings", "settings"),
    ("people", "people"),
    ("workshop-management", "workshop-management"),
    ("checkin", "check-in"),
    ("media", "media"),
    ("certificates", "certificates"),
    ("logistics", "logistics"),
    ("tickets", "tickets"),
    ("contacts", "contacts"),
    ("papers", "secretary"),
    ("timetables", "timetables"),
    ("audit", "audit-log"),
];

impl Place {
    /// The place at this address; none when nothing is there.
    pub fn at(path: &str) -> Option<Place> {
        let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        // Ids and workshops' addresses are letters, digits and hyphens.
        let id = |s: &str| {
            (s.len() <= 120 && s.chars().all(|c| c.is_alphanumeric() || c == '-'))
                .then(|| s.to_string())
        };
        Some(match parts.as_slice() {
            [] | ["home"] => Place::Section("workshops"),
            ["log-in"] => Place::LogIn,
            ["create-account"] => Place::CreateAccount,
            ["forgot-password"] => Place::Forgot,
            ["search"] => Place::Search,
            ["terms"] => Place::Terms,
            ["club", "alumni"] => Place::Alumni,
            ["club", "boards"] => Place::PastBoards,
            ["club", "about"] => Place::About,
            ["club", "achievements"] => Place::Achievements,
            ["club", "achievements", a] => Place::Achievement(id(a)?),
            ["club", "members"] => Place::Members,
            ["club", "news"] => Place::News,
            ["club", "calendar"] => Place::Calendar,
            ["club", "members-projects"] => Place::MemberWorks,
            ["club", "members-projects", a] => Place::MemberWork(id(a)?),
            ["club", "guide"] => Place::Guide(None),
            ["club", "guide", p] => Place::Guide(Some(PARTS.iter().find(|x| *x == p)?)),
            ["delete-account"] => Place::DeleteAccount,
            ["tasks"] => Place::Tasks,
            ["projects", "requests"] => Place::ProjectRequests,
            ["projects", "mine"] => Place::MyProject,
            ["projects", p, "space"] => Place::ProjectSpace(id(p)?),
            ["projects", p, "tasks", t] => Place::ProjectTask(id(p)?, id(t)?),
            ["projects", p] => Place::Project(id(p)?),
            ["meetings"] => Place::Meetings,
            [one] => Place::Section(SECTIONS.iter().find(|(_, a)| a == one)?.0),
            ["w" | "workshops", w] => Place::Workshop(id(w)?),
            ["w" | "workshops", w, "pictures"] => Place::WorkshopPictures(id(w)?),
            ["w" | "workshops", w, "learn", rest @ ..] => {
                Place::Learning(id(w)?, Learn::at(rest, id)?)
            }
            ["club", "components"] => Place::Components,
            ["club", "components", "manage"] => Place::ComponentsManage,
            ["u", u] => Place::Profile(id(u)?),
            ["people", "tickets"] => Place::TicketRules,
            ["people", "inactive"] => Place::Inactive,
            ["people", "badges"] => Place::Badges,
            ["people", "recap"] => Place::RecapAdmin,
            ["me", "badges"] => Place::MyBadges,
            ["me", "year", y] => Place::MyRecap(club_year(y)?),
            ["people", p] => Place::Person(id(p)?),
            ["contacts", c] => Place::Contact(id(c)?),
            ["secretary", p] => Place::Paper(id(p)?),
            ["timetables", "year"] => Place::YearCalendar,
            ["timetables", "free"] => Place::WhoIsFree,
            ["timetables", g] => Place::Timetable(id(g)?),
            ["workshop-management", "archive"] => Place::WorkshopArchive,
            ["workshop-management", w] => Place::Draft(id(w)?),
            ["workshop-management", w, "manage"] => Place::Managed(id(w)?),
            ["workshop-management", w, "applications"] => Place::Applications(id(w)?),
            ["workshop-management", w, "results"] => Place::Results(id(w)?),
            ["workshop-management", w, "groups"] => Place::Groups(id(w)?),
            ["workshop-management", w, "tasks"] => Place::WorkshopTasks(id(w)?),
            ["workshop-management", w, "tasks", t] => Place::HandIns(id(w)?, id(t)?),
            ["workshop-management", w, "check-in"] => Place::CheckIn(id(w)?),
            ["workshop-management", w, "scan"] => Place::Scan(id(w)?),
            ["workshop-management", w, "attendance"] => Place::Attendance(id(w)?),
            ["workshop-management", w, "message"] => Place::Message(id(w)?),
            ["workshop-management", w, "reminders"] => Place::Reminders(id(w)?),
            ["workshop-management", w, "team"] => Place::Team(id(w)?),
            ["workshop-management", w, "activity"] => Place::Activity(id(w)?),
            ["workshop-management", w, "coming"] => Place::Coming(id(w)?),
            ["workshop-management", w, "email"] => Place::EmailPeople(id(w)?),
            ["workshop-management", w, "certificate"] => Place::CertificateDesign(id(w)?),
            ["workshop-management", w, "certificates"] => Place::Certificates(id(w)?),
            [
                "workshop-management",
                w,
                "certificates",
                c,
                how @ ("name" | "edit" | "check-page"),
            ] => Place::OneCertificate(Some(id(w)?), id(c)?, Change::of(how)),
            ["certificates", c, how @ ("name" | "edit" | "check-page")] => {
                Place::OneCertificate(None, id(c)?, Change::of(how))
            }
            ["certificates", "designs"] => Place::Designs,
            ["certificates", "feedback"] => Place::Feedback,
            ["certificates", "standard"] => Place::StandardDesign,
            ["certificates", "new"] => Place::NewDesign,
            ["certificates", d] => Place::Design(id(d)?),
            ["me", "tickets"] => Place::Tickets,
            ["me", "loans"] => Place::MyLoans,
            ["me", "certificates"] => Place::MyCertificates,
            ["me", "certificates", c] => Place::MyCertificate(id(c)?),
            ["me", "pictures"] => Place::MyPictures,
            ["me", "pictures", p] => Place::MyPicture(id(p)?),
            ["me", "schedule"] => Place::MySchedule,
            ["inbox", n] => Place::Note(id(n)?),
            ["meetings", m] => Place::Meeting(id(m)?),
            ["tasks", "club"] => Place::ClubTickets,
            ["tasks", t] => Place::Task(id(t)?),
            ["me", "card"] => Place::Card,
            ["me", "edit"] => Place::EditMe,
            ["media", "all"] => Place::AllPictures,
            ["media", "folders"] => Place::Folders,
            ["media", "hidden"] => Place::HiddenPictures,
            ["media", "review"] => Place::Review,
            ["media", "upload"] => Place::Upload,
            ["media", "picture", p] => Place::Picture(id(p)?),
            ["media", a] => Place::Album(id(a)?),
            ["logistics", "categories"] => Place::ItemCategories,
            ["logistics", "file"] => Place::StockSheet,
            ["logistics", "file", f] => Place::StockFile(id(f)?),
            ["logistics", "components"] => Place::PublicComponents,
            ["logistics", "loans"] => Place::Loans,
            ["logistics", "borrower", b] => Place::Borrower(id(b)?),
            ["logistics", i] => Place::Item(id(i)?),
            _ => return None,
        })
    }

    pub fn path(&self) -> String {
        match self {
            Place::Section(key) => {
                let at = SECTIONS
                    .iter()
                    .find(|(k, _)| k == key)
                    .map_or(*key, |(_, a)| a);
                format!("/{at}")
            }
            Place::Workshop(w) => format!("/w/{w}"),
            Place::WorkshopPictures(w) => format!("/w/{w}/pictures"),
            Place::Learning(w, at) => format!("/w/{w}/learn{}", at.path()),
            Place::Profile(id) => format!("/u/{id}"),
            Place::Person(id) => format!("/people/{id}"),
            Place::Contact(id) => format!("/contacts/{id}"),
            Place::Paper(id) => format!("/secretary/{id}"),
            Place::Timetable(g) => format!("/timetables/{g}"),
            Place::YearCalendar => "/timetables/year".into(),
            Place::WhoIsFree => "/timetables/free".into(),
            Place::Draft(id) => format!("/workshop-management/{id}"),
            Place::Managed(id) => format!("/workshop-management/{id}/manage"),
            Place::Applications(id) => format!("/workshop-management/{id}/applications"),
            Place::CheckIn(id) => format!("/workshop-management/{id}/check-in"),
            Place::Scan(id) => format!("/workshop-management/{id}/scan"),
            Place::Attendance(id) => format!("/workshop-management/{id}/attendance"),
            Place::Message(id) => format!("/workshop-management/{id}/message"),
            Place::Reminders(id) => format!("/workshop-management/{id}/reminders"),
            Place::Team(id) => format!("/workshop-management/{id}/team"),
            Place::Activity(id) => format!("/workshop-management/{id}/activity"),
            Place::Coming(id) => format!("/workshop-management/{id}/coming"),
            Place::EmailPeople(id) => format!("/workshop-management/{id}/email"),
            Place::Results(id) => format!("/workshop-management/{id}/results"),
            Place::Groups(id) => format!("/workshop-management/{id}/groups"),
            Place::WorkshopTasks(id) => format!("/workshop-management/{id}/tasks"),
            Place::HandIns(id, t) => format!("/workshop-management/{id}/tasks/{t}"),
            Place::CertificateDesign(id) => format!("/workshop-management/{id}/certificate"),
            Place::Certificates(id) => format!("/workshop-management/{id}/certificates"),
            Place::Design(id) => format!("/certificates/{id}"),
            Place::OneCertificate(w, c, how) => {
                let how = how.word();
                match w {
                    Some(w) => format!("/workshop-management/{w}/certificates/{c}/{how}"),
                    None => format!("/certificates/{c}/{how}"),
                }
            }
            Place::Designs => "/certificates/designs".into(),
            Place::Feedback => "/certificates/feedback".into(),
            Place::StandardDesign => "/certificates/standard".into(),
            Place::NewDesign => "/certificates/new".into(),
            Place::WorkshopArchive => "/workshop-management/archive".into(),
            Place::Album(id) => format!("/media/{id}"),
            Place::AllPictures => "/media/all".into(),
            Place::Folders => "/media/folders".into(),
            Place::HiddenPictures => "/media/hidden".into(),
            Place::Review => "/media/review".into(),
            Place::Upload => "/media/upload".into(),
            Place::Picture(id) => format!("/media/picture/{id}"),
            Place::Item(id) => format!("/logistics/{id}"),
            Place::ItemCategories => "/logistics/categories".into(),
            Place::StockSheet => "/logistics/file".into(),
            Place::StockFile(id) => format!("/logistics/file/{id}"),
            Place::Components => "/club/components".into(),
            Place::ComponentsManage => "/club/components/manage".into(),
            Place::PublicComponents => "/logistics/components".into(),
            Place::Loans => "/logistics/loans".into(),
            Place::Borrower(id) => format!("/logistics/borrower/{id}"),
            Place::MyLoans => "/me/loans".into(),
            Place::MyCertificates => "/me/certificates".into(),
            Place::MyCertificate(id) => format!("/me/certificates/{id}"),
            Place::Tickets => "/me/tickets".into(),
            Place::MyPictures => "/me/pictures".into(),
            Place::MyPicture(id) => format!("/me/pictures/{id}"),
            Place::MySchedule => "/me/schedule".into(),
            Place::Note(id) => format!("/inbox/{id}"),
            Place::TicketRules => "/people/tickets".into(),
            Place::Inactive => "/people/inactive".into(),
            Place::Badges => "/people/badges".into(),
            Place::RecapAdmin => "/people/recap".into(),
            Place::MyBadges => "/me/badges".into(),
            Place::MyRecap(y) => format!("/me/year/{y}"),
            Place::ProjectRequests => "/projects/requests".into(),
            Place::Project(id) => format!("/projects/{id}"),
            Place::ProjectSpace(id) => format!("/projects/{id}/space"),
            Place::ProjectTask(p, t) => format!("/projects/{p}/tasks/{t}"),
            Place::MyProject => "/projects/mine".into(),
            Place::Meetings => "/meetings".into(),
            Place::Meeting(id) => format!("/meetings/{id}"),
            Place::Tasks => "/tasks".into(),
            Place::ClubTickets => "/tasks/club".into(),
            Place::Task(id) => format!("/tasks/{id}"),
            Place::Card => "/me/card".into(),
            Place::EditMe => "/me/edit".into(),
            Place::LogIn => "/log-in".into(),
            Place::CreateAccount => "/create-account".into(),
            Place::Forgot => "/forgot-password".into(),
            Place::Search => "/search".into(),
            Place::Terms => "/terms".into(),
            Place::Alumni => "/club/alumni".into(),
            Place::PastBoards => "/club/boards".into(),
            Place::About => "/club/about".into(),
            Place::Achievements => "/club/achievements".into(),
            Place::Achievement(a) => format!("/club/achievements/{a}"),
            Place::Members => "/club/members".into(),
            Place::News => "/club/news".into(),
            Place::Calendar => "/club/calendar".into(),
            Place::MemberWorks => "/club/members-projects".into(),
            Place::MemberWork(a) => format!("/club/members-projects/{a}"),
            Place::Guide(None) => "/club/guide".into(),
            Place::Guide(Some(p)) => format!("/club/guide/{p}"),
            Place::DeleteAccount => "/delete-account".into(),
        }
    }

    /// The Manage tool it is in: only its power opens it.
    pub fn tool(&self) -> Option<Tool> {
        match self {
            Place::Section(key) => Tool::ALL.into_iter().find(|t| t.key() == *key),
            Place::Person(_)
            | Place::TicketRules
            | Place::Inactive
            | Place::Badges
            | Place::RecapAdmin => Some(Tool::People),
            Place::Contact(_) => Some(Tool::Contacts),
            Place::Paper(_) => Some(Tool::OfficialPapers),
            Place::Design(_)
            | Place::StandardDesign
            | Place::NewDesign
            | Place::Designs
            | Place::Feedback
            | Place::OneCertificate(None, ..) => Some(Tool::Certificates),
            Place::Draft(_)
            | Place::Managed(_)
            | Place::Applications(_)
            | Place::Results(_)
            | Place::Groups(_)
            | Place::WorkshopTasks(_)
            | Place::HandIns(..)
            | Place::CheckIn(_)
            | Place::Scan(_)
            | Place::Attendance(_)
            | Place::Message(_)
            | Place::Reminders(_)
            | Place::Team(_)
            | Place::Activity(_)
            | Place::Coming(_)
            | Place::EmailPeople(_)
            | Place::CertificateDesign(_)
            | Place::Certificates(_)
            | Place::OneCertificate(Some(_), ..)
            | Place::WorkshopArchive => Some(Tool::WorkshopManagement),
            Place::Timetable(_) | Place::YearCalendar | Place::WhoIsFree => Some(Tool::Timetables),
            Place::Album(_)
            | Place::AllPictures
            | Place::Folders
            | Place::HiddenPictures
            | Place::Review
            | Place::Upload
            | Place::Picture(_) => Some(Tool::Media),
            Place::Item(_)
            | Place::ItemCategories
            | Place::StockSheet
            | Place::StockFile(_)
            | Place::PublicComponents
            | Place::Loans
            | Place::Borrower(_) => Some(Tool::Logistics),
            _ => None,
        }
    }

    /// Asks to log in first.
    pub fn needs_account(&self) -> bool {
        self.tool().is_some()
            || matches!(
                self,
                Place::Profile(_)
                    | Place::Learning(..)
                    | Place::Components
                    | Place::ComponentsManage
                    | Place::PastBoards
                    | Place::Members
                    | Place::Calendar
                    | Place::Tickets
                    | Place::MyPictures
                    | Place::MyLoans
                    | Place::MyCertificates
                    | Place::MyBadges
                    | Place::MyRecap(_)
                    | Place::MyCertificate(_)
                    | Place::MyPicture(_)
                    | Place::MySchedule
                    | Place::Note(_)
                    | Place::ProjectRequests
                    | Place::ProjectSpace(_)
                    | Place::ProjectTask(..)
                    | Place::MyProject
                    | Place::Meetings
                    | Place::Meeting(_)
                    | Place::Tasks
                    | Place::ClubTickets
                    | Place::Task(_)
                    | Place::Card
                    | Place::EditMe
                    | Place::DeleteAccount
                    | Place::Section("manage" | "inbox")
            )
    }
}

/// The year a club year starts in, "2026".
fn club_year(typed: &str) -> Option<i32> {
    typed.parse().ok().filter(|y| (2010..=2100).contains(y))
}

/// The app's own address, for links: this page's on the web, the web version's elsewhere.
pub fn origin() -> String {
    if crate::screens::shell::is_web() {
        leptos::prelude::window()
            .location()
            .origin()
            .unwrap_or_default()
    } else {
        "https://app.wameedh.tech".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_place_has_its_address() {
        let id = || "0199b2c4-7d1e-7000-8000-00000000a1b2".to_string();
        let mut all: Vec<Place> = SECTIONS.iter().map(|(k, _)| Place::Section(k)).collect();
        all.extend([
            Place::Workshop("embedded-systems".into()),
            Place::WorkshopPictures("embedded-systems".into()),
            Place::Learning(id(), Learn::Space),
            Place::Learning(id(), Learn::Session(id())),
            Place::Learning(id(), Learn::Task(id())),
            Place::Learning(id(), Learn::HandIns(id())),
            Place::Learning(id(), Learn::HandIn(id(), id())),
            Place::Learning(id(), Learn::Team(id())),
            Place::Learning(id(), Learn::MyTeam(id())),
            Place::Learning(id(), Learn::MyGroup(id())),
            Place::Learning(id(), Learn::Person(id())),
            Place::Profile(id()),
            Place::Person(id()),
            Place::Contact(id()),
            Place::Paper(id()),
            Place::Timetable("l3-2".into()),
            Place::YearCalendar,
            Place::Draft(id()),
            Place::Managed(id()),
            Place::Applications(id()),
            Place::Results(id()),
            Place::Groups(id()),
            Place::WorkshopTasks(id()),
            Place::HandIns(id(), id()),
            Place::CheckIn(id()),
            Place::Scan(id()),
            Place::Attendance(id()),
            Place::Message(id()),
            Place::Reminders(id()),
            Place::Team(id()),
            Place::Activity(id()),
            Place::Coming(id()),
            Place::EmailPeople(id()),
            Place::CertificateDesign(id()),
            Place::Certificates(id()),
            Place::OneCertificate(Some(id()), id(), Change::Name),
            Place::OneCertificate(Some(id()), id(), Change::CheckPage),
            Place::OneCertificate(None, id(), Change::Everything),
            Place::OneCertificate(None, id(), Change::CheckPage),
            Place::Designs,
            Place::Feedback,
            Place::Design(id()),
            Place::StandardDesign,
            Place::NewDesign,
            Place::WorkshopArchive,
            Place::Album(id()),
            Place::AllPictures,
            Place::Folders,
            Place::HiddenPictures,
            Place::Review,
            Place::Upload,
            Place::Picture(id()),
            Place::Item(id()),
            Place::ItemCategories,
            Place::Components,
            Place::ComponentsManage,
            Place::PublicComponents,
            Place::Loans,
            Place::Borrower(id()),
            Place::StockSheet,
            Place::StockFile(id()),
            Place::MyLoans,
            Place::MyCertificates,
            Place::MyCertificate(id()),
            Place::Tickets,
            Place::MyPictures,
            Place::MyPicture(id()),
            Place::MySchedule,
            Place::Note(id()),
            Place::ProjectRequests,
            Place::Project(id()),
            Place::ProjectSpace(id()),
            Place::ProjectTask(id(), id()),
            Place::MyProject,
            Place::Meetings,
            Place::Meeting(id()),
            Place::Tasks,
            Place::ClubTickets,
            Place::Task(id()),
            Place::TicketRules,
            Place::Inactive,
            Place::Badges,
            Place::RecapAdmin,
            Place::MyBadges,
            Place::MyRecap(2026),
            Place::Card,
            Place::EditMe,
            Place::LogIn,
            Place::CreateAccount,
            Place::Forgot,
            Place::Search,
            Place::Terms,
            Place::Alumni,
            Place::PastBoards,
            Place::About,
            Place::Achievements,
            Place::Achievement(id()),
            Place::MemberWorks,
            Place::MemberWork(id()),
            Place::Members,
            Place::News,
            Place::Calendar,
            Place::Guide(None),
            Place::Guide(Some("when")),
            Place::DeleteAccount,
        ]);
        for p in all {
            assert_eq!(Place::at(&p.path()), Some(p));
        }
    }

    #[test]
    fn nothing_there() {
        for path in ["/nope", "/w", "/media/a/b", "/w/<x>", "/people/a/b"] {
            assert_eq!(Place::at(path), None, "{path}");
        }
        assert_eq!(Place::at("/"), Some(Place::Section("workshops")));
        assert_eq!(Place::at("/media/"), Some(Place::Section("media")));
    }

    #[test]
    fn tools_need_their_power() {
        assert_eq!(Place::Section("media").tool(), Some(Tool::Media));
        assert!(Place::Section("audit").needs_account());
        assert!(!Place::Workshop("x".into()).needs_account());
        assert!(!Place::Section("me").needs_account());
    }
}
