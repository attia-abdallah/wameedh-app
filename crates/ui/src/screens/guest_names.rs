//! P5.09 Tags to confirm (PC 166:4914, phone 166:5870): the names guests typed, each with
//! its picture. Pick who it is and Confirm, or Drop it. When only one person fits what was
//! typed, they are already picked. Opens from Media's ⋯ menu.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_supa::media::{GuestName, Tile};
use wameedh_supa::people::FoundPerson;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::{MediaTile, Thumbs};
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;

#[derive(Debug, Clone, PartialEq)]
pub enum NamesState {
    Loading,
    Error(String),
    Ready(Vec<GuestName>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum NamesNote {
    /// "Mehdi Saadi is now on the picture".
    On(String),
    Failed(String),
}

#[component]
pub fn GuestNames(
    #[prop(into)] state: Signal<NamesState>,
    note: RwSignal<Option<NamesNote>>,
    finder: Finder,
    phone: bool,
    thumbs: Thumbs,
    /// The name being saved.
    #[prop(into)]
    busy: Signal<Option<String>>,
    /// Who it is, or nobody: dropped.
    on_settle: Callback<(String, Option<FoundPerson>)>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let picked = RwSignal::new(HashMap::<String, FoundPerson>::new());
    let choosing = RwSignal::new(None::<String>);
    let open = RwSignal::new(false);
    Effect::new(move |_| {
        if !open.get() {
            finder.words.set(String::new());
        }
    });
    let count = move || match state.get() {
        NamesState::Ready(l) if !l.is_empty() => {
            let mut a = FluentArgs::new();
            a.set("n", l.len() as u32);
            Some(t(ui.lang.get(), "gn-count", Some(&a)))
        }
        _ => None,
    };
    let banner = move || {
        let lang = ui.lang.get();
        note.get().map(|n| {
            let mut a = FluentArgs::new();
            let (class, icon, key) = match n {
                NamesNote::On(name) => {
                    a.set("name", name);
                    ("form-message-success", Icon::Check, "gn-on")
                }
                NamesNote::Failed(code) => {
                    a.set("code", code);
                    ("form-message-error", Icon::Alert, "tg-failed")
                }
            };
            view! {
                <p class=format!("form-message t-label-regular gn-banner {class}") role="status">
                    <IconView icon=icon size=18 /><span>{t(lang, key, Some(&a))}</span>
                </p>
            }
        })
    };
    let row = move |g: GuestName| {
        let lang = ui.lang.get();
        let id = StoredValue::new(g.id.clone());
        let guess = StoredValue::new(g.guess);
        let who = Signal::derive(move || {
            picked
                .with(|p| id.with_value(|id| p.get(id).cloned()))
                .or_else(|| guess.get_value())
        });
        let mut a = FluentArgs::new();
        a.set("typed", g.typed);
        let typed = t(lang, "gn-typed", Some(&a));
        a.set("album", g.album);
        a.set(
            "day",
            Day::parse(&g.day)
                .map(|d| d.short_with_weekday(lang))
                .unwrap_or_default(),
        );
        let from = t(lang, "gn-from", Some(&a));
        let tile = Tile {
            id: g.item,
            kind: g.kind,
            seconds: g.seconds,
            ..Default::default()
        };
        let saving = Signal::derive(move || {
            busy.with(|b| b.is_some() && id.with_value(|id| b.as_ref() == Some(id)))
        });
        view! {
            <article class="gn-row">
                <MediaTile tile=tile thumbs=thumbs />
                <div class="gn-text">
                    <h2 class="t-body-strong">{typed}</h2>
                    <p class="t-caption">{from}</p>
                </div>
                <div class="field gn-who">
                    <span class="field-label t-label">{tr("gn-who")}</span>
                    <button type="button" class="field-box gn-box t-body"
                        on:click=move |_| { choosing.set(Some(id.get_value())); open.set(true) }>
                        <span>{move || who.get().map_or_else(|| t(ui.lang.get(), "gn-choose", None), |p| p.name)}</span>
                        <IconView icon=Icon::ChevronDown size=20 />
                    </button>
                </div>
                <div class="gn-buttons">
                    <Button label=tr("gn-drop") kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| on_settle.run((id.get_value(), None))) />
                    <Button label=tr("gn-confirm") kind=ButtonKind::Secondary busy=saving
                        disabled=Signal::derive(move || who.with(Option::is_none))
                        on_click=Callback::new(move |_| if let Some(p) = who.get_untracked() {
                            on_settle.run((id.get_value(), Some(p)))
                        }) />
                </div>
            </article>
        }
    };
    let list = move || {
        match state.get() {
        NamesState::Loading => view! {
            <div role="status" aria-label=tr("md-loading")>{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
        }
        .into_any(),
        NamesState::Error(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            let lang = ui.lang.get();
            view! {
                <StateBlock icon=Icon::Alert title=t(lang, "np-error", None) body=t(lang, "server-error", Some(&a))
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                    }.into_any()) />
            }
            .into_any()
        }
        NamesState::Ready(l) if l.is_empty() => view! {
            <div class="state-block">
                <IconView icon=Icon::Media size=32 />
                <h2 class="t-headline">{tr("gn-none")}</h2>
            </div>
        }
        .into_any(),
        NamesState::Ready(l) => {
            view! { <div class="gn-list">{l.into_iter().map(row).collect_view()}</div> }.into_any()
        }
    }
    };
    view! {
        <div class="gn" class:gn-phone=phone>
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <div class="gn-head">
                <h1 class=if phone { "t-large-title" } else { "t-title" }>{tr("md-tags")}</h1>
                {move || (!phone).then(count).flatten().map(|c| view! { <p class="t-label-regular">{c}</p> })}
            </div>
            {banner}
            {list}
            <Sheet open=open title=tr("gn-who") form=true tall=true>
                <PersonSearch finder=finder label=tr("np-person") help=tr("np-find-help") free=false open=open
                    on_pick=Callback::new(move |p: FoundPerson| {
                        if let Some(id) = choosing.get_untracked() {
                            picked.update(|m| { m.insert(id, p); });
                        }
                        open.set(false);
                    }) on_enter=Callback::new(|_| ()) />
            </Sheet>
        </div>
    }
}

