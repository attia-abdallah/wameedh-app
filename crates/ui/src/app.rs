//! The app root: language, direction and theme on `<html>`, then the screens.
//! Screens are built one by one from the Figma frames (docs/build-ledger.md). After
//! the launch flash and first opening, the root shows the phone shell (P0.04), or the
//! PC shell (P0.05) from 840 wide.
//!
//! This file only connects the sections: each has its own module in `app/`, whose `start`
//! makes its signals and answers what the other sections use of it (`Section`). What it
//! doesn't answer is its own. A section takes only the ones started before it.

mod account_pages;
mod achievements;
mod activity;
mod all_certificates;
mod applications;
mod audit;
mod badges;
mod calendar;
mod certificate_one;
mod certificates;
mod check_setup;
mod checks;
mod club;
mod club_home;
mod coming;
mod confirming;
mod contacts;
mod door;
mod editor;
mod email_people;
mod feedback;
mod finder;
mod folders;
mod form_pictures;
mod free;
mod github;
mod given;
mod groups;
mod handing;
mod inactive;
mod inbox;
mod learning;
mod logistics;
mod manage;
mod managed;
mod media;
mod meetings;
mod members;
mod messages;
mod my_badges;
mod my_certificates;
mod my_loans;
mod my_pictures;
mod nav;
mod news;
mod over;
mod palette;
mod papers;
mod people;
mod person;
mod places;
mod powers;
mod project_space;
mod projects;
mod push;
mod questions;
mod recap;
mod recap_admin;
mod recap_editor;
mod reminders;
mod results;
mod schedule;
mod session_files;
mod settings;
mod task_editor;
mod tasks;
mod team;
mod ticket_rules;
mod timetables;
mod workshop_task_files;
mod workshop_tasks;
mod workshops;
mod years;

use crate::prefs::{self, Theme};
use crate::screens::alumni::Alumni;
use crate::screens::check_page;
use crate::screens::first_opening::FirstOpening;
use crate::screens::launch::Launch;
use crate::screens::media_export::MediaExport;
use crate::screens::media_search::SearchPage;
use crate::screens::not_found::NotFound;
use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool};
use crate::screens::standing::StandingScreen;
use crate::shared::names::OverThePage;
use leptos::prelude::*;
#[cfg(debug_assertions)]
pub use logistics::components::SeesComponents;
use wameedh_core::Lang;

use nav::Nav;

/// A section's page, drawn for a phone or for the PC.
type Screen = Callback<bool, AnyView>;

