//! Workshops (P1.01 to P1.07): All, Week and Month, the workshop page, applying, the search
//! and the tickets.

use super::{Nav, Route, Screen};
use crate::screens::application_status::{StatusForm, StatusState};
use crate::screens::apply::{ApplyForm, ApplyState, upload_file};
use crate::screens::apply_form::{Answers, Upload};
use crate::screens::search::{Search, SearchForm, SearchState, remember, search_saved};
use crate::screens::shell::TabId;
use crate::screens::sign_in_sheet::{NeedsAccount, SignInSheet};
use crate::screens::workshop_page::{Listed, PageState as WpgState, WorkshopPageScreen};
use crate::screens::workshops_home::{Shows, WeekState, WorkshopsHome};
use crate::shared::kept::{keep, kept};
use leptos::prelude::*;
use wameedh_core::Lang;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open_search: Callback<()>,
    pub open_tickets: Callback<()>,
    /// What is searched, for the web address.
    pub search: SearchForm,
    pub search_opening: StoredValue<bool>,
    pub search_screen: Screen,
    pub tickets_screen: Screen,
    pub wh_today: wameedh_core::date::Day,
    pub workshops_home: Screen,
    /// The open workshop's pictures are shown over its page; Media draws them.
    pub wpg_album: RwSignal<bool>,
    pub wpg_from_week: Callback<String>,
    pub wpg_open: RwSignal<Option<String>>,
    /// Set as a workshop opens: the reader's own application opens over it (P2.14).
    pub wpg_ask_status: StoredValue<bool>,
    pub wpg_state: RwSignal<crate::screens::workshop_page::PageState>,
    /// The learning space asked for from a workshop's page: the workshop and its name.
    pub learn: RwSignal<Option<(String, String)>>,
    /// Apply waits for the profile's required answers (P0.13 "needed to apply"): the
    /// workshop's name. Once they are saved, `apply_on` goes back to it.
    pub asks_answers: RwSignal<Option<String>>,
    pub apply_on: Callback<()>,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        route,
        tab,
        to_tabs,
        ui,
        ..
    } = nav;
    let wh_today = {
        let d = js_sys::Date::new_0();
        wameedh_core::date::Day {
            year: d.get_full_year() as i32,
            month: (d.get_month() + 1) as u8,
            day: d.get_date() as u8,
        }
    };
    let wh_around = RwSignal::new(wh_today.iso());
    let wh_state = RwSignal::new(WeekState::Loading);
    let learn = RwSignal::new(None::<(String, String)>);
    let wh_chosen = RwSignal::new(None::<String>);
    let wh_loaded_at = RwSignal::new(None::<String>);
    let wh_store = move || window().local_storage().ok().flatten();
    // The view last chosen on this device.
    const WH_VIEW: &str = "wameedh.workshops.view";
    let wh_shows = RwSignal::new(
        wh_store()
            .and_then(|st| st.get_item(WH_VIEW).ok().flatten())
            .map(|k| Shows::from_key(&k))
            .unwrap_or_default(),
    );
    // All says what the reader applied to, so each account keeps its own copy.
    let wh_all_key = move || {
        format!(
            "wameedh.all.{}",
            account.session.with_untracked(|s| s
                .as_ref()
                .map_or("visitor".to_string(), |s| s.user.id.clone()))
        )
    };
    let load_wh = move || {
        let around = wh_around.get_untracked();
        let shows = wh_shows.get_untracked();
        leptos::task::spawn_local(async move {
            use wameedh_core::date::Day;
            use wameedh_supa::workshops::{Month, Week, WorkshopPage};
            let Some(supa) = crate::session::supa() else {
                wh_state.set(WeekState::Error("D-503".into()));
                return;
            };
            let session = account.session.get_untracked();
            let key = match shows {
                Shows::All => wh_all_key(),
                Shows::Week => "wameedh.week".into(),
                Shows::Month => "wameedh.month".into(),
            };
            let got = match shows {
                Shows::All => supa
                    .workshops_all(session.as_ref())
                    .await
                    .map(WeekState::All),
                Shows::Week => supa
                    .workshops_week(session.as_ref(), &around)
                    .await
                    .map(|w| WeekState::Ready(Box::new(w))),
                Shows::Month => supa
                    .workshops_month(session.as_ref(), &around)
                    .await
                    .map(|m| WeekState::Month(Box::new(m))),
            };
            // Stale: the view, the week or the month changed while this one loaded.
            if wh_around.get_untracked() != around || wh_shows.get_untracked() != shows {
                return;
            }
            match got {
                Ok(st) => {
                    match &st {
                        WeekState::All(l) => keep(&key, l),
                        WeekState::Ready(w) => keep(&key, w),
                        WeekState::Month(m) => keep(&key, m),
                        _ => {}
                    }
                    wh_state.set(st);
                }
                Err(code) => {
                    // Offline: the week or month loaded last, when it's this one.
                    let asked = Day::parse(&around);
                    let saved = match shows {
                        Shows::All => {
                            kept::<Vec<WorkshopPage>>(&key).map(|(l, at)| (WeekState::All(l), at))
                        }
                        Shows::Month => kept::<Month>(&key)
                            .filter(|(m, _)| {
                                matches!((Day::parse(&m.month), asked),
                                    (Some(f), Some(a)) if a.year == f.year && a.month == f.month)
                            })
                            .map(|(m, at)| (WeekState::Month(Box::new(m)), at)),
                        Shows::Week => kept::<Week>(&key)
                            .filter(|(w, _)| {
                                matches!((Day::parse(&w.first), asked),
                                    (Some(f), Some(a)) if a >= f && a < f.add_days(7))
                            })
                            .map(|(w, at)| (WeekState::Ready(Box::new(w)), at)),
                    };
                    match saved {
                        Some((st, at)) if code == wameedh_core::ErrorCode::D503 => {
                            wh_loaded_at.set(Some(at));
                            wh_state.set(st);
                        }
                        _ => wh_state.set(WeekState::Error(code.as_str().into())),
                    }
                }
            }
        });
    };
    let wh_week = Callback::new(move |by: i32| {
        let Some(d) = wameedh_core::date::Day::parse(&wh_around.get_untracked()) else {
            return;
        };
        let next = if wh_shows.get_untracked() == Shows::Month {
            d.month_shift(by)
        } else {
            d.add_days(7 * by)
        };
        wh_around.set(next.iso());
        wh_chosen.set(None);
        wh_state.set(WeekState::Loading);
        load_wh();
    });
    let wh_retry = Callback::new(move |_| {
        wh_state.set(WeekState::Loading);
        load_wh();
    });
    // Loads when Workshops is first shown, after signing in or out, and on All, Week or Month;
    // the month opens on the chosen day's month, the week on the chosen day's week.
    Effect::new(move |was: Option<Shows>| {
        let _ = account.signed_in();
        let shows = wh_shows.get();
        if was.is_some_and(|w| w != shows) {
            if let Some(st) = wh_store() {
                let _ = st.set_item(WH_VIEW, shows.key());
            }
            if let Some(c) = wh_chosen.get_untracked() {
                wh_around.set(c);
            }
            wh_state.set(WeekState::Loading);
        }
        if tab.get() == TabId::Workshops || pc_section.get() == "workshops" {
            load_wh();
        }
        shows
    });
    // The workshops' pictures (P1.13): each asked for once, when its box or page shows. One
    // that couldn't be had shows nothing, and is asked for again at the next loading.
    let wk_urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let wk_asked = StoredValue::new(std::collections::HashSet::<String>::new());
    provide_context(crate::screens::artwork::WorkshopPictures(
        crate::screens::media::Thumbs {
            urls: wk_urls,
            want: Callback::new(move |key: String| {
                if !wk_asked
                    .try_update_value(|a| a.insert(key.clone()))
                    .unwrap_or(false)
                {
                    return;
                }
                leptos::task::spawn_local(async move {
                    let session = account.session.get_untracked();
                    let got = match (crate::session::supa(), key.split_once('/')) {
                        (Some(supa), Some((w, p))) => {
                            supa.workshop_picture(session.as_ref(), w, p).await.ok()
                        }
                        _ => None,
                    };
                    let url = got
                        .and_then(|b| crate::screens::public_profile::bytes_url(&b))
                        .unwrap_or_default();
                    if url.is_empty() {
                        wk_asked.update_value(|a| {
                            a.remove(&key);
                        });
                    }
                    wk_urls.update(|m| {
                        m.insert(key, url);
                    });
                });
            }),
        },
    ));
    let wk_try_again = move || {
        if wk_urls.with_untracked(|m| m.values().any(String::is_empty)) {
            wk_urls.update(|m| m.retain(|_, u| !u.is_empty()));
        }
    };
    Effect::new(move |_| {
        if wh_state.with(|s| matches!(s, WeekState::Loading)) {
            wk_try_again();
        }
    });
    let wpg_open = RwSignal::new(None::<String>);
    let wpg_state = RwSignal::new(WpgState::Loading);
    let wpg_saved_at = RwSignal::new(None::<String>);
    let wpg_album = RwSignal::new(false);
    Effect::new(move |_| {
        if wpg_open.with(Option::is_none) {
            wpg_album.set(false);
        }
    });
    let wpg_sign_in = RwSignal::new(false);
    let apply = ApplyForm::new(Answers::new(Callback::new(
        move |up: Upload| match account.server() {
            Ok((supa, s)) => upload_file(supa, s, up),
            _ => (up.done)(Err("D-503".into())),
        },
    )));
    // The workshop its answers are for: another one starts empty.
    let apply_for = StoredValue::new(String::new());
    let load_wpg = move |id: String| {
        wk_try_again();
        wpg_state.set(WpgState::Loading);
        leptos::task::spawn_local(async move {
            let Some(supa) = crate::session::supa() else {
                wpg_state.set(WpgState::Error("D-503".into()));
                return;
            };
            let session = account.session.get_untracked();
            let got = supa.workshop_page(session.as_ref(), &id).await;
            if wpg_open.get_untracked().as_deref() != Some(id.as_str()) {
                return;
            }
            // Kept on the device per account, so a page seen once opens offline (55:2908).
            let key = format!(
                "wameedh.page.{}.{id}",
                session.as_ref().map_or("visitor", |s| s.user.id.as_str())
            );
            wpg_saved_at.set(None);
            wpg_state.set(match got {
                Ok(p) => {
                    keep(&key, &p);
                    WpgState::Ready(Box::new(p))
                }
                Err(wameedh_core::ErrorCode::D503) => match kept(&key) {
                    Some((p, at)) => {
                        wpg_saved_at.set(Some(at));
                        WpgState::Ready(Box::new(p))
                    }
                    None => WpgState::Error("D-503".into()),
                },
                Err(wameedh_core::ErrorCode::W404) => WpgState::NotFound,
                Err(code) => WpgState::Error(code.as_str().into()),
            });
        });
    };
    let status = StatusForm::new();
    let see_status = Callback::new(move |_| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        status.state.set(StatusState::Loading);
        status.open.set(true);
        apply.open.set(false);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                status.state.set(StatusState::Error("D-503".into()));
                return;
            };
            let got = supa.my_application(&s, &p.id).await;
            if wpg_open.get_untracked().as_deref() != Some(p.id.as_str())
                && wpg_open.get_untracked() != p.slug
            {
                return;
            }
            status.state.set(match got {
                Ok(a) => {
                    let d = js_sys::Date::new_0();
                    status
                        .at
                        .set(format!("{:02}:{:02}", d.get_hours(), d.get_minutes()));
                    StatusState::Ready(a)
                }
                Err(code) => StatusState::Error(code.as_str().into()),
            });
        });
    });
    let wpg_ask_status = StoredValue::new(false);
    Effect::new(
        move |_| match wpg_state.with(|s| matches!(s, WpgState::Loading)) {
            true => {}
            false if wpg_ask_status.get_value() => {
                wpg_ask_status.set_value(false);
                see_status.run(());
            }
            false => {}
        },
    );
    let withdraw = Callback::new(move |_| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        if status.busy.get_untracked() {
            return;
        }
        status.busy.set(true);
        status.failed.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                status.busy.set(false);
                status.failed.set(Some("D-503".into()));
                return;
            };
            let got = supa.withdraw_application(&s, &p.id).await;
            status.busy.set(false);
            match got {
                Ok(a) => {
                    status.confirm.set(false);
                    status.state.set(StatusState::Ready(a));
                    // The page behind offers Apply again.
                    if let Ok(new) = supa.workshop_page(Some(&s), &p.id).await
                        && matches!(wpg_state.get_untracked(), WpgState::Ready(now) if now.id == new.id)
                    {
                        wpg_state.set(WpgState::Ready(Box::new(new)));
                    }
                }
                Err(code) => status.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let search = SearchForm::new();
    let search_turn = StoredValue::new(0u32);
    let from_search = StoredValue::new(false);
    let search_opening = StoredValue::new(false);
    let recent_key = move || {
        format!(
            "wameedh.search.{}",
            account.session.with_untracked(|s| s
                .as_ref()
                .map_or("visitor".to_string(), |s| s.user.id.clone()))
        )
    };
    let run_search = move |turn: u32| {
        leptos::task::spawn_local(async move {
            let words = search.words.get_untracked().trim().to_string();
            let when = search.when.get_untracked();
            let open = !search.open.with_untracked(String::is_empty);
            let session = account.session.get_untracked();
            let got = match crate::session::supa() {
                Some(supa) => {
                    supa.search_workshops(session.as_ref(), &words, &when, open)
                        .await
                }
                None => Err(wameedh_core::ErrorCode::D503),
            };
            // Something newer was asked meanwhile.
            if search_turn.get_value() != turn {
                return;
            }
            search.state.set(match got {
                Ok(l) => SearchState::Found(l),
                Err(wameedh_core::ErrorCode::D503) if offline.get_untracked() => {
                    use wameedh_supa::workshops::{Month, Week, WorkshopPage};
                    let saved =
                        |key: &str| wh_store().and_then(|st| st.get_item(key).ok().flatten());
                    let mut items = saved("wameedh.week")
                        .and_then(|j| serde_json::from_str::<Week>(&j).ok())
                        .map(|w| w.items)
                        .unwrap_or_default();
                    items.extend(
                        saved("wameedh.month")
                            .and_then(|j| serde_json::from_str::<Month>(&j).ok())
                            .map(|m| m.items)
                            .unwrap_or_default(),
                    );
                    // What the week and the month don't have already.
                    let all = saved(&wh_all_key())
                        .and_then(|j| serde_json::from_str::<Vec<WorkshopPage>>(&j).ok())
                        .unwrap_or_default();
                    for x in all
                        .iter()
                        .flat_map(crate::screens::workshops_home::page_items)
                    {
                        if !items
                            .iter()
                            .any(|y| y.workshop == x.workshop && y.day == x.day)
                        {
                            items.push(x);
                        }
                    }
                    SearchState::Found(search_saved(&items, &words, &when, open, wh_today))
                }
                Err(code) => SearchState::Error(code.as_str().into()),
            });
        });
    };
    let ask_search = move |wait: u64| {
        let turn = search_turn.get_value().wrapping_add(1);
        search_turn.set_value(turn);
        if !untrack(|| search.asks()) {
            search.state.set(SearchState::Recent);
            return;
        }
        search.state.set(SearchState::Searching);
        set_timeout(
            move || {
                if search_turn.try_get_value() == Some(turn) {
                    run_search(turn);
                }
            },
            std::time::Duration::from_millis(wait),
        );
    };
    Effect::new(move |_| {
        search.words.track();
        search.when.track();
        search.open.track();
        offline.track();
        if route.get() == Route::Search {
            ask_search(300);
        }
    });
    let open_search = Callback::new(move |_: ()| {
        search.words.set(String::new());
        search.when.set(String::new());
        search.open.set(String::new());
        search.recent.set(
            wh_store()
                .and_then(|st| st.get_item(&recent_key()).ok().flatten())
                .and_then(|j| serde_json::from_str(&j).ok())
                .unwrap_or_default(),
        );
        tab.set(TabId::Workshops);
        if pc.get_untracked() {
            search_opening.set_value(true);
            pc_section.set("workshops");
        }
        wpg_open.set(None);
        route.set(Route::Search);
    });
    let wpg_go = Callback::new(move |id: String| {
        apply.open.set(false);
        status.open.set(false);
        wpg_album.set(false);
        wpg_open.set(Some(id.clone()));
        load_wpg(id);
    });
    let wpg_listed = Signal::derive(move || {
        let lang = ui.lang.get();
        let items = match wh_state.get() {
            WeekState::All(l) => {
                use crate::screens::workshops_home::{next_when, stands};
                return l
                    .into_iter()
                    .map(|p| Listed {
                        line: next_when(lang, &p).unwrap_or_else(|| stands(lang, &p)),
                        id: p.id,
                        name: p.name,
                    })
                    .collect();
            }
            WeekState::Ready(w) => w.items,
            WeekState::Month(m) => m.items,
            _ => Vec::new(),
        };
        let mut out: Vec<Listed> = Vec::new();
        for x in items {
            if out.iter().any(|l| l.id == x.workshop) {
                continue;
            }
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            let day = wameedh_core::date::Day::parse(&x.day).map(|d| d.short_with_weekday(lang));
            let line = [day, x.starts.clone(), x.room.clone()]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(sep);
            out.push(Listed {
                id: x.workshop,
                name: x.name,
                line,
            });
        }
        out
    });
    let wpg_back = Callback::new(move |_| {
        wpg_open.set(None);
        if from_search.get_value() {
            from_search.set_value(false);
            search_opening.set_value(false);
            route.set(Route::Search);
        }
    });
    let wpg_week = Callback::new(move |_| {
        from_search.set_value(false);
        wpg_open.set(None);
    });
    let open_found = Callback::new(move |id: String| {
        let mut recent = search.recent.get_untracked();
        search.words.with_untracked(|w| remember(&mut recent, w));
        if let (Some(st), Ok(j)) = (wh_store(), serde_json::to_string(&recent)) {
            let _ = st.set_item(&recent_key(), &j);
        }
        search.recent.set(recent);
        wpg_go.run(id);
        from_search.set_value(true);
        route.set(Route::Tabs);
    });
    let wpg_from_week = Callback::new(move |id: String| {
        from_search.set_value(false);
        wpg_go.run(id);
    });
    let wpg_retry = Callback::new(move |_| {
        if let Some(id) = wpg_open.get_untracked() {
            load_wpg(id);
        }
    });
    // Apply: a visitor signs in first. The questions load once per workshop, so going back
    // and opening it again keeps the answers.
    let load_apply = Callback::new(move |_| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        apply.state.set(ApplyState::Loading);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                apply.state.set(ApplyState::Error("D-503".into()));
                return;
            };
            let got = supa.application_form(&s, &p.id).await;
            if apply_for.with_value(|a| *a != p.id) {
                return;
            }
            apply.state.set(match got {
                Ok(q) => {
                    apply.questions.set(q);
                    ApplyState::Asking
                }
                Err(code) => {
                    apply_for.set_value(String::new());
                    ApplyState::Error(code.as_str().into())
                }
            });
        });
    });
    let apply_on = Callback::new(move |_: ()| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        apply.waiting.set(p.status == "full");
        if apply_for.with_value(|a| *a != p.id) {
            apply.answers.clear();
            apply.questions.set(Vec::new());
            apply_for.set_value(p.id.clone());
            load_apply.run(());
        }
        apply.open.set(true);
    });
    // The required questions of the profile come first (vision 4). Once they are all there,
    // this account isn't checked again until the app opens anew.
    let asks_answers = RwSignal::new(None::<String>);
    let has_answers = StoredValue::new(None::<String>);
    let wpg_apply = Callback::new(move |_| {
        if !account.signed_in() {
            wpg_sign_in.set(true);
            return;
        }
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        let me = account
            .session
            .with_untracked(|s| s.as_ref().map(|s| s.user.id.clone()));
        if has_answers.with_value(|h| *h == me) {
            apply_on.run(());
            return;
        }
        let before = apply.state.get_untracked();
        apply.state.set(ApplyState::Loading);
        apply.open.set(true);
        leptos::task::spawn_local(async move {
            use crate::screens::complete_profile as profile;
            let read = match account.server() {
                Ok((supa, s)) => profile::read(&supa, &s).await,
                Err(_) => None,
            };
            // Went back, or to another workshop, meanwhile.
            let here = wpg_open.get_untracked().as_deref() == Some(p.id.as_str());
            if !here || !apply.open.get_untracked() {
                apply.state.set(before);
                return;
            }
            apply.state.set(before);
            // When they can't be read, Apply says by itself what doesn't work.
            if let Some((questions, answers, row)) = read {
                if !profile::unanswered(&questions, &answers, &row).is_empty() {
                    apply.open.set(false);
                    asks_answers.set(Some(p.name.clone()));
                    return;
                }
                has_answers.set_value(me);
            }
            apply_on.run(());
        });
    });
    let send_application = Callback::new(move |waiting: bool| {
        let WpgState::Ready(p) = wpg_state.get_untracked() else {
            return;
        };
        apply.state.set(ApplyState::Sending);
        leptos::task::spawn_local(async move {
            use wameedh_supa::workshops::Sent;
            let Ok((supa, s)) = account.server() else {
                apply.state.set(ApplyState::NotSent("D-503".into()));
                return;
            };
            let answers = apply.answers.values.get_untracked();
            let got = supa.send_application(&s, &p.id, &answers, waiting).await;
            if apply_for.with_value(|a| *a != p.id) {
                return;
            }
            match got {
                Ok(Sent::Closed(at)) => apply.state.set(ApplyState::Closed(at)),
                Ok(sent) => {
                    apply.state.set(if sent == Sent::Waiting {
                        ApplyState::Waiting
                    } else {
                        ApplyState::Sent
                    });
                    apply.answers.clear();
                    // From here on there is something to be told (design-rules 18.2).
                    crate::shared::push::ask(account, ui.lang.get_untracked());
                    // The page behind says "Applied".
                    if let Ok(p) = supa.workshop_page(Some(&s), &p.id).await
                        && wpg_open.get_untracked().is_some()
                    {
                        wpg_state.set(WpgState::Ready(Box::new(p)));
                    }
                }
                Err(code) => apply.state.set(ApplyState::NotSent(code.as_str().into())),
            }
        });
    });
    // Someone else on this device never sees the last person's answers.
    let applicant = Memo::new(move |_| {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    });
    Effect::new(move |before: Option<Option<String>>| {
        let now = applicant.get();
        if before.is_some_and(|b| b != now) {
            apply.open.set(false);
            status.open.set(false);
            apply.answers.clear();
            apply_for.set_value(String::new());
        }
        now
    });
    // Sent, then closed: the next time starts afresh.
    Effect::new(move |_| {
        if !apply.open.get()
            && matches!(
                apply.state.get_untracked(),
                ApplyState::Sent | ApplyState::Waiting | ApplyState::Error(_)
            )
        {
            apply_for.set_value(String::new());
        }
    });
    // P1.06 and P1.07: from Me the list, from an accepted application its ticket.
    let ticket_open: crate::screens::tickets::OpenTicket = RwSignal::new(None);
    let ticket_direct = RwSignal::new(false);
    let open_ticket = Callback::new(move |id: String| {
        account.load_tickets();
        ticket_direct.set(true);
        ticket_open.set(Some((id, None)));
        route.set(Route::Tickets);
    });
    let open_tickets = Callback::new(move |_| {
        account.load_tickets();
        ticket_direct.set(false);
        ticket_open.set(None);
        route.set(Route::Tickets);
    });
    let workshops_home = move |phone: bool| {
        view! {
            <Show when=move || wpg_open.get().is_some() fallback=move || view! {
                <WorkshopsHome state=wh_state phone=phone offline=offline loaded_at=wh_loaded_at
                    chosen=wh_chosen around=wh_around shows=wh_shows on_week=wh_week
                    on_open=wpg_from_week on_retry=wh_retry />
            }>
                <WorkshopPageScreen state=wpg_state phone=phone listed=wpg_listed on_open=wpg_go
                    on_back=wpg_back on_apply=wpg_apply on_retry=wpg_retry on_week=wpg_week
                    apply=apply offline=offline on_send=send_application on_apply_retry=load_apply
                    status=status on_see=see_status on_withdraw=withdraw on_ticket=open_ticket
                    saved_at=wpg_saved_at on_learning=Callback::new(move |of| learn.set(Some(of))) />
            </Show>
            <SignInSheet open=wpg_sign_in action=NeedsAccount::Apply
                on_log_in=Callback::new(move |_| route.set(Route::LogIn))
                on_create=Callback::new(move |_| route.set(Route::CreateAccount)) />
        }
    };
    let search_screen = move |phone: bool| {
        view! {
            <Search form=search phone=phone offline=offline on_open=open_found
                on_retry=Callback::new(move |_| ask_search(0)) on_back=to_tabs focus=true />
        }
    };
    let tickets_screen = move |phone: bool| {
        view! {
            <crate::screens::tickets::Tickets open=ticket_open phone=phone offline=offline
                direct=ticket_direct on_back=to_tabs
                on_week=Callback::new(move |_| {
                    tab.set(TabId::Workshops);
                    pc_section.set("workshops");
                    route.set(Route::Tabs);
                }) />
        }
    };
    Section {
        learn,
        asks_answers,
        apply_on,
        open_search,
        open_tickets,
        search,
        search_opening,
        search_screen: Callback::new(move |phone| search_screen(phone).into_any()),
        tickets_screen: Callback::new(move |phone| tickets_screen(phone).into_any()),
        wh_today,
        workshops_home: Callback::new(move |phone| workshops_home(phone).into_any()),
        wpg_album,
        wpg_ask_status,
        wpg_from_week,
        wpg_open,
        wpg_state,
    }
}
