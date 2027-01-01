//! The web version's addresses: what is open has its own, and an address opens what it names.

use super::account_pages;
use super::certificate_one::One;
use super::certificates::About;
use super::club;
use super::contacts;
use super::editor;
use super::logistics::Page;
use super::media;
use super::people;
use super::push;
use super::workshops;
use super::{Nav, Route, Sections};
use crate::addresses::{Learn, Place};
use crate::screens::club::ClubPage;
use crate::screens::door::View;
use crate::screens::inbox::Opens;
use crate::screens::media::{MediaState, MediaView};
use crate::screens::projects::Beside;
use crate::screens::shell::{TabId, Tool, is_web};
use crate::screens::workshop_page::PageState as WpgState;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub found_again: Callback<()>,
    pub lost: RwSignal<bool>,
}

pub fn start(nav: Nav, all: Sections, push: push::Section, start_on_me: bool) -> Section {
    // Before this page's own listener for Back, further down.
    crate::shared::leaving::hear_back();
    let Nav {
        account,
        manage_tools,
        pc,
        pc_section,
        phone_tool,
        route,
        tab,
        ..
    } = nav;
    let workshops::Section {
        open_search,
        open_tickets,
        search,
        wpg_album,
        wpg_from_week,
        wpg_open,
        wpg_state,
        ..
    } = all.workshops;
    let people::Section {
        open_person,
        person_open,
        person_paged,
        ..
    } = all.people;
    let club::Section {
        open_public,
        profile_open,
        profile_paged,
        ..
    } = all.club;
    let contacts::Section {
        contact_open,
        open_contact,
        ..
    } = all.contacts;
    let papers = all.papers;
    let timetables = all.timetables;
    let media::Section {
        fd_leave,
        fd_open,
        md_open,
        md_pick,
        md_state,
        md_view,
        mu_open,
        open_mu,
        open_rv,
        pi,
        rv_open,
        show_pi,
        wpg_album_open,
        ..
    } = all.media;
    let editor::Section {
        open_editor,
        we_open,
        we_first,
        wm_archive,
        ..
    } = all.editor;
    let (applications, managed, results, groups) =
        (all.applications, all.managed, all.results, all.groups);
    let (certificates, confirming) = (all.certificates, all.confirming);
    let door = all.door;
    let (messages, reminders, team) = (all.messages, all.reminders, all.team);
    let (activity, emails, coming) = (all.activity, all.emails, all.coming);
    let (learning, workshop_tasks) = (all.learning, all.workshop_tasks);
    let at_door = |(id, v): (String, View)| match v {
        View::Scan => Place::Scan(id),
        View::Hand => Place::CheckIn(id),
        View::Attendance => Place::Attendance(id),
    };
    let account_pages::Section { open_edit, .. } = all.account_pages;
    let my_pictures = all.my_pictures;
    let schedule = all.schedule;
    let inbox = all.inbox;
    let tasks = all.tasks;
    let meetings = all.meetings;
    let projects = all.projects;
    let web = is_web();
    let address = move || window().location().pathname().unwrap_or_default();
    // An address waiting for its account, its powers or Media's albums.
    let wanted = RwSignal::new(None::<Place>);
    let lost = RwSignal::new(false);
    let to_door = move |id: String, v: View| {
        managed.open_for.run(Some((id.clone(), String::new())));
        door.from_list.set(false);
        door.open_for.run(Some((id, v)));
    };
    // What is open now; none while it isn't known yet, and the address stays.
    let here = Memo::new(move |_| {
        if lost.get() || wanted.with(Option::is_some) {
            return None;
        }
        Some(match route.get() {
            Route::LogIn => Place::LogIn,
            Route::CreateAccount | Route::Verify(_) => Place::CreateAccount,
            Route::Forgot => Place::Forgot,
            Route::Profile | Route::EditProfile => Place::EditMe,
            Route::Settings => Place::Section("settings"),
            Route::Terms => Place::Terms,
            Route::Alumni => Place::Alumni,
            Route::DeleteAccount => Place::DeleteAccount,
            Route::MemberCard => Place::Card,
            Route::Tickets => Place::Tickets,
            Route::MyLoans => Place::MyLoans,
            Route::Learning => {
                let w = learning.open.get()?;
                Place::Learning(
                    w,
                    learning
                        .path
                        .with(|p| p.last().cloned())
                        .unwrap_or(Learn::Space),
                )
            }
            Route::MyCertificates => all
                .my_certificates
                .picked
                .get()
                .map_or(Place::MyCertificates, Place::MyCertificate),
            Route::MyPictures => pi.open.get().map_or(Place::MyPictures, Place::MyPicture),
            Route::MySchedule => Place::MySchedule,
            Route::TicketRules => Place::TicketRules,
            Route::Inactive => Place::Inactive,
            Route::Badges => Place::Badges,
            Route::RecapAdmin | Route::RecapEditor => Place::RecapAdmin,
            Route::MyBadges => Place::MyBadges,
            Route::Recap => Place::MyRecap(all.recap.year.get()),
            Route::Meetings => meetings
                .picked
                .get()
                .map_or(Place::Meetings, Place::Meeting),
            Route::Tasks => match tasks.picked.get() {
                Some(id) => Place::Task(id),
                None if tasks.club.get() => Place::ClubTickets,
                None => Place::Tasks,
            },
            Route::Inbox => match inbox.open.get() {
                Some(id) if !pc.get() => Place::Note(id),
                _ => Place::Section("inbox"),
            },
            Route::Search => Place::Search,
            Route::Tabs => {
                let on_pc = pc.get();
                let key = if on_pc {
                    pc_section.get()
                } else {
                    match (tab.get(), phone_tool.get()) {
                        (TabId::Manage, Some(t)) => t.key(),
                        (TabId::Manage, None) => "manage",
                        (TabId::Workshops, _) => "workshops",
                        (TabId::Projects, _) => "projects",
                        (TabId::Club, _) => "club",
                        (TabId::Me, _) => "me",
                    }
                };
                if let Some(id) = profile_open
                    .get()
                    .filter(|_| profile_paged.get() && (!on_pc || key == "club"))
                {
                    return Some(Place::Profile(id));
                }
                match key {
                    "projects" => match projects.beside.get() {
                        Beside::List => Place::Section(key),
                        Beside::Project(id) => Place::Project(id),
                        Beside::Requests => Place::ProjectRequests,
                        Beside::Space(id) => Place::ProjectSpace(id),
                        Beside::Task(p, t) => Place::ProjectTask(p, t),
                        Beside::Mine => Place::MyProject,
                    },
                    "workshops" => match (wpg_open.get(), wpg_state.get()) {
                        (None, _) => Place::Section(key),
                        (Some(_), WpgState::Loading) => return None,
                        (Some(id), WpgState::Ready(p)) => {
                            let w = p.slug.unwrap_or(id);
                            if wpg_album_open.get() {
                                Place::WorkshopPictures(w)
                            } else {
                                Place::Workshop(w)
                            }
                        }
                        (Some(id), _) => Place::Workshop(id),
                    },
                    "people" => person_open
                        .get()
                        .filter(|_| person_paged.get())
                        .map_or(Place::Section(key), Place::Person),
                    "contacts" => contact_open
                        .get()
                        .map_or(Place::Section(key), Place::Contact),
                    "papers" => papers
                        .paper_open
                        .get()
                        .map_or(Place::Section(key), Place::Paper),
                    "timetables" => timetables.place.get().unwrap_or(Place::Section(key)),
                    "workshop-management" => emails
                        .open
                        .get()
                        .map(Place::EmailPeople)
                        .or_else(|| {
                            workshop_tasks
                                .open
                                .get()
                                .map(|w| match workshop_tasks.task.get() {
                                    Some(t) => Place::HandIns(w, t),
                                    None => Place::WorkshopTasks(w),
                                })
                        })
                        .or_else(|| results.open.get().map(Place::Results))
                        .or_else(|| applications.open.get().map(Place::Applications))
                        .or_else(|| we_open.get().map(|(id, _)| Place::Draft(id)))
                        .or_else(|| groups.open.get().map(Place::Groups))
                        .or_else(|| {
                            certificates.open.get().and_then(|o| match o {
                                About::Workshop(w) => Some(Place::CertificateDesign(w)),
                                _ => None,
                            })
                        })
                        .or_else(|| {
                            door.open
                                .get()
                                .filter(|_| !door.from_list.get())
                                .map(at_door)
                        })
                        .or_else(|| {
                            let o = all.certificate_one.open.get()?;
                            o.workshop.as_ref()?;
                            Some(Place::OneCertificate(o.workshop, o.id, o.change))
                        })
                        .or_else(|| confirming.open.get().map(Place::Certificates))
                        .or_else(|| messages.open.get().map(Place::Message))
                        .or_else(|| reminders.open.get().map(Place::Reminders))
                        .or_else(|| team.open.get().map(Place::Team))
                        .or_else(|| activity.open.get().map(Place::Activity))
                        .or_else(|| coming.open.get().map(Place::Coming))
                        .or_else(|| managed.open.get().map(|(id, _)| Place::Managed(id)))
                        .or_else(|| wm_archive.get().then_some(Place::WorkshopArchive))
                        .unwrap_or(Place::Section(key)),
                    "media" => {
                        if mu_open.get() {
                            Place::Upload
                        } else if rv_open.with(Option::is_some) {
                            Place::Review
                        } else if let Some(id) = pi.open.get() {
                            Place::Picture(id)
                        } else if md_view.get() == MediaView::All {
                            Place::AllPictures
                        } else if md_view.get() == MediaView::Hidden {
                            Place::HiddenPictures
                        } else if let Some(a) = md_open.get() {
                            Place::Album(a.id)
                        } else if fd_open.get() {
                            Place::Folders
                        } else {
                            Place::Section(key)
                        }
                    }
                    "logistics" => match all.logistics.page.get() {
                        Page::Inventory => Place::Section(key),
                        Page::Item(id) => Place::Item(id),
                        Page::Categories => Place::ItemCategories,
                        Page::File(None) => Place::StockSheet,
                        Page::File(Some(id)) => Place::StockFile(id),
                        Page::Components => Place::PublicComponents,
                        Page::Loans => Place::Loans,
                        Page::Borrower(id) => Place::Borrower(id),
                    },
                    "club" => match all.logistics.components.open.get() {
                        Some(false) => Place::Components,
                        Some(true) => Place::ComponentsManage,
                        None => match all.club_home.page.get() {
                            // On PC a result opens beside the list as it is.
                            ClubPage::List => all
                                .achievements
                                .one
                                .get()
                                .map_or(Place::Section(key), Place::Achievement),
                            ClubPage::Boards => Place::PastBoards,
                            ClubPage::About => Place::About,
                            ClubPage::Members => Place::Members,
                            ClubPage::News => Place::News,
                            ClubPage::Calendar => Place::Calendar,
                            ClubPage::Achievements => all
                                .achievements
                                .one
                                .get()
                                .map_or(Place::Achievements, Place::Achievement),
                            ClubPage::MemberWorks => all
                                .achievements
                                .one
                                .get()
                                .map_or(Place::MemberWorks, Place::MemberWork),
                            ClubPage::Guide(p) => Place::Guide(p),
                        },
                    },
                    "certificates" => match certificates.open.get() {
                        _ if all.certificate_one.open.with(Option::is_some) => {
                            let o = all.certificate_one.open.get()?;
                            Place::OneCertificate(None, o.id, o.change)
                        }
                        Some(About::Design(id)) => Place::Design(id),
                        Some(About::Standard) => Place::StandardDesign,
                        Some(About::New) => Place::NewDesign,
                        None => match all.all_certificates.beside.get() {
                            Some("designs") => Place::Designs,
                            Some(_) => Place::Feedback,
                            None => Place::Section(key),
                        },
                        _ => Place::Section(key),
                    },
                    _ => Place::Section(key),
                }
            }
        })
    });
    // Set while an address opens something: what it changes isn't a new step for Back.
    let arriving = StoredValue::new(true);
    let write_address = move |path: &str, step: bool| {
        if let Ok(h) = window().history() {
            let null = wasm_bindgen::JsValue::NULL;
            let _ = if step {
                h.push_state_with_url(&null, "", Some(path))
            } else {
                h.replace_state_with_url(&null, "", Some(path))
            };
        }
    };
    Effect::new(move |_| {
        let Some(place) = here.get().filter(|_| web) else {
            return;
        };
        let (path, now) = (place.path(), address());
        if path == now {
            return;
        }
        // Media opens on its first album on PC, and the next picture isn't a step either.
        let same = now == "/"
            || now == "/media" && pc.get_untracked()
            || matches!(
                (&place, Place::at(&now)),
                (Place::Picture(_), Some(Place::Picture(_)))
                    | (Place::MyPicture(_), Some(Place::MyPicture(_)))
                    | (Place::MyCertificate(_), Some(Place::MyCertificate(_)))
            );
        write_address(&path, !(same || arriving.get_value()));
    });
    // The search and its filters stay in the address (P1.02): a reload, a shared link or Back
    // from a workshop finds the same list. Typing isn't a step for Back.
    Effect::new(move |_| {
        let asked = search.address();
        if !web || here.get() != Some(Place::Search) || address() != "/search" {
            return;
        }
        if window().location().search().unwrap_or_default() != asked {
            write_address(&format!("/search{asked}"), false);
        }
    });
    let open_section = move |key: &'static str| {
        route.set(Route::Tabs);
        if pc.get_untracked() {
            // Phone's Manage has no page of its own here: the sidebar is it.
            let key = if key == "manage" { "workshops" } else { key };
            if pc_section.get_untracked() != key {
                pc_section.set(key);
            }
            return None;
        }
        let (to, tool) = match key {
            "workshops" => (TabId::Workshops, None),
            "projects" => (TabId::Projects, None),
            "club" => (TabId::Club, None),
            "me" => (TabId::Me, None),
            "inbox" => {
                route.set(Route::Inbox);
                return None;
            }
            "settings" => {
                route.set(Route::Settings);
                return None;
            }
            _ => (
                TabId::Manage,
                Tool::ALL.into_iter().find(|t| t.key() == key),
            ),
        };
        if tab.get_untracked() != to {
            tab.set(to);
        }
        if tool.is_none() && phone_tool.get_untracked().is_some() {
            phone_tool.set(None);
        }
        tool
    };
    // The workshop's page open now is this one, by its id or its address's end.
    let wpg_is = move |w: &str| {
        wpg_open.with_untracked(|o| o.as_deref() == Some(w))
            || wpg_open.with_untracked(Option::is_some)
                && wpg_state.with_untracked(
                    |s| matches!(s, WpgState::Ready(p) if p.slug.as_deref() == Some(w) || p.id == w),
                )
    };
    let open_place = move |place: Place| {
        let pictures = matches!(place, Place::WorkshopPictures(_));
        arriving.set_value(true);
        let section = match &place {
            Place::Section(key) => key,
            Place::Workshop(_) | Place::WorkshopPictures(_) | Place::Learning(..) => "workshops",
            Place::Profile(_)
            | Place::Components
            | Place::ComponentsManage
            | Place::PastBoards
            | Place::About
            | Place::Members
            | Place::News
            | Place::Calendar
            | Place::Achievements
            | Place::Achievement(_)
            | Place::MemberWorks
            | Place::MemberWork(_)
            | Place::Guide(_)
            | Place::Alumni => "club",
            Place::Project(_)
            | Place::ProjectRequests
            | Place::ProjectSpace(_)
            | Place::ProjectTask(..)
            | Place::MyProject => "projects",
            Place::Note(_) => "inbox",
            p => p.tool().map_or("me", Tool::key),
        };
        let routed = match &place {
            Place::LogIn => Some(Route::LogIn),
            Place::CreateAccount => Some(Route::CreateAccount),
            Place::Forgot => Some(Route::Forgot),
            Place::Terms => Some(Route::Terms),
            Place::Alumni => Some(Route::Alumni),
            Place::Card => Some(Route::MemberCard),
            Place::DeleteAccount => Some(Route::DeleteAccount),
            _ => None,
        };
        match (&place, routed) {
            (Place::Search, _) => {
                let kept = window().location().search().unwrap_or_default();
                open_search.run(());
                search.ask_again(&kept);
            }
            (_, Some(r)) => route.set(r),
            _ => {
                let tool = open_section(section);
                // Choosing a section closes what was open in it, a moment later: then the
                // place itself opens.
                set_timeout(
                    move || {
                        if tool.is_some() && phone_tool.get_untracked() != tool {
                            phone_tool.set(tool);
                        }
                        set_timeout(
                            move || {
                                if !matches!(place, Place::Workshop(_) | Place::WorkshopPictures(_))
                                {
                                    wpg_open.set(None);
                                }
                                if !matches!(place, Place::Profile(_)) {
                                    profile_open.set(None);
                                }
                                if !matches!(place, Place::Person(_)) {
                                    person_open.set(None);
                                }
                                if !matches!(place, Place::Contact(_)) {
                                    open_contact.run(None);
                                }
                                if !matches!(place, Place::Paper(_)) {
                                    papers.open_paper.run(None);
                                }
                                if !matches!(place, Place::EmailPeople(_)) {
                                    emails.open_for.run(None);
                                }
                                if !matches!(place, Place::WorkshopTasks(_) | Place::HandIns(..)) {
                                    workshop_tasks.open_for.run(None);
                                }
                                if !matches!(place, Place::Activity(_)) {
                                    activity.open_for.run(None);
                                }
                                if !matches!(place, Place::Coming(_)) {
                                    coming.open_for.run(None);
                                }
                                let under = matches!(&place, Place::Results(w)
                                    if applications.open.with_untracked(|o| o.as_ref() == Some(w)));
                                if !under
                                    && !matches!(
                                        place,
                                        Place::Applications(_) | Place::EmailPeople(_)
                                    )
                                {
                                    applications.open_for.run(None);
                                }
                                if !matches!(place, Place::Results(_)) {
                                    results.open_for.run(None);
                                }
                                if !matches!(place, Place::Groups(_)) {
                                    groups.open_for.run(None);
                                }
                                if !matches!(place, Place::Message(_)) {
                                    messages.open_for.run(None);
                                }
                                if !matches!(place, Place::OneCertificate(..)) {
                                    all.certificate_one.open_for.run(None);
                                }
                                if place == Place::Section("certificates") {
                                    all.all_certificates.view.set("all".into());
                                }
                                if !matches!(
                                    place,
                                    Place::Certificates(_) | Place::OneCertificate(Some(_), ..)
                                ) {
                                    confirming.open_for.run(None);
                                }
                                if !matches!(place, Place::Team(_)) {
                                    team.open_for.run(None);
                                }
                                if !matches!(place, Place::Reminders(_)) {
                                    reminders.open_for.run(None);
                                }
                                if !matches!(
                                    place,
                                    Place::CheckIn(_) | Place::Scan(_) | Place::Attendance(_)
                                ) {
                                    door.open_for.run(None);
                                }
                                if !matches!(
                                    place,
                                    Place::CertificateDesign(_)
                                        | Place::Design(_)
                                        | Place::StandardDesign
                                        | Place::NewDesign
                                ) {
                                    certificates.open_for.run(None);
                                }
                                if !matches!(
                                    place,
                                    Place::Draft(_)
                                        | Place::Applications(_)
                                        | Place::Results(_)
                                        | Place::Groups(_)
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
                                        | Place::WorkshopTasks(_)
                                        | Place::HandIns(..)
                                        | Place::Managed(_)
                                ) {
                                    managed.open_for.run(None);
                                }
                                timetables.go.run(place.clone());
                                if place == Place::Section("inbox") {
                                    inbox.close.run(());
                                }
                                if !matches!(place, Place::Draft(_)) {
                                    we_open.set(None);
                                    wm_archive.set(place == Place::WorkshopArchive);
                                }
                                all.club_home.open.run(match &place {
                                    Place::PastBoards => ClubPage::Boards,
                                    Place::About => ClubPage::About,
                                    Place::Members => ClubPage::Members,
                                    Place::News => ClubPage::News,
                                    Place::Calendar => ClubPage::Calendar,
                                    Place::Guide(p) => ClubPage::Guide(*p),
                                    Place::Achievements | Place::Achievement(_) => {
                                        ClubPage::Achievements
                                    }
                                    Place::MemberWorks | Place::MemberWork(_) => {
                                        ClubPage::MemberWorks
                                    }
                                    _ => ClubPage::List,
                                });
                                if let Place::Achievement(id) | Place::MemberWork(id) = &place {
                                    all.achievements.one.set(Some(id.clone()));
                                }
                                all.logistics.components.open.set(match &place {
                                    Place::Components => Some(false),
                                    Place::ComponentsManage => Some(true),
                                    _ => None,
                                });
                                all.logistics.page.set(match &place {
                                    Place::Item(id) => Page::Item(id.clone()),
                                    Place::ItemCategories => Page::Categories,
                                    Place::StockSheet => Page::File(None),
                                    Place::StockFile(id) => Page::File(Some(id.clone())),
                                    Place::PublicComponents => Page::Components,
                                    Place::Loans => Page::Loans,
                                    Place::Borrower(id) => Page::Borrower(id.clone()),
                                    _ => Page::Inventory,
                                });
                                if place.tool() == Some(Tool::Media) {
                                    mu_open.set(place == Place::Upload);
                                    rv_open.set(None);
                                    if !matches!(place, Place::Picture(_)) {
                                        pi.open.set(None);
                                    }
                                    md_view.set(match place {
                                        Place::AllPictures => MediaView::All,
                                        Place::HiddenPictures => MediaView::Hidden,
                                        // Coming from All to one of its pictures keeps All behind it.
                                        Place::Picture(_) => md_view.get_untracked(),
                                        _ => MediaView::Albums,
                                    });
                                    if place == Place::Folders {
                                        fd_open.set(true);
                                        md_open.set(None);
                                    }
                                    if place == Place::Section("media") {
                                        if fd_open.get_untracked() {
                                            fd_leave.run(());
                                        }
                                        if !pc.get_untracked() {
                                            md_open.set(None);
                                        }
                                    }
                                }
                                match place {
                                    // Its pictures and back are the same page: it isn't read again.
                                    Place::Workshop(w) | Place::WorkshopPictures(w) => {
                                        if !wpg_is(&w) {
                                            wpg_from_week.run(w);
                                        }
                                        wpg_album.set(pictures);
                                    }
                                    Place::Profile(id) => open_public.run(id),
                                    Place::Person(id) => open_person.run(id),
                                    Place::Contact(id) => open_contact.run(Some(id)),
                                    Place::Paper(id) => papers.open_paper.run(Some(id)),
                                    Place::Draft(id) => open_editor.run((id, String::new())),
                                    Place::Managed(id) => {
                                        managed.open_for.run(Some((id, String::new())));
                                    }
                                    Place::Applications(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        applications.open_for.run(Some(id));
                                    }
                                    Place::Results(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        results.open_for.run(Some(id));
                                    }
                                    Place::Groups(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        groups.open_for.run(Some(id));
                                    }
                                    Place::Message(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        messages.open_for.run(Some(id));
                                    }
                                    Place::Reminders(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        reminders.open_for.run(Some(id));
                                    }
                                    Place::Activity(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        activity.open_for.run(Some(id));
                                    }
                                    Place::WorkshopTasks(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        workshop_tasks.open_for.run(Some(id));
                                    }
                                    Place::HandIns(id, task) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        workshop_tasks.hand_ins.run((id, task));
                                    }
                                    Place::Learning(id, at) => learning.at.run((id, at)),
                                    Place::Coming(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        coming.open_for.run(Some(id));
                                    }
                                    Place::EmailPeople(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        applications.open_for.run(Some(id.clone()));
                                        emails.open_for.run(Some(id));
                                    }
                                    Place::Team(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        team.open_for.run(Some(id));
                                    }
                                    Place::CheckIn(id) => to_door(id, View::Hand),
                                    Place::Scan(id) => to_door(id, View::Scan),
                                    Place::Attendance(id) => to_door(id, View::Attendance),
                                    Place::CertificateDesign(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        certificates.open_for.run(Some(About::Workshop(id)));
                                    }
                                    Place::Certificates(id) => {
                                        managed.open_for.run(Some((id.clone(), String::new())));
                                        confirming.open_for.run(Some(id));
                                    }
                                    Place::OneCertificate(w, id, change) => {
                                        if let Some(w) = &w {
                                            let named = (w.clone(), String::new());
                                            managed.open_for.run(Some(named));
                                            confirming.open_for.run(Some(w.clone()));
                                        }
                                        all.certificate_one.open_for.run(Some(One {
                                            id,
                                            change,
                                            workshop: w,
                                        }));
                                    }
                                    Place::Designs => {
                                        all.all_certificates.view.set("designs".into());
                                    }
                                    Place::Feedback => {
                                        all.all_certificates.view.set("feedback".into());
                                    }
                                    Place::Design(id) => {
                                        certificates.open_for.run(Some(About::Design(id)));
                                    }
                                    Place::StandardDesign => {
                                        certificates.open_for.run(Some(About::Standard));
                                    }
                                    Place::NewDesign => {
                                        certificates.open_for.run(Some(About::New));
                                    }
                                    Place::Tickets => open_tickets.run(()),
                                    Place::MyLoans => all.my_loans.open.run(()),
                                    Place::MyCertificates => all.my_certificates.open.run(()),
                                    Place::MyCertificate(id) => {
                                        all.my_certificates.open_one.run(id)
                                    }
                                    Place::MyPictures => my_pictures.open.run(()),
                                    Place::MyPicture(id) => my_pictures.open_one.run(id),
                                    Place::MySchedule => schedule.open.run(()),
                                    Place::Note(id) => inbox.pick.run(id),
                                    Place::TicketRules => all.ticket_rules.open.run(()),
                                    Place::Inactive => all.inactive.open.run(()),
                                    Place::Badges => all.badges.open.run(()),
                                    Place::RecapAdmin => all.recap_admin.open.run(()),
                                    Place::MyBadges => all.my_badges.open.run(()),
                                    Place::MyRecap(y) => all.recap.open_year.run(y),
                                    Place::Project(id) => projects.go.run(Beside::Project(id)),
                                    Place::ProjectRequests => projects.go.run(Beside::Requests),
                                    Place::ProjectSpace(id) => projects.go.run(Beside::Space(id)),
                                    Place::ProjectTask(p, t) => projects.go.run(Beside::Task(p, t)),
                                    Place::MyProject => projects.go.run(Beside::Mine),
                                    Place::Meetings => meetings.open.run(()),
                                    Place::Meeting(id) => meetings.open_one.run(id),
                                    Place::Tasks => tasks.open.run(()),
                                    Place::ClubTickets => tasks.open_club.run(()),
                                    Place::Task(id) => tasks.open_one.run(id),
                                    Place::EditMe => open_edit.run(()),
                                    Place::Upload => open_mu.run(()),
                                    Place::Review => open_rv.run((None, None)),
                                    Place::Picture(id) => show_pi.run(id),
                                    Place::Album(id) => wanted.set(Some(Place::Album(id))),
                                    _ => {}
                                }
                            },
                            std::time::Duration::ZERO,
                        );
                    },
                    std::time::Duration::ZERO,
                );
            }
        }
        set_timeout(
            move || arriving.set_value(false),
            std::time::Duration::from_millis(300),
        );
    };
    // A note's button: its workshop, the reader's own application, or the part to fill. Back
    // comes back to the note.
    // What a ticket is about, or a draft's part in its list, too.
    Effect::new(move |_| {
        let (place, part) = if let Some(to) = inbox.asked.get() {
            match to {
                Opens::Workshop(id) => (Place::Workshop(id), None),
                Opens::Status(id) => {
                    all.workshops.wpg_ask_status.set_value(true);
                    // Read again: the answer is newer than the page.
                    wpg_open.set(None);
                    (Place::Workshop(id), None)
                }
                // The answer opens over the note (P2.11).
                Opens::Answer { session, .. } => {
                    inbox.asked.set(None);
                    all.reminders.answer.run(session);
                    return;
                }
                Opens::Part { workshop, part } => (Place::Draft(workshop), Some(part)),
                Opens::Certificate(id) => (Place::MyCertificate(id), None),
                Opens::Task { workshop, task } => {
                    (Place::Learning(workshop, Learn::Task(task)), None)
                }
                Opens::Team { workshop, team } => {
                    (Place::Learning(workshop, Learn::Team(team)), None)
                }
                Opens::Ticket(id) => (Place::Task(id), None),
                Opens::Meeting(id) => (Place::Meeting(id), None),
                Opens::Project(id) => (Place::Project(id), None),
                Opens::ProjectRequests => (Place::ProjectRequests, None),
                Opens::ProjectSpace(id) => (Place::ProjectSpace(id), None),
                Opens::ProjectTask { project, task } => (Place::ProjectTask(project, task), None),
                Opens::Badges => (Place::MyBadges, None),
                Opens::Pictures => (Place::MyPictures, None),
                Opens::Recap(y) => (Place::MyRecap(y), None),
            }
        } else if let Some((kind, id)) = tasks.about.get() {
            let place = match kind.as_str() {
                "workshop" => Place::Workshop(id),
                "contact" => Place::Contact(id),
                "achievement" => Place::Achievement(id),
                _ => Place::Album(id),
            };
            (place, None)
        } else if let Some((workshop, part)) = tasks.part.get() {
            (Place::Draft(workshop), Some(part))
        } else {
            return;
        };
        inbox.asked.set(None);
        tasks.about.set(None);
        tasks.part.set(None);
        if web {
            write_address(&place.path(), true);
        }
        if let Some(tool) = place.tool()
            && !manage_tools.with_untracked(|l| l.contains(&tool))
        {
            lost.set(true);
            return;
        }
        we_first.set_value(
            part.as_deref()
                .and_then(crate::screens::workshop_editor::opening),
        );
        open_place(place);
    });
    // A pressed notification (P2.15): its note, and its answer over it.
    Effect::new(move |_| {
        let Some(p) = push.pressed.get().filter(|_| account.signed_in()) else {
            return;
        };
        push.pressed.set(None);
        lost.set(false);
        let place = Place::Note(p.note);
        if web {
            write_address(&place.path(), true);
        }
        open_place(place);
        if let Some(answer) = p.answer {
            all.reminders.answer_now.run(answer);
        }
    });
    let go_to = move |path: &str| {
        lost.set(false);
        wanted.set(None);
        match Place::at(path) {
            None => lost.set(true),
            Some(p) if p.needs_account() => wanted.set(Some(p)),
            Some(p) => open_place(p),
        }
    };
    // What was pressed in the calendar, by its address: the way back is there.
    Effect::new(move |_| {
        if let Some(place) = all.calendar.go.get() {
            all.calendar.go.set(None);
            go_to(&place.path());
        }
    });
    // A wanted place opens once its account and its power are known; an album, once Media
    // knows it.
    Effect::new(move |_| {
        let Some(place) = wanted.get() else {
            return;
        };
        if !account.signed_in() {
            if !matches!(
                route.get(),
                Route::LogIn | Route::CreateAccount | Route::Forgot | Route::Verify(_)
            ) {
                route.set(Route::LogIn);
            }
            return;
        }
        if let Some(tool) = place.tool()
            && !manage_tools.with(|l| l.contains(&tool))
        {
            if account.powers_read.get() {
                wanted.set(None);
                lost.set(true);
            }
            return;
        }
        let in_media = pc_section.get() == "media" || phone_tool.get() == Some(Tool::Media);
        match (&place, md_state.get()) {
            (Place::Album(id), MediaState::Ready(h)) if in_media => {
                let folder = h.folders.iter().find(|f| f.id == *id).map(|f| {
                    super::folders::as_album(wameedh_supa::media::Step {
                        id: f.id.clone(),
                        name: f.name.clone(),
                    })
                });
                let card = h.albums.iter().find(|a| a.id == *id).cloned().or(folder);
                arriving.set_value(true);
                wanted.set(None);
                match card {
                    Some(c) => md_pick.run(c),
                    None => lost.set(true),
                }
                set_timeout(
                    move || arriving.set_value(false),
                    std::time::Duration::from_millis(300),
                );
            }
            (Place::Album(_), MediaState::Error(_)) if in_media => wanted.set(None),
            (Place::Album(_), _) if in_media => {}
            (Place::Album(_), _) => {
                if let Some(tool) = open_section("media") {
                    set_timeout(
                        move || phone_tool.set(Some(tool)),
                        std::time::Duration::ZERO,
                    );
                }
            }
            _ => {
                wanted.set(None);
                open_place(place);
            }
        }
    });
    // Leaving Log in without logging in gives up on the address.
    Effect::new(move |was: Option<bool>| {
        let logging = route.with(|r| {
            matches!(
                r,
                Route::LogIn | Route::CreateAccount | Route::Forgot | Route::Verify(_)
            )
        });
        if was == Some(true) && !logging && !account.signed_in() {
            wanted.set(None);
        }
        logging
    });
    if web {
        let first = address();
        // An old profile link.
        let old = window()
            .location()
            .hash()
            .ok()
            .and_then(|h| h.strip_prefix("#/u/").map(|id| format!("/u/{id}")));
        let coming_back = start_on_me || tab.get_untracked() != TabId::Workshops;
        match old {
            Some(path) => {
                write_address(&path, false);
                go_to(&path);
            }
            None if first != "/" && !coming_back => go_to(&first),
            None => {
                set_timeout(
                    move || arriving.set_value(false),
                    std::time::Duration::from_millis(300),
                );
            }
        }
        let back = window_event_listener(leptos::ev::popstate, move |_| go_to(&address()));
        on_cleanup(move || back.remove());
    }
    // "Go back" from an address where nothing is: the workshops.
    let found_again = Callback::new(move |_| {
        lost.set(false);
        write_address("/workshops", false);
        open_place(Place::Section("workshops"));
    });

    Section { found_again, lost }
}
