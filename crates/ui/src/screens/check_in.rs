//! P2.07 Check in by hand (79:995, PC 142:53018): someone without their phone, found by name,
//! username, member number, student ID, phone or email. With nothing typed, the accepted
//! list. On PC the ⋯ has the computer's camera (R51) and the export.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::door::{Door, DoorPerson, Entry, Found};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, SearchField, Sheet, SkeletonRow, StateBlock,
    TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::attendance::export;
use crate::screens::door::{Acts, Head, Look, Notes, View, head, person_line};
use crate::shared::load::Load;

/// The list's people, then whoever else the server found.
pub fn rows(door: &Door, typed: &str, found: &[Found]) -> Vec<DoorPerson> {
    let mut all = door.look_for(typed, crate::screens::search::plain);
    if typed.trim().is_empty() {
        return all;
    }
    for f in found {
        if all.iter().any(|p| p.id == f.id) {
            continue;
        }
        // By a phone or a student ID, which the list doesn't have.
        let known = door.people.iter().find(|p| p.id == f.id).cloned();
        all.push(known.unwrap_or_else(|| DoorPerson {
            id: f.id.clone(),
            name: f.name.clone(),
            username: f.username.clone(),
            number: f.number.clone(),
            accepted: f.status.as_deref() == Some("accepted"),
            ..DoorPerson::default()
        }));
    }
    all.sort_by_key(|p| !p.accepted);
    all
}

#[component]
pub fn CheckIn(
    look: Look,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
    /// Debug pages: the sheet or the menu open.
    #[prop(optional)]
    start: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let person = RwSignal::new(None::<DoorPerson>);
    let sheet = RwSignal::new(false);
    let reason = RwSignal::new(String::new());
    let more = RwSignal::new(start == "menu");
    if start == "reason" {
        person.set(look.state.with_untracked(|s| match s {
            Load::Ready(d) => d.people.first().cloned(),
            _ => None,
        }));
        reason.set(t(ui.lang.get_untracked(), "dr-reason-sample", None));
        sheet.set(true);
    }
    let session = move || look.session.get().unwrap_or_default();
    let ask = move |p: DoorPerson| {
        reason.set(String::new());
        person.set(Some(p));
        sheet.set(true);
    };
    let check = move || {
        let Some(p) = person.get_untracked() else {
            return;
        };
        sheet.set(false);
        let why = reason.get_untracked().trim().to_string();
        acts.on_entry.run(Entry {
            person: Some(p.id),
            reason: (!why.is_empty()).then_some(why),
            ..Entry::default()
        });
    };
    let row = move |d: &Door, p: DoorPerson| {
        let lang = ui.lang.get();
        let there = d
            .mark(&session(), &p.id)
            .is_some_and(|m| m.status == "present");
        let line = person_line(lang, d, &p);
        let name = p.name.clone();
        let button = (p.accepted && d.may_edit).then(|| {
            let p = p.clone();
            view! {
                <Button label=t(lang, "dr-check-in", None) kind=ButtonKind::Secondary disabled=Signal::stored(there)
                    on_click=Callback::new(move |()| ask(p.clone())) />
            }
        });
        view! {
            <li class="row ci-row">
                <span class="row-text">
                    <span class="t-body-strong" dir="auto">{name}</span>
                    <span class="ci-line t-label-regular">{line}</span>
                </span>
                {button}
            </li>
        }
    };
    let list = move |d: Door| {
        let typed = look.query.get();
        let found = look.found.get();
        let all = rows(&d, &typed, found.as_deref().unwrap_or_default());
        if !all.is_empty() {
            return view! {
                <ul class="list-card ci-list">{all.into_iter().map(|p| row(&d, p)).collect_view()}</ul>
            }
            .into_any();
        }
        let lang = ui.lang.get();
        if typed.trim().is_empty() {
            return view! {
                <StateBlock icon=Icon::People title=t(lang, "dr-nobody", None) body=t(lang, "dr-nobody-body", None) />
            }
            .into_any();
        }
        if found.is_none() {
            return view! { <SkeletonRow /> }.into_any();
        }
        let mut a = FluentArgs::new();
        a.set("words", typed.trim().to_string());
        let help = if offline.get() {
            "dr-no-match-offline"
        } else {
            "dr-no-match-body"
        };
        view! {
            <ListCard><StateBlock icon=Icon::Workshop title=t(lang, "dr-no-match", Some(&a)) body=t(lang, help, None) /></ListCard>
        }
        .into_any()
    };
    let done = move || {
        look.done.get().map(|(name, at)| {
            let mut a = FluentArgs::new();
            a.set("name", name);
            a.set("time", at);
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(ui.lang.get(), "dr-done", Some(&a))}</span>
                </p>
            }
        })
    };
    let away = move || {
        (offline.get() && look.door().is_some()).then(|| {
            let mut a = FluentArgs::new();
            let key = match look.loaded_at.get() {
                Some(at) => {
                    a.set("time", at);
                    "dr-offline-at"
                }
                None => "dr-offline",
            };
            view! {
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{t(ui.lang.get(), key, Some(&a))}</span>
                </p>
            }
        })
    };
    let options = Signal::derive(move || {
        let lang = ui.lang.get();
        let one = |v: &str, k: &str| (v.to_string(), t(lang, k, None));
        [
            one("scan", "dr-scan-pc"),
            one("pdf", "ct-export-pdf"),
            one("csv", "ct-export-csv"),
        ]
        .to_vec()
    });
    let pick = Callback::new(move |v: String| {
        if v == "scan" {
            acts.on_view.run(View::Scan);
        } else if let Load::Ready(d) = look.state.get_untracked() {
            let s = look.session.get_untracked().unwrap_or_default();
            export(
                ui.lang.get_untracked(),
                &d,
                &s,
                &look.now.get_untracked(),
                v == "pdf",
            );
        }
    });
    let menu = move || {
        (!phone).then(|| {
            view! {
                <span class="menu-anchor">
                    <IconButton icon=Icon::More label=tr("dr-options") on_click=Callback::new(move |_| more.update(|m| *m = !*m)) />
                    <ChoiceMenu title=tr("dr-options") value=RwSignal::new(String::new()) open=more
                        phone=Signal::stored(false) options=options on_pick=pick />
                </span>
            }
        })
    };
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", person.get().map(|p| p.name).unwrap_or_default());
        t(ui.lang.get(), "dr-check-in-who", Some(&a))
    });
    view! {
        <div class="wm mw ci" class:wm-phone=phone>
            <Head title=tr("dr-by-hand") on_back=acts.on_back phone=phone end=Box::new(move || menu().into_any()) />
            {move || look.door().map(|d| view! { <p class="mw-line t-body">{head(ui.lang.get(), &d, &session())}</p> })}
            {done}
            {away}
            <Show when=move || !offline.get()><Notes look=look acts=acts offline=offline /></Show>
            {move || look.door().is_some().then(|| view! {
                <SearchField hint=tr("dr-search") value=look.query clear_label=tr("search-clear") />
            })}
            {move || match look.state.get() {
                Load::Loading => view! { <div class="wm-loading">{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }.into_any(),
                Load::Error(code) => crate::screens::contacts::not_loaded(ui.lang.get(), "dr-error", code, acts.on_retry),
                Load::Ready(d) => list(d),
            }}
            <Sheet open=sheet title=title confirm_dialog=true
                actions=Box::new(move || view! { <Button label=tr("dr-check-in") on_click=Callback::new(move |()| check()) /> }.into_any())>
                <form on:submit=move |ev| { ev.prevent_default(); check(); }>
                    <TextField label=tr("dr-reason") value=reason autocomplete="off" />
                </form>
            </Sheet>
        </div>
    }
}