/// Debug pages: `#names-{full,empty,confirmed,error,loading}`.
#[cfg(debug_assertions)]
#[component]
pub fn GuestNamesPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let pc = use_pc();
    let mut list: Vec<GuestName> = serde_json::from_value(serde_json::json!([
        { "id": "a", "typed": "Mehdi from the robotics team", "item": "11.n", "kind": "picture", "album": "Roboko 2026",
          "day": "2026-11-21", "guess": { "id": "m", "name": "Mehdi Saadi" } },
        { "id": "b", "typed": "the guy with the blue cap", "item": "16.n", "kind": "picture", "album": "Roboko 2026", "day": "2026-11-21" },
        { "id": "c", "typed": "Sara M", "item": "17.n", "kind": "picture", "album": "Trip to Tikjda",
          "day": "2026-10-25", "guess": { "id": "s", "name": "Sara Meziane" } }
    ]))
    .expect("the sample names");
    let note = RwSignal::new(match state.as_str() {
        "confirmed" => {
            list.remove(0);
            Some(NamesNote::On("Mehdi Saadi".into()))
        }
        "error" => Some(NamesNote::Failed("D-500".into())),
        _ => None,
    });
    let st = StoredValue::new(match state.as_str() {
        "loading" => NamesState::Loading,
        "empty" => NamesState::Ready(Vec::new()),
        _ => NamesState::Ready(list),
    });
    let thumbs = crate::screens::media::debug_thumbs();
    let nobody = Signal::stored(None::<String>);
    let screen = move |phone: bool| {
        view! {
            <GuestNames state=st.get_value() note=note finder=Finder::new() phone=phone thumbs=thumbs busy=nobody
                on_settle=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("media")>{screen(false)}</PcShell>
        </Show>
    }
}
