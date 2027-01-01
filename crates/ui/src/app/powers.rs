//! Titles and powers: the powers list (P0.33), titles (P0.34), the right to grant (P0.35).

use super::people;
use super::{Nav, Screen};
use crate::screens::grant_right::{GrantRight, GrantState};
use crate::screens::people::{PeopleState, read_title_names};
use crate::screens::powers_list::{PowersList, PowersState};
use crate::screens::titles::{SaveState as TitleSaveState, TitleSave, Titles, TitlesState};
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub grant_open: RwSignal<bool>,
    pub grant_screen: Screen,
    pub open_grant: Callback<()>,
    pub open_powers: Callback<()>,
    pub open_titles: Callback<()>,
    pub powers_open: RwSignal<bool>,
    pub powers_screen: Screen,
    pub titles_open: RwSignal<bool>,
    pub titles_screen: Screen,
}

pub fn start(nav: Nav, people: people::Section) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        ..
    } = nav;
    let people::Section {
        catalogue,
        giving,
        load_people,
        people_loaded,
        people_state,
        person_open,
        ..
    } = people;
    let powers_open = RwSignal::new(false);
    let powers_state = RwSignal::new(PowersState::Loading);
    let load_powers = move || {
        powers_state.set(PowersState::Loading);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                powers_state.set(PowersState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.powers_list(&s).await {
                Ok(rows) => powers_state.set(PowersState::Ready(rows)),
                Err(code) => powers_state.set(PowersState::Error(code.as_str().into())),
            }
        });
    };
    let titles_open = RwSignal::new(false);
    let titles_state = RwSignal::new(TitlesState::Loading);
    let title_open = RwSignal::new(None::<String>);
    let title_save = RwSignal::new(TitleSaveState::Idle);
    let teams = RwSignal::new(Vec::<wameedh_supa::members::TeamName>::new());
    // What titles are called in the reader's language: read once somebody is signed in.
    let who = Memo::new(move |_| account.session.with(Option::is_some));
    Effect::new(move |_| {
        if who.get()
            && let Ok((supa, s)) = account.server()
        {
            leptos::task::spawn_local(async move { read_title_names(&supa, &s).await });
        }
    });
    let load_titles = move || {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                titles_state.set(TitlesState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            if let Ok(all) = supa.team_names(&s).await {
                teams.set(all);
            }
            match supa.titles_overview(&s).await {
                Ok(list) => {
                    if title_open.get_untracked().is_none() {
                        title_open.set(list.first().map(|ti| ti.id.clone()));
                    }
                    titles_state.set(TitlesState::Ready(list));
                }
                Err(code) => titles_state.set(TitlesState::Error(code.as_str().into())),
            }
        });
    };
    let save_title = Callback::new(move |r: TitleSave| {
        title_save.set(TitleSaveState::Saving);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                title_save.set(TitleSaveState::Failed("D-503".into()));
                return;
            };
            match supa
                .save_title(
                    &s,
                    r.id.as_deref(),
                    &r.name,
                    [&r.others[0], &r.others[1]],
                    r.on_board,
                    &r.team,
                    &r.powers,
                )
                .await
            {
                Ok((id, n)) => {
                    read_title_names(&supa, &s).await;
                    title_open.set(Some(id));
                    load_titles();
                    title_save.set(TitleSaveState::Saved(n));
                }
                Err(code) => title_save.set(TitleSaveState::Failed(code.as_str().into())),
            }
        });
    });
    let delete_title = Callback::new(move |id: String| {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                title_save.set(TitleSaveState::Failed("D-503".into()));
                return;
            };
            match supa.delete_title(&s, &id).await {
                Ok(()) => {
                    title_open.set(None);
                    title_save.set(TitleSaveState::Idle);
                    load_titles();
                }
                Err(code) => title_save.set(TitleSaveState::Failed(code.as_str().into())),
            }
        });
    });
    let grant_open = RwSignal::new(false);
    let grant_state = RwSignal::new(GrantState::Loading);
    let grant_failed = RwSignal::new(None::<String>);
    let load_grant = move || {
        account.read(grant_state, async move |supa, s| {
            supa.grant_right_list(&s).await
        });
    };
    let change_grant = move |add: bool, id: String| {
        grant_failed.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                grant_failed.set(Some("D-503".into()));
                return;
            };
            let done = if add {
                supa.give_grant_right(&s, &id).await
            } else {
                supa.take_grant_right(&s, &id).await
            };
            match done {
                Ok(()) => load_grant(),
                Err(code) => grant_failed.set(Some(code.as_str().into())),
            }
        });
    };
    let grant_people = Signal::derive(move || match people_state.get() {
        PeopleState::Ready(list) => Some(list),
        _ => None,
    });
    // One way to open each page, shared by Ctrl K, the rows that lead to it (People's
    // Titles and powers, Settings' The app) and the phone (15 Dec: every page has a way in
    // from the app).
    let open_grant = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        powers_open.set(false);
        titles_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        grant_failed.set(None);
        grant_state.set(GrantState::Loading);
        grant_open.set(true);
        if !people_loaded.get_untracked() {
            load_people.run(());
        }
        load_grant();
    });
    let open_titles = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        powers_open.set(false);
        grant_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        title_save.set(TitleSaveState::Idle);
        titles_state.set(TitlesState::Loading);
        titles_open.set(true);
        load_titles();
    });
    let open_powers = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        titles_open.set(false);
        grant_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        powers_open.set(true);
        load_powers();
    });
    let titles_screen = move |phone: bool| {
        view! {
            <Titles state=titles_state catalogue=catalogue teams=teams open=title_open save=title_save phone=phone
                                            on_save=save_title on_delete=delete_title
                                            on_retry=Callback::new(move |_| { titles_state.set(TitlesState::Loading); load_titles() })
                                            on_back=Callback::new(move |_| titles_open.set(false)) />
        }
    };
    let powers_screen = move |phone: bool| {
        view! {
            <PowersList state=powers_state catalogue=catalogue phone=phone
                                            on_retry=Callback::new(move |_| load_powers())
                                            on_back=Callback::new(move |_| powers_open.set(false)) />
        }
    };
    let grant_screen = move |phone: bool| {
        view! {
            <GrantRight state=grant_state people=grant_people failed=grant_failed phone=phone
                                            on_add=Callback::new(move |id| change_grant(true, id))
                                            on_take_back=Callback::new(move |id| change_grant(false, id))
                                            on_retry=Callback::new(move |_| { grant_state.set(GrantState::Loading); load_grant() })
                                            on_back=Callback::new(move |_| grant_open.set(false)) />
        }
    };
    Section {
        grant_open,
        grant_screen: Callback::new(move |phone| grant_screen(phone).into_any()),
        open_grant,
        open_powers,
        open_titles,
        powers_open,
        powers_screen: Callback::new(move |phone| powers_screen(phone).into_any()),
        titles_open,
        titles_screen: Callback::new(move |phone| titles_screen(phone).into_any()),
    }
}
