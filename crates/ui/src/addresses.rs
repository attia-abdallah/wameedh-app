//! The web version's addresses (abdallah, 23 Dec): every section, workshop, album, person and
//! draft has its own, so a link opens it, Back goes back and a reload stays. Anything else is
//! P0.03, "This page has a cold solder joint" (W-404).

use crate::screens::shell::Tool;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Place {
    /// A sidebar section or a tab, by its key: "workshops", "me", "media"…
    Section(&'static str),
    /// A workshop's page, by its address's end or its id.
    Workshop(String),
    /// Its pictures.
    WorkshopPictures(String),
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
    /// Its groups and teams.
    Groups(String),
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
    Card,
    EditMe,
    LogIn,
    CreateAccount,
    Forgot,
    Search,
    Terms,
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
            ["delete-account"] => Place::DeleteAccount,
            [one] => Place::Section(SECTIONS.iter().find(|(_, a)| a == one)?.0),
            ["w" | "workshops", w] => Place::Workshop(id(w)?),
            ["w" | "workshops", w, "pictures"] => Place::WorkshopPictures(id(w)?),
            ["club", "components"] => Place::Components,
            ["club", "components", "manage"] => Place::ComponentsManage,
            ["u", u] => Place::Profile(id(u)?),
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
            ["me", "tickets"] => Place::Tickets,
            ["me", "loans"] => Place::MyLoans,
            ["me", "pictures"] => Place::MyPictures,
            ["me", "pictures", p] => Place::MyPicture(id(p)?),
            ["me", "schedule"] => Place::MySchedule,
            ["inbox", n] => Place::Note(id(n)?),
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
            Place::Results(id) => format!("/workshop-management/{id}/results"),
            Place::Groups(id) => format!("/workshop-management/{id}/groups"),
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
            Place::Tickets => "/me/tickets".into(),
            Place::MyPictures => "/me/pictures".into(),
            Place::MyPicture(id) => format!("/me/pictures/{id}"),
            Place::MySchedule => "/me/schedule".into(),
            Place::Note(id) => format!("/inbox/{id}"),
            Place::Card => "/me/card".into(),
            Place::EditMe => "/me/edit".into(),
            Place::LogIn => "/log-in".into(),
            Place::CreateAccount => "/create-account".into(),
            Place::Forgot => "/forgot-password".into(),
            Place::Search => "/search".into(),
            Place::Terms => "/terms".into(),
            Place::DeleteAccount => "/delete-account".into(),
        }
    }

    /// The Manage tool it is in: only its power opens it.
    pub fn tool(&self) -> Option<Tool> {
        match self {
            Place::Section(key) => Tool::ALL.into_iter().find(|t| t.key() == *key),
            Place::Person(_) => Some(Tool::People),
            Place::Contact(_) => Some(Tool::Contacts),
            Place::Paper(_) => Some(Tool::OfficialPapers),
            Place::Draft(_)
            | Place::Managed(_)
            | Place::Applications(_)
            | Place::Results(_)
            | Place::Groups(_)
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
                    | Place::Components
                    | Place::ComponentsManage
                    | Place::Tickets
                    | Place::MyPictures
                    | Place::MyLoans
                    | Place::MyPicture(_)
                    | Place::MySchedule
                    | Place::Note(_)
                    | Place::Card
                    | Place::EditMe
                    | Place::DeleteAccount
                    | Place::Section("manage" | "inbox")
            )
    }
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
            Place::Tickets,
            Place::MyPictures,
            Place::MyPicture(id()),
            Place::MySchedule,
            Place::Note(id()),
            Place::Card,
            Place::EditMe,
            Place::LogIn,
            Place::CreateAccount,
            Place::Forgot,
            Place::Search,
            Place::Terms,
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
