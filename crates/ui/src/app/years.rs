//! Past years (P0.47) and Handover (P0.48).

use super::people;
use super::powers;
use super::{Nav, Screen};
use crate::screens::handover::{HandoverScreen, HandoverState};
use crate::screens::past_years::{PastYears, YearMessage, YearState};
use crate::screens::people::PeopleState;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub handover_open: RwSignal<bool>,
    pub handover_screen: Screen,
    pub hands_over: Signal<bool>,
    pub open_handover: Callback<()>,
    pub open_past: Callback<()>,
    pub past_open: RwSignal<bool>,
    pub past_screen: Screen,
}

pub fn start(nav: Nav, people: people::Section, powers: powers::Section) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        tab,
        ui,
        ..
    } = nav;
    let people::Section {
        giving,
        load_people,
        people_loaded,
        people_state,
        person_open,
        ..
    } = people;
    let powers::Section {
        grant_open,
        powers_open,
        titles_open,
        ..
    } = powers;
    let past_open = RwSignal::new(false);
    let past_year = RwSignal::new({
        let d = js_sys::Date::new_0();
        crate::screens::past_years::past_years_list(d.get_full_year() as i32, d.get_month() + 1)
            .first()
            .copied()
            .unwrap_or(2025)
            .to_string()
    });
    let past_state = RwSignal::new(YearState::Loading);
    let past_msg = RwSignal::new(None::<YearMessage>);
    let past_saving = RwSignal::new(false);
    let past_titles = RwSignal::new(Vec::<wameedh_supa::people::GivableTitle>::new());
    // What Undo puts back: someone as they were before the last save.
    let past_undo = RwSignal::new(None::<wameedh_supa::people::PastSave>);
    let load_past = move || {
        past_state.set(YearState::Loading);
        let y = past_year.get_untracked().parse::<i32>().unwrap_or(2025);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                past_state.set(YearState::Error("D-503".into()));
                return;
            };
            if past_titles.with_untracked(Vec::is_empty)
                && let Ok(ts) = supa.titles_to_give(&s).await
            {
                past_titles.set(ts);
            }
            match supa.past_year(&s, y).await {
                Ok(list) => past_state.set(YearState::Ready(list)),
                Err(code) => past_state.set(YearState::Error(code.as_str().into())),
            }
        });
    };
    Effect::new(move |prev: Option<String>| {
        let y = past_year.get();
        if prev.is_some_and(|p| p != y) && past_open.get_untracked() {
            past_msg.set(None);
            past_undo.set(None);
            load_past();
        }
        y
    });
    let save_past = move |save: wameedh_supa::people::PastSave, text: Option<String>| {
        // Before: what this someone had, for Undo.
        let before = match past_state.get_untracked() {
            YearState::Ready(list) => {
                list.into_iter()
                    .find(|p| match (&save.old_person, &save.old_name) {
                        (Some(id), _) => p.person.as_ref() == Some(id),
                        (None, Some(n)) => {
                            p.person.is_none() && p.full_name.eq_ignore_ascii_case(n)
                        }
                        _ => false,
                    })
            }
            _ => None,
        };
        past_saving.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                past_saving.set(false);
                return;
            };
            let lang = ui.lang.get_untracked();
            match supa.save_past_someone(&s, &save).await {
                Ok(()) => {
                    past_undo.set(text.is_some().then(|| {
                        wameedh_supa::people::PastSave {
                            year: save.year,
                            old_person: save.person.clone(),
                            old_name: save.person.is_none().then(|| save.full_name.clone()),
                            full_name: before
                                .as_ref()
                                .map(|b| b.full_name.clone())
                                .unwrap_or_else(|| save.full_name.clone()),
                            person: before
                                .as_ref()
                                .and_then(|b| b.person.clone())
                                .or(save.old_person.clone()),
                            titles: before
                                .map(|b| b.titles.into_iter().filter_map(|x| x.title_id).collect())
                                .unwrap_or_default(),
                        }
                    }));
                    past_msg.set(text.map(|text| YearMessage { ok: true, text }));
                    load_past();
                }
                Err(code) => {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("code", code.as_str());
                    past_msg.set(Some(YearMessage {
                        ok: false,
                        text: crate::i18n::t(lang, "past-not-saved", Some(&a)),
                    }));
                }
            }
            past_saving.set(false);
        });
    };
    let open_past = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        past_msg.set(None);
        past_undo.set(None);
        past_open.set(true);
        if !people_loaded.get_untracked() {
            load_people.run(());
        }
        load_past();
    });
    let past_screen = move |phone: bool| {
        let d = js_sys::Date::new_0();
        let years = crate::screens::past_years::past_years_list(
            d.get_full_year() as i32,
            d.get_month() + 1,
        );
        view! {
            <PastYears year=past_year years=years state=past_state message=past_msg titles=past_titles
                people=Signal::derive(move || match people_state.get() {
                    PeopleState::Ready(list) => list,
                    _ => Vec::new(),
                })
                saving=past_saving
                on_save=Callback::new(move |(save, text): (wameedh_supa::people::PastSave, String)| save_past(save, Some(text)))
                on_retry=Callback::new(move |_| load_past())
                on_undo=Callback::new(move |_| {
                    if let Some(u) = past_undo.get_untracked() {
                        past_undo.set(None);
                        past_msg.set(None);
                        save_past(u, None);
                    }
                })
                phone=phone on_back=Callback::new(move |_| past_open.set(false)) />
        }
    };
    let handover_open = RwSignal::new(false);
    let handover_state = RwSignal::new(HandoverState::Loading);
    let handover_msg = RwSignal::new(None::<YearMessage>);
    let handover_busy = RwSignal::new(false);
    let hands_over = Signal::derive(move || account.powers.with(|p| p.get("handover").edit));
    let load_handover = move || {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_state.set(HandoverState::Error("D-503".into()));
                return;
            };
            match supa.handover(&s).await {
                Ok(h) => handover_state.set(HandoverState::Ready(h)),
                Err(code) => handover_state.set(HandoverState::Error(code.as_str().into())),
            }
        });
    };
    let open_handover = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        past_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        handover_msg.set(None);
        handover_state.set(HandoverState::Loading);
        handover_open.set(true);
        if !people_loaded.get_untracked() {
            load_people.run(());
        }
        load_handover();
    });
    let handover_fail = move |key: &'static str, code: wameedh_core::ErrorCode| {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("code", code.as_str());
        let key = if key == "handover-not-set" && code.as_str() == "D-503" {
            "handover-not-set-503"
        } else {
            key
        };
        handover_msg.set(Some(YearMessage {
            ok: false,
            text: crate::i18n::t(ui.lang.get_untracked(), key, Some(&a)),
        }));
    };
    let choose_handover = Callback::new(move |(title, person): (String, String)| {
        handover_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_busy.set(false);
                return;
            };
            match supa.choose_handover(&s, &title, &person).await {
                Ok(()) => {
                    handover_msg.set(None);
                    load_handover();
                }
                Err(code) => handover_fail("handover-not-saved", code),
            }
            handover_busy.set(false);
        });
    });
    let set_handover = Callback::new(move |_: ()| {
        handover_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_fail("handover-not-set", wameedh_core::ErrorCode::D503);
                handover_busy.set(false);
                return;
            };
            match supa.set_handover(&s).await {
                Ok(done) => {
                    let lang = ui.lang.get_untracked();
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set(
                        "day",
                        crate::screens::handover::day_with_weekday(lang, &done.on_day),
                    );
                    a.set("n", done.told);
                    handover_msg.set(Some(YearMessage {
                        ok: true,
                        text: crate::i18n::t(lang, "handover-set", Some(&a)),
                    }));
                    load_handover();
                }
                Err(code) => handover_fail("handover-not-set", code),
            }
            handover_busy.set(false);
        });
    });
    let cancel_handover = Callback::new(move |_: ()| {
        handover_busy.set(true);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                handover_busy.set(false);
                return;
            };
            match supa.cancel_handover(&s).await {
                Ok(()) => {
                    handover_msg.set(Some(YearMessage {
                        ok: true,
                        text: crate::i18n::t(ui.lang.get_untracked(), "handover-cancelled", None),
                    }));
                    load_handover();
                }
                Err(code) => handover_fail("handover-not-saved", code),
            }
            handover_busy.set(false);
        });
    });
    let handover_screen = move |phone: bool| {
        view! {
            <HandoverScreen state=handover_state message=handover_msg
                people=Signal::derive(move || match people_state.get() {
                    PeopleState::Ready(list) => list,
                    _ => Vec::new(),
                })
                busy=handover_busy on_choose=choose_handover on_set=set_handover on_cancel=cancel_handover
                on_open_past=Callback::new(move |y: i32| {
                    handover_open.set(false);
                    past_year.set(y.to_string());
                    open_past.run(());
                })
                on_retry=Callback::new(move |_| load_handover())
                phone=phone on_back=Callback::new(move |_| handover_open.set(false)) />
        }
    };
    Effect::new(move |_| {
        pc_section.track();
        tab.track();
        powers_open.set(false);
        titles_open.set(false);
        grant_open.set(false);
        past_open.set(false);
        handover_open.set(false);
    });
    Section {
        handover_open,
        handover_screen: Callback::new(move |phone| handover_screen(phone).into_any()),
        hands_over,
        open_handover,
        open_past,
        past_open,
        past_screen: Callback::new(move |phone| past_screen(phone).into_any()),
    }
}