/// `#hand-*`.
#[cfg(debug_assertions)]
#[component]
pub fn CheckInPreview(state: String) -> impl IntoView {
    use crate::screens::door::sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let look = Look::new();
    let mut door = sample::door(lang);
    look.session.set(Some("s1".into()));
    if state != "in" {
        door.attendance.retain(|m| m.person != "p1");
    }
    let ar = lang == wameedh_core::Lang::Ar;
    look.found.set((state != "looking").then(|| {
        vec![Found {
            id: "p99".into(),
            name: if ar {
                "أمينة رحماني"
            } else {
                "Amina Rahmani"
            }
            .into(),
            username: Some("amina.rh".into()),
            ..Found::default()
        }]
    }));
    look.query.set(
        match state.as_str() {
            "list" | "nobody" => "",
            "nomatch" | "looking" => "amina.z",
            _ => "amina",
        }
        .into(),
    );
    match state.as_str() {
        "nomatch" => look.found.set(Some(Vec::new())),
        "nobody" => door.people.clear(),
        "in" => look
            .done
            .set(Some((door.people[0].name.clone(), "13:56".into()))),
        "offline" => look.loaded_at.set(Some("09:40".into())),
        _ => {}
    }
    look.state.set(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(door),
    });
    let offline = Signal::stored(state == "offline");
    let start = match state.as_str() {
        "reason" => "reason",
        "menu" => "menu",
        _ => "",
    };
    sample::framed("workshop-management", move |phone| {
        view! { <CheckIn look=look acts=sample::acts() offline=offline phone=phone start=start /> }
            .into_any()
    })
}

#[cfg(all(test, debug_assertions))]
mod tests {
    use super::*;
    use crate::screens::door::sample;

    #[test]
    fn the_list_comes_first_and_nobody_twice() {
        let d = sample::door(wameedh_core::Lang::En);
        let f = |id: &str, name: &str| Found {
            id: id.into(),
            name: name.into(),
            ..Found::default()
        };
        let found = [
            f("p99", "Amina Rahmani"),
            f("p1", "Amina Belkacem"),
            f("p2", "Karim Ait Ali"),
        ];
        let names = |v: Vec<DoorPerson>| v.into_iter().map(|p| p.id).collect::<Vec<_>>();
        assert_eq!(names(rows(&d, "amina", &found)), ["p1", "p2", "p99"]);
        assert_eq!(rows(&d, "", &found).len(), 24);
    }
}
