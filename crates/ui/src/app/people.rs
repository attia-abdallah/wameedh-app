//! People (P0.30): the list, the open person, and Give a title (P0.32).

use super::over::Over;
use super::powers;
use super::questions;
use super::{Nav, Screen};
use super::{badges, inactive, recap_admin, ticket_rules};
use crate::screens::give_title::{GiveRequest, GiveState, GiveTitle};
use crate::screens::people::{CardState, People, PeopleState};
use crate::screens::person::{PageState, PersonTab};
use crate::screens::shell::Tool;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub catalogue: RwSignal<wameedh_supa::people::Catalogue>,
    pub give_screen: Screen,
    pub gives_titles: Signal<bool>,
    pub giving: RwSignal<Option<Option<String>>>,
    pub load_people: Callback<()>,
    pub load_person: Callback<String>,
    pub open_give: Callback<Option<String>>,
    /// The open person stands over another page (`over.rs`), not in People.
    pub over: RwSignal<Over>,
    /// The open person has the page to themselves.
    pub person_paged: Signal<bool>,
    /// The name that was pressed, shown while the page loads.
    pub pressed_name: RwSignal<String>,
    pub open_person: Callback<String>,
    pub people_at: RwSignal<String>,
    pub people_card: RwSignal<Option<crate::screens::people::CardState>>,
    pub people_loaded: RwSignal<bool>,
    pub people_picked: RwSignal<Option<String>>,
    pub people_state: RwSignal<crate::screens::people::PeopleState>,
    pub person_closing: RwSignal<wameedh_supa::people::Closing>,
    pub person_done: RwSignal<Option<String>>,
    pub person_known: Signal<(String, String)>,
    pub person_open: RwSignal<Option<String>>,
    pub person_standing: RwSignal<wameedh_supa::people::Standing>,
    pub person_state: RwSignal<crate::screens::person::PageState>,
    pub person_tab: RwSignal<crate::screens::person::PersonTab>,
    pub unlock_done: RwSignal<bool>,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        pc_section,
        phone_tool,
        tab,
        ui,
        ..
    } = nav;
    let people_state = RwSignal::new(PeopleState::Loading);
    let people_loaded = RwSignal::new(false);
    let people_card = RwSignal::new(None::<CardState>);
    let people_picked = RwSignal::new(None::<String>);
    let people_at = RwSignal::new(String::new());
    let catalogue = RwSignal::new(wameedh_supa::people::Catalogue::default());
    let load_people = move || {
        people_state.set(PeopleState::Loading);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                people_state.set(PeopleState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.people_list(&s).await {
                Ok(list) => {
                    let d = js_sys::Date::new_0();
                    people_at.set(format!("{:02}:{:02}", d.get_hours(), d.get_minutes()));
                    if people_picked.get_untracked().is_none() {
                        people_picked.set(list.first().map(|p| p.id.clone()));
                    }
                    people_state.set(PeopleState::Ready(list));
                    people_loaded.set(true);
                }
                Err(wameedh_core::ErrorCode::A403) => people_state.set(PeopleState::Blocked),
                Err(code) => people_state.set(PeopleState::Error(code.as_str().into())),
            }
        });
    };
    let person_open = RwSignal::new(None::<String>);
    let over = RwSignal::new(Over::Nothing);
    let person_paged =
        Signal::derive(move || person_open.with(Option::is_some) && over.get() != Over::Person);
    let person_state = RwSignal::new(PageState::Loading);
    // P0.36: may I suspend the open person, and are they suspended or banned.
    let person_standing = RwSignal::new(wameedh_supa::people::Standing::default());
    let unlock_done = RwSignal::new(false);
    // P0.31b: may I close the open person's account, and what closing it says.
    let person_closing = RwSignal::new(wameedh_supa::people::Closing::default());
    let person_tab = RwSignal::new(PersonTab::Person);
    // A done line under the Person page's tabs (Send a notification, 242:113261).
    let person_done = RwSignal::new(None::<String>);
    // Choosing a section or a tab again closes the person and the tool.
    Effect::new(move |_| {
        pc_section.track();
        person_open.set(None);
    });
    Effect::new(move |_| {
        tab.track();
        person_open.set(None);
        phone_tool.set(None);
    });
    Effect::new(move |_| {
        let wanted = pc_section.get() == "people" || phone_tool.get() == Some(Tool::People);
        if wanted && !people_loaded.get_untracked() {
            load_people();
        }
    });
    let load_person = move |id: String| {
        person_state.set(PageState::Loading);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                person_state.set(PageState::Error("D-503".into()));
                return;
            };
            person_standing.set(Default::default());
            let got = supa.person_page(&s, &id).await;
            let standing = supa.standing_of(&s, &id).await.unwrap_or_default();
            let closing = supa.account_closing(&s, &id).await.unwrap_or_default();
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                person_standing.set(standing);
                person_closing.set(closing);
                person_state.set(match got {
                    Ok(p) => PageState::Ready(Box::new(p)),
                    Err(code) => PageState::Error(code.as_str().into()),
                });
            }
        });
    };
    let open_person = Callback::new(move |id: String| {
        person_tab.set(PersonTab::Person);
        person_done.set(None);
        unlock_done.set(false);
        people_picked.set(Some(id.clone()));
        person_open.set(Some(id.clone()));
        load_person(id);
    });
    // Name and line as People shows them, while the page loads or if it fails.
    let person_known = Signal::derive(move || {
        let lang = ui.lang.get();
        let id = person_open.get().unwrap_or_default();
        people_state.with(|s| match s {
            PeopleState::Ready(list) => list
                .iter()
                .find(|p| p.id == id)
                .map(|p| {
                    (
                        p.full_name.clone(),
                        crate::screens::people::person_line(lang, p, false),
                    )
                })
                .unwrap_or_default(),
            _ => Default::default(),
        })
    });
    let pressed_name = RwSignal::new(String::new());
    let person_known = Signal::derive(move || {
        let (name, line) = person_known.get();
        if name.is_empty() && over.get() == Over::Person {
            (pressed_name.get(), line)
        } else {
            (name, line)
        }
    });
    let giving = RwSignal::new(None::<Option<String>>);
    let give_state = RwSignal::new(GiveState::Idle);
    let givable = RwSignal::new(None::<Vec<wameedh_supa::people::GivableTitle>>);
    let places = RwSignal::new(Vec::<wameedh_supa::people::GivePlace>::new());
    let gives_titles = Signal::derive(move || account.powers.with(|p| p.get("titles").edit));
    // Step 3 lists the powers from the catalogue: Give a title fetches it too, in case
    // People's own load didn't bring it, and says so when it can't.
    let catalogue_error = RwSignal::new(None::<String>);
    let fetch_catalogue = move || {
        catalogue_error.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                catalogue_error.set(Some("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty()) {
                match supa.power_catalogue(&s).await {
                    Ok(c) => catalogue.set(c),
                    Err(code) => catalogue_error.set(Some(code.as_str().into())),
                }
            }
        });
    };
    let open_give = Callback::new(move |who: Option<String>| {
        give_state.set(GiveState::Idle);
        givable.set(None);
        giving.set(Some(who));
        fetch_catalogue();
        if !people_loaded.get_untracked() {
            load_people();
        }
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(list) = supa.titles_to_give(&s).await {
                givable.set(Some(list));
            }
            if let Ok(list) = supa.workshops_to_give_in(&s).await {
                places.set(list);
            }
        });
    });
    Effect::new(move |_| {
        pc_section.track();
        tab.track();
        giving.set(None);
    });
    let give_now = Callback::new(move |r: GiveRequest| {
        give_state.set(GiveState::Giving);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                give_state.set(GiveState::Failed("D-503".into()));
                return;
            };
            match supa
                .give_titles(
                    &s,
                    &r.person,
                    &r.titles,
                    &r.extras,
                    &r.cuts,
                    r.event.as_deref(),
                    r.lasts,
                )
                .await
            {
                Ok(()) => {
                    give_state.set(GiveState::Done);
                    // The list and the card show the new titles.
                    load_people();
                    people_picked.set(Some(r.person.clone()));
                }
                Err(code) => give_state.set(GiveState::Failed(code.as_str().into())),
            }
        });
    });
    let give_screen = move |phone: bool| {
        let start = giving.get_untracked().flatten();
        let people_now = Signal::derive(move || match people_state.get() {
            PeopleState::Ready(list) => Some(list),
            _ => None,
        });
        let d = js_sys::Date::new_0();
        let today = (d.get_full_year() as i32, d.get_month() + 1);
        match start {
            Some(id) => view! {
                <GiveTitle people=people_now titles=givable places=places catalogue=catalogue start_person=id today=today
                    state=give_state phone=phone on_give=give_now catalogue_error=catalogue_error on_retry_catalogue=Callback::new(move |_| fetch_catalogue())
                    on_cancel=Callback::new(move |_| giving.set(None))
                    on_open_profile=Callback::new(move |id: String| { giving.set(None); open_person.run(id) }) />
            }.into_any(),
            None => view! {
                <GiveTitle people=people_now titles=givable places=places catalogue=catalogue today=today
                    state=give_state phone=phone on_give=give_now catalogue_error=catalogue_error on_retry_catalogue=Callback::new(move |_| fetch_catalogue())
                    on_cancel=Callback::new(move |_| giving.set(None))
                    on_open_profile=Callback::new(move |id: String| { giving.set(None); open_person.run(id) }) />
            }.into_any(),
        }
    };
    Section {
        catalogue,
        give_screen: Callback::new(move |phone| give_screen(phone).into_any()),
        gives_titles,
        giving,
        load_people: Callback::new(move |()| load_people()),
        load_person: Callback::new(load_person),
        open_give,
        open_person,
        over,
        person_paged,
        pressed_name,
        people_at,
        people_card,
        people_loaded,
        people_picked,
        people_state,
        person_closing,
        person_done,
        person_known,
        person_open,
        person_standing,
        person_state,
        person_tab,
        unlock_done,
    }
}