/// The sections, for what leads to all of them: Ctrl K and the addresses.
#[derive(Clone, Copy)]
struct Sections {
    workshops: workshops::Section,
    applications: applications::Section,
    managed: managed::Section,
    results: results::Section,
    groups: groups::Section,
    achievements: achievements::Section,
    club_home: club_home::Section,
    members: members::Section,
    calendar: calendar::Section,
    certificates: certificates::Section,
    certificate_one: certificate_one::Section,
    all_certificates: all_certificates::Section,
    confirming: confirming::Section,
    door: door::Section,
    messages: messages::Section,
    reminders: reminders::Section,
    team: team::Section,
    activity: activity::Section,
    coming: coming::Section,
    emails: email_people::Section,
    people: people::Section,
    club: club::Section,
    contacts: contacts::Section,
    papers: papers::Section,
    timetables: timetables::Section,
    schedule: schedule::Section,
    settings: settings::Section,
    media: media::Section,
    my_pictures: my_pictures::Section,
    my_certificates: my_certificates::Section,
    my_loans: my_loans::Section,
    meetings: meetings::Section,
    editor: editor::Section,
    powers: powers::Section,
    years: years::Section,
    questions: questions::Section,
    account_pages: account_pages::Section,
    logistics: logistics::Section,
    inbox: inbox::Section,
    tasks: tasks::Section,
    ticket_rules: ticket_rules::Section,
    inactive: inactive::Section,
    badges: badges::Section,
    my_badges: my_badges::Section,
    recap: recap::Section,
    recap_admin: recap_admin::Section,
    learning: learning::Section,
    workshop_tasks: workshop_tasks::Section,
    projects: projects::Section,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stage {
    Launch,
    FirstOpening,
    /// P0.03, opened from the terms link of P0.02.
    Terms,
    App,
}

/// What every screen can read: the language and the theme in use.
#[derive(Clone, Copy)]
pub struct Ui {
    pub lang: RwSignal<Lang>,
    pub theme: RwSignal<Theme>,
}

#[component]
pub fn App() -> impl IntoView {
    let ui = Ui {
        lang: RwSignal::new(prefs::stored_lang().unwrap_or_else(prefs::device_lang)),
        theme: RwSignal::new(prefs::stored_theme()),
    };
    provide_context(ui);
    provide_context(crate::fonts::ClubNameFont(RwSignal::new(None)));
    crate::fonts::load();
    let account = crate::session::provide_account();

    // Keep <html lang dir data-theme> in step with the choices (design-rules 17:
    // dir and lang on the root, never a mirror transform).
    Effect::new(move |_| {
        let lang = ui.lang.get();
        let theme = ui.theme.get();
        if let Some(root) = document().document_element() {
            let _ = root.set_attribute("lang", lang.tag());
            let _ = root.set_attribute("dir", lang.dir().as_attr());
            let _ = root.set_attribute("data-theme", theme.attr());
        }
    });

    #[cfg(debug_assertions)]
    if let Some(page) = crate::debug::page(ui, account) {
        return page;
    }

    // P4.07: the check page is for anyone, with nothing to agree to and nobody to sign in.
    if let Some(code) = window()
        .location()
        .pathname()
        .ok()
        .and_then(|p| check_page::asked(&p))
    {
        return view! { <main id="app"><check_page::CheckAt code=code /></main> }.into_any();
    }

    // P0.01 first; P0.02 until the terms are agreed on this device; then the app
    // (the phone shell, P0.04; the PC shell, P0.05, comes next).
    let stage = RwSignal::new(Stage::Launch);
    // Changes only when entering or leaving P0.02 (with its terms page), or the app.
    let part = Memo::new(move |_| match stage.get() {
        Stage::Terms => Stage::FirstOpening,
        other => other,
    });
    let after_launch = move || {
        if prefs::agreed() {
            Stage::App
        } else {
            Stage::FirstOpening
        }
    };
    view! {
        <main id="app">
            {move || match part.get() {
                // P0.02 stays mounted under the terms page, so the tick survives Go back.
                Stage::FirstOpening | Stage::Terms => view! {
                    <div style:display=move || if stage.get() == Stage::Terms { "none" } else { "contents" }>
                        <FirstOpening on_done=Callback::new(move |_| stage.set(Stage::App))
                            on_terms=Callback::new(move |_| stage.set(Stage::Terms)) />
                    </div>
                    <Show when=move || stage.get() == Stage::Terms>
                        <NotFound on_back=Callback::new(move |_| stage.set(Stage::FirstOpening)) />
                    </Show>
                }.into_any(),
                Stage::Launch => view! {
                    <Launch on_done=Callback::new(move |_| stage.set(after_launch())) />
                }.into_any(),
                // The shell (P0.04, P0.05); each tab's own screen comes with its phase.
                // Log in and Create an account open over it from Me (sign in lives in
                // Me) and come back there.
                Stage::App => view! { <AppShell account=account /> }.into_any(),
            }}
        </main>
    }
    .into_any()
}

/// Where the app is, inside the shell or on a full-screen step of signing in.
#[derive(Clone, PartialEq, Debug)]
enum Route {
    Tabs,
    LogIn,
    CreateAccount,
    /// P0.12, with the email the code went to.
    Verify(String),
    /// P0.13, right after the email is verified.
    Profile,
    /// P0.14, from "Forgot password?" on Log in.
    Forgot,
    /// P0.19, from Me.
    EditProfile,
    /// P0.20 on phone, from Me (PC shows it from the sidebar).
    Settings,
    /// P0.03, from Settings, Terms and conditions (a 404 page for now).
    Terms,
    /// P8.08, from Ctrl+K for now.
    Alumni,
    /// P0.21, from the last row of Settings.
    DeleteAccount,
    /// P0.18 on phone, from Me's Member card row.
    MemberCard,
    /// P1.06 and P1.07, from Me or from an accepted application.
    Tickets,
    /// P8.10, from Me.
    MyPictures,
    MySchedule,
    /// P7.01, from Me.
    Tasks,
    /// P7.13, from People.
    TicketRules,
    /// P8.02 and P8.03, from People.
    Inactive,
    /// P8.01, from People; and the reader's own, from Me.
    Badges,
    RecapAdmin,
    /// P8.09 and P8.11's editor, from there.
    RecapEditor,
    MyBadges,
    Recap,
    /// P2.14 on phone, from the bell (PC shows it from the sidebar).
    Inbox,
    /// P3.01, from a workshop's page or Manage.
    Learning,
    /// P9.09, from Me.
    MyLoans,
    /// P7.14, from Me until Club has its home.
    Meetings,
    /// P4.06, from Me.
    MyCertificates,
    /// P1.02, from the phone's top bar or Ctrl K.
    Search,
}

/// Set while the person is on GitHub's page, so the app knows the address it comes
/// back to holds GitHub's answer.
const LINKING_KEY: &str = "wameedh.linking";

#[component]
pub fn AppShell(
    account: crate::session::Account,
    /// Debug addresses open straight on Me.
    #[prop(optional)]
    start_on_me: bool,
    /// Debug addresses show the offline state.
    #[prop(optional)]
    offline_sample: bool,
) -> impl IntoView {
    let nav = nav::start(account, start_on_me, offline_sample);
    let workshops = workshops::start(nav);
    let people = people::start(nav);
    let club = club::start(nav, people);
    let settings = settings::start(nav);
    let github = github::start(nav);
    let media = media::start(nav, workshops, people, settings);
    let my_pictures = my_pictures::start(nav, workshops, media);
    let results = results::start(nav);
    let emails = email_people::start(nav);
    let messages = messages::start(nav);
    let applications = applications::start(nav, results, emails, messages);
    let groups = groups::start(nav, applications);
    let certificates = certificates::start(nav);
    let certificate_one = certificate_one::start(nav);
    let confirming = confirming::start(nav, certificate_one);
    let door = door::start(nav);
    let reminders = reminders::start(nav);
    let team = team::start(nav);
    let activity = activity::start(nav);
    let coming = coming::start(nav, results.emails);
    let checks = checks::start(nav);
    let task_editor = task_editor::start(nav, checks);
    let workshop_tasks = workshop_tasks::start(nav, emails, checks, task_editor);
    let managed = managed::start(
        nav,
        applications,
        results,
        groups,
        (certificates, confirming),
        door,
        (messages, reminders, coming, team, activity, workshop_tasks),
    );
    let answers = feedback::start(nav, certificates);
    let all_certificates = all_certificates::start(
        nav,
        certificate_one,
        certificates,
        confirming,
        managed,
        answers,
    );
    let learning = learning::start(nav, workshops, managed, emails, checks, task_editor);
    let editor = editor::start(nav, people, managed, groups, team);
    let powers = powers::start(nav, people);
    let years = years::start(nav, people, powers);
    let questions = questions::start(nav, people, settings, powers);
    let audit = audit::start(nav, people);
    let tasks = tasks::start(nav, workshops.wh_today);
    let contacts = contacts::start(nav, tasks);
    let papers = papers::start(nav, workshops.wh_today);
    let free = free::start(nav, workshops.wh_today, tasks);
    let timetables = timetables::start(nav, workshops.wh_today, free);
    let logistics = logistics::start(nav, tasks, people.catalogue);
    let my_loans = my_loans::start(nav, logistics);
    let meetings = meetings::start(nav, workshops.wh_today);
    let my_certificates = my_certificates::start(nav);
    let person = person::start(nav, people);
    over::start(nav, people, club, person);
    let club_page = RwSignal::new(crate::screens::club::ClubPage::List);
    let achievements = achievements::start(
        nav,
        workshops.wh_today,
        people.catalogue,
        tasks.open_one,
        club_page,
        club.profile_open,
    );
    let members = members::start(nav, tasks.start_with, club_page);
    let news = news::start(nav, club_page);
    let calendar = calendar::start(nav, club_page);
    let club_home = club_home::start(
        nav,
        club,
        logistics.components,
        meetings,
        club_home::Pages {
            achievements,
            members,
            news,
            calendar,
        },
        club_page,
    );
    let projects = projects::start(nav, workshops.wh_today, people.catalogue, task_editor);
    let ticket_rules = ticket_rules::start(nav);
    let inactive = inactive::start(nav, person);
    let badges = badges::start(nav);
    let recap_editor = recap_editor::start(nav);
    let recap_admin = recap_admin::start(nav, recap_editor);
    let my_badges = my_badges::start(nav);
    let recap = recap::start(nav, my_pictures);
    let people_list = people::list(
        nav,
        people,
        powers,
        people::Ways {
            questions,
            ticket_rules,
            inactive,
            badges,
            recap: recap_admin,
        },
    );
    let manage = manage::start(nav, workshops, editor);
    let schedule = schedule::start(nav, workshops.wh_today);
    let push = push::start(nav);
    let inbox = inbox::start(nav, workshops.wh_today, push);
    let account_pages = account_pages::start(
        nav,
        workshops,
        settings,
        github,
        account_pages::Mine {
            pictures: my_pictures,
            schedule,
            tasks,
            loans: my_loans,
            components: logistics.components,
            meetings,
            certificates: my_certificates,
            badges: my_badges,
            recap,
            project: projects.mine,
        },
        push,
    );
    let all = Sections {
        workshops,
        people,
        club,
        achievements,
        club_home,
        members,
        calendar,
        contacts,
        papers,
        timetables,
        schedule,
        settings,
        media,
        my_pictures,
        applications,
        managed,
        results,
        groups,
        certificates,
        certificate_one,
        all_certificates,
        confirming,
        door,
        messages,
        reminders,
        team,
        activity,
        coming,
        emails,
        my_certificates,
        my_loans,
        meetings,
        editor,
        powers,
        years,
        questions,
        account_pages,
        logistics,
        inbox,
        tasks,
        ticket_rules,
        inactive,
        badges,
        my_badges,
        recap,
        recap_admin,
        learning,
        workshop_tasks,
        projects,
    };
    let palette = palette::start(nav, all);
    let places = places::start(nav, all, push, start_on_me);

    view! {
    <MediaExport ex=media.ex on_start=media.ex_start />
        {reminders.sheet.run(true)}
        {checks.sheet.run(true)}
        {move || account.standing.get().map(|st| view! {
            <StandingScreen standing=st pc=nav.pc on_done=account_pages.standing_done />
        })}
        {move || places.lost.get().then(|| view! { <NotFound on_back=places.found_again /> })}
        {move || (account.standing.with(Option::is_none) && !places.lost.get()).then(|| match nav.route.get() {
            Route::Search => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || workshops.search_screen.run(true)>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section pages=palette.palette_pages>{workshops.search_screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Tickets => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || workshops.tickets_screen.run(true)>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{workshops.tickets_screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::MyLoans => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{my_loans.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{my_loans.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Meetings => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{meetings.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{meetings.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Learning => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{learning.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{learning.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::MyCertificates => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{my_certificates.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{my_certificates.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::MyPictures => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{my_pictures.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{my_pictures.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::MySchedule => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{schedule.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{schedule.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Badges => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{badges.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{badges.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::RecapAdmin => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{recap_admin.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{recap_admin.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::RecapEditor => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{recap_editor.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{recap_editor.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::MyBadges => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{my_badges.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{my_badges.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Recap => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{recap.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{recap.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Inactive => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{inactive.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{inactive.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::TicketRules => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{ticket_rules.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{ticket_rules.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Tasks => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{tasks.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{tasks.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Inbox => {
                view! {
                    <Show when=move || nav.pc.get() fallback=move || view! { <div class="edit-phone">{inbox.screen.run(true)}</div> }>
                        <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{inbox.screen.run(false)}</PcShell>
                    </Show>
                }.into_any()
            }
            Route::Settings => view! {
                <Show when=move || nav.pc.get() fallback=move || view! {
                    <Show when=move || !settings.fonts_open.get()>
                        <div class="settings-phone">{account_pages.settings_screen.run(())}</div>
                    </Show>
                    <Show when=move || settings.fonts_open.get()>
                        {settings.fonts_screen.run(true)}
                    </Show>
                }>
                    <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section>{account_pages.settings_screen.run(())}</PcShell>
                </Show>
            }.into_any(),
            Route::Alumni => view! {
                <Alumni on_back=Callback::new(move |_| nav.route.set(Route::Tabs)) />
            }.into_any(),
            Route::Terms => view! {
                <NotFound on_back=Callback::new(move |_| {
                    nav.route.set(if nav.pc.get_untracked() { Route::Tabs } else { Route::Settings })
                }) />
            }.into_any(),
            Route::Tabs => view! {
                <Show when=move || nav.pc.get() fallback=move || view! {
                    <Show when=move || people.giving.get().is_none() || people.over.get() != over::Over::Nothing
                        fallback=move || view! { <div class="edit-phone">{move || people.give_screen.run(true)}</div> }>
                    <Show when=move || !years.handover_open.get() || years.past_open.get()
                        fallback=move || view! { <div class="edit-phone">{years.handover_screen.run(true)}</div> }>
                    <Show when=move || !years.past_open.get()
                        fallback=move || view! { <div class="edit-phone">{years.past_screen.run(true)}</div> }>
                    <Show when=move || person.notify_to.with(Option::is_none) || people.over.get() != over::Over::Nothing
                        fallback=move || view! { <div class="edit-phone">{person.notify_screen.run(true)}</div> }>
                    <Show when=move || !people.person_paged.get()
                        fallback=move || view! { <div class="edit-phone">{person.person_screen.run(true)}</div> }>
                    <Show when=move || !club.profile_paged.get()
                        fallback=move || view! { <div class="edit-phone">{club.profile_screen.run(true)}</div> }>
                    <Show when=move || !(media.pi.open.with(Option::is_some) && media.rv_open.with(Option::is_none) && !media.mu_open.get() && nav.phone_tool.get() == Some(Tool::Media))
                    fallback=move || view! { <div class="edit-phone">{media.pi_screen.run(true)}</div> }>
                    <Show when=move || !(media.rv_open.with(Option::is_some) && nav.phone_tool.get() == Some(Tool::Media))
                    fallback=move || view! { <div class="edit-phone">{media.rv_screen.run(true)}</div> }>
                    <Show when=move || !(media.mu_open.get() && nav.phone_tool.get() == Some(Tool::Media))
                    fallback=move || view! { <div class="edit-phone">{media.mu_screen.run(true)}</div> }>
                <Show when=move || !(logistics.components.open.with(Option::is_some) && nav.tab.get() == TabId::Club)
                    fallback=move || view! { <div class="edit-phone">{logistics.components.screen.run(true)}</div> }>
                <Show when=move || !(club_home.paged.get() && nav.tab.get() == TabId::Club)
                    fallback=move || view! { <div class="edit-phone">{club_home.screen.run(true)}</div> }>
                <Show when=move || !(projects.paged.get() && nav.tab.get() == TabId::Projects)
                    fallback=move || view! { <div class="edit-phone">{projects.screen.run(true)}</div> }>
                <Show when=move || !(logistics.full.get() && nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::Logistics))
                    fallback=move || view! { <div class="edit-phone">{logistics.screen.run(true)}</div> }>
                <Show when=move || !(media.wpg_album_open.get() && nav.tab.get() == TabId::Workshops)
                    fallback=move || view! { <div class="edit-phone">{media.wpg_album_screen.run(true)}</div> }>
                <Show when=move || !media.md_phone_open.get()
                        fallback=move || view! { <div class="edit-phone">
                            <Show when=move || media.ms.open.get() fallback=move || media.md_one.run(true)>
                                <SearchPage search=media.ms today=workshops.wh_today.iso() thumbs=media.md_thumbs on_open=media.ms_open on_retry=media.ms_retry />
                            </Show>
                        </div> }>
                        <PhoneShell who=nav.who selected=nav.tab
                            bare=Signal::derive(move || matches!(nav.tab.get(), TabId::Me | TabId::Projects | TabId::Club) || nav.phone_tool.get().is_some())
                            inbox=nav.inbox offline=false on_inbox=nav.to_inbox on_search=workshops.open_search>
                            <Show when=move || nav.tab.get() == TabId::Workshops>{workshops.workshops_home.run(true)}</Show>
                            <Show when=move || nav.tab.get() == TabId::Projects && !projects.paged.get()>{projects.screen.run(true)}</Show>
                            <Show when=move || nav.tab.get() == TabId::Club && !club_home.paged.get()>{club_home.screen.run(true)}</Show>
                            <Show when=move || nav.tab.get() == TabId::Me>{account_pages.me.run(true)}</Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get().is_none()>
                                {manage.manage_screen.run(())}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::People) && !powers.titles_open.get() && !powers.powers_open.get() && !powers.grant_open.get() && !questions.pq_open.get()>
                                {people_list.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::People) && questions.pq_open.get() && questions.pq_editing.with(Option::is_none)>
                                {questions.pq_screen.run(true)}
                            </Show>
                            {move || (nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::People) && questions.pq_open.get()).then(|| questions.qe_screen.run(true))}
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::People) && powers.titles_open.get()>
                                {powers.titles_screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::People) && powers.powers_open.get()>
                                {powers.powers_screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::People) && powers.grant_open.get()>
                                {powers.grant_screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::WorkshopManagement)>
                                {workshop_management(all, true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::Media)>
                                {media.media_phone.run(())}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::AuditLog)>
                                {audit.audit_screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::Contacts)>
                                {contacts.contacts_screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::OfficialPapers)>
                                {papers.papers_screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::Timetables)>
                                {timetables.screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::Logistics)>
                                {logistics.screen.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::Certificates)>
                                {all_certificates.section.run(true)}
                            </Show>
                            <Show when=move || nav.tab.get() == TabId::Manage && nav.phone_tool.get() == Some(Tool::CheckIn)>
                                {door.section.run(true)}
                            </Show>
                        </PhoneShell>
                </Show>
                </Show>
                </Show>
                </Show>
                </Show>
                </Show>
                </Show>
                </Show>
                    </Show>
                    </Show>
                    </Show>
                    </Show>
                    </Show>
                    </Show>
                    </Show>
                }>
                    <PcShell expanded=nav.sidebar tools=nav.manage_tools selected=nav.pc_section pages=palette.palette_pages>
                        <Show when=move || nav.pc_section.get() == "workshops" && !media.wpg_album_open.get()>{workshops.workshops_home.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "workshops" && media.wpg_album_open.get()>{media.wpg_album_screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "projects">{projects.screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "inbox">{inbox.screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "me">{account_pages.me.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && powers.grant_open.get()>
                            {powers.grant_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "people" && powers.titles_open.get()>
                            {powers.titles_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "workshop-management">{workshop_management(all, false)}</Show>
                        {media.media_pc.run(())}
                        <Show when=move || nav.pc_section.get() == "audit">
                            {audit.audit_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "contacts">
                            {contacts.contacts_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "papers">
                            {papers.papers_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "timetables">
                            {timetables.screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "logistics">
                            {logistics.screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "certificates">
                            {all_certificates.section.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "checkin">
                            {door.section.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "people" && powers.powers_open.get()>
                            {powers.powers_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "club" && !club.profile_paged.get()>
                            {club_home.screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "club" && club.profile_paged.get()>
                            {club.profile_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "people" && questions.pq_open.get() && questions.pq_editing.with(Option::is_none)>
                            {questions.pq_screen.run(false)}
                        </Show>
                        {move || (nav.pc_section.get() == "people" && questions.pq_open.get()).then(|| questions.qe_screen.run(false))}
                        <Show when=move || nav.pc_section.get() == "settings" && settings.fonts_open.get()>
                            {settings.fonts_screen.run(false)}
                        </Show>
                        <Show when=move || nav.pc_section.get() == "settings" && !settings.fonts_open.get()>{account_pages.settings_screen.run(())}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && !powers.powers_open.get() && !powers.titles_open.get() && !powers.grant_open.get() && !questions.pq_open.get() && people.giving.get().is_none() && !people.person_paged.get() && !years.past_open.get() && !years.handover_open.get()>{people_list.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && years.handover_open.get() && !years.past_open.get() && !people.person_paged.get() && people.giving.get().is_none()>{years.handover_screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && years.past_open.get() && !people.person_paged.get() && people.giving.get().is_none()>{years.past_screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && !powers.powers_open.get() && !powers.titles_open.get() && !powers.grant_open.get() && people.giving.get().is_none() && people.person_paged.get() && (person.notify_to.with(Option::is_none) || person.notify_dialog.get())>{person.person_screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && person.notify_to.with(Option::is_some) && !person.notify_dialog.get()>{person.notify_screen.run(false)}</Show>
                        <Show when=move || nav.pc_section.get() == "people" && !powers.powers_open.get() && !powers.titles_open.get() && !powers.grant_open.get() && people.giving.get().is_some()>{move || people.give_screen.run(false)}</Show>
                    </PcShell>
                </Show>
            }.into_any(),
            step => account_pages.account_screen.run(step),
        })}
        <Show when=move || !nav.pc.get()><OverThePage phone=true /></Show>
    }
}

/// Workshop management: a workshop's applications, its editor, what there is to manage in it,
/// or the list; each one's Back leads to the next.
fn workshop_management(all: Sections, phone: bool) -> impl IntoView {
    let Sections {
        applications,
        managed,
        results,
        groups,
        certificates,
        certificate_one,
        confirming,
        door,
        messages,
        reminders,
        team,
        activity,
        coming,
        emails,
        editor,
        workshop_tasks,
        ..
    } = all;
    let shown = Memo::new(move |_| {
        if emails.open.with(Option::is_some) {
            11
        } else if workshop_tasks.open.with(Option::is_some) {
            14
        } else if messages.over.get() {
            7
        // Results opened from the applications: they stay open under it, and Back shows them.
        } else if results.open.with(Option::is_some) {
            3
        } else if applications.open.with(Option::is_some) {
            0
        } else if editor.we_open.with(Option::is_some) && !editor.we_team.get() {
            2
        } else if editor.we_team.get() {
            9
        } else if groups.open.with(Option::is_some) {
            4
        } else if certificates
            .open
            .with(|o| matches!(o, Some(certificates::About::Workshop(_))))
        {
            5
        } else if certificate_one
            .open
            .with(|o| o.as_ref().is_some_and(|o| o.workshop.is_some()))
        {
            15
        } else if confirming.open.with(Option::is_some) {
            13
        } else if door.open.with(Option::is_some) && !door.from_list.get() {
            6
        } else if messages.open.with(Option::is_some) {
            7
        } else if reminders.open.with(Option::is_some) {
            8
        } else if team.open.with(Option::is_some) {
            9
        } else if activity.open.with(Option::is_some) {
            10
        } else if coming.open.with(Option::is_some) {
            12
        } else if managed.open.with(Option::is_some) {
            1
        } else {
            2
        }
    });
    move || match shown.get() {
        0 => applications.screen.run(phone),
        1 => managed.screen.run(phone),
        3 => results.screen.run(phone),
        4 => groups.screen.run(phone),
        5 => certificates.screen.run(phone),
        6 => door.screen.run(phone),
        7 => messages.screen.run(phone),
        8 => reminders.screen.run(phone),
        9 => team.screen.run(phone),
        10 => activity.screen.run(phone),
        11 => emails.screen.run(phone),
        12 => coming.screen.run(phone),
        13 => confirming.screen.run(phone),
        14 => workshop_tasks.screen.run(phone),
        15 => certificate_one.screen.run(phone),
        _ => editor.wm_screen.run(phone),
    }
}