/// The pages under the list, beside titles and powers.
#[derive(Clone, Copy)]
pub struct Ways {
    pub questions: questions::Section,
    pub ticket_rules: ticket_rules::Section,
    pub inactive: inactive::Section,
    pub badges: badges::Section,
    pub recap: recap_admin::Section,
}

/// P0.30 as it shows: the list, the picked person's card and the ways to the other pages.
pub fn list(nav: Nav, people: Section, powers: powers::Section, ways: Ways) -> Screen {
    let Ways {
        questions,
        ticket_rules,
        inactive,
        badges,
        recap,
    } = ways;
    let Nav {
        account, offline, ..
    } = nav;
    let Section {
        catalogue,
        load_people,
        open_give,
        open_person,
        people_at,
        people_card,
        people_picked,
        people_state,
        person_tab,
        ..
    } = people;
    let powers::Section {
        open_grant,
        open_powers,
        open_titles,
        ..
    } = powers;
    let questions::Section { open_pq, .. } = questions;
    Effect::new(move |_| {
        let Some(id) = people_picked.get() else {
            people_card.set(None);
            return;
        };
        people_card.set(Some(CardState::Loading));
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            let got = supa.person_card(&s, &id).await;
            if people_picked.get_untracked().as_deref() == Some(id.as_str()) {
                people_card.set(Some(match got {
                    Ok(c) => CardState::Ready(c),
                    Err(_) => CardState::Failed,
                }));
            }
        });
    });
    let people_screen = move |phone: bool| {
        view! {
            <People state=people_state catalogue=catalogue picked=people_picked card=people_card
                contacts=Signal::derive(move || account.powers.with(|p| p.get("people").view))
                gives_titles=Signal::derive(move || account.powers.with(|p| p.get("titles").edit))
                offline=offline fetched_at=people_at phone=phone
                on_retry=Callback::new(move |_| load_people.run(()))
                on_open=open_person
                on_open_at=Callback::new(move |(id, tab)| {
                    open_person.run(id);
                    person_tab.set(tab);
                })
                on_give_title=open_give
                on_titles=Signal::derive(move || account.powers.with(|p| p.app_admin).then_some(open_titles))
                on_powers=Signal::derive(move || account.powers.with(|p| p.sees("titles")).then_some(open_powers))
                on_grant=Signal::derive(move || account.powers.with(|p| p.app_admin).then_some(open_grant))
                on_questions=Signal::derive(move || account.powers.with(|p| p.app_admin).then_some(open_pq))
                on_ticket_rules=Signal::derive(move || account.powers.with(|p| p.sees("ticket_rules")).then_some(ticket_rules.open))
                on_inactive=Signal::derive(move || inactive.sees.get().then_some(inactive.open))
                on_badges=Signal::derive(move || badges.sees.get().then_some(badges.open))
                on_recap=Signal::derive(move || recap.sees.get().then_some(recap.open))
                inactive=inactive.ids />
        }
    };

    Callback::new(move |phone| people_screen(phone).into_any())
}
