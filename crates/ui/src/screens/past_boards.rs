//! P0.38 Past boards (PC 34:4920, phone 135:23980; empty 135:23479, loading 135:23642,
//! error 135:23818): every ended mandate's board, newest first, each in board order (the
//! title's place, President first). The Handover (P0.48) writes them. A name opens the
//! person's public profile (P0.45); a row without an account (or without on_open) doesn't
//! open and carries no chevron.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::people::PastBoard;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::give_title::mandate_years;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BoardsState {
    Loading,
    Error(String),
    Ready(Vec<PastBoard>),
}

#[component]
pub fn PastBoards(
    #[prop(into)] state: Signal<BoardsState>,
    /// Today, for the empty state's "when you end the 2026–2027 mandate".
    today: (i32, u32),
    phone: bool,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// Opens the person's public profile (P0.45).
    #[prop(optional)]
    on_open: Option<Callback<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            BoardsState::Loading => view! {
                <div class="powers-skeleton">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            BoardsState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "boards-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            BoardsState::Ready(boards) if boards.is_empty() => {
                let mut a = FluentArgs::new();
                a.set("years", mandate_years(today.0, today.1));
                view! {
                    <StateBlock icon=Icon::Workshop title=t(lang, "boards-empty", None)
                        body=t(lang, "boards-empty-body", Some(&a)) />
                }
                .into_any()
            }
            BoardsState::Ready(boards) => boards
                .into_iter()
                .map(|b| {
                    let rows = b
                        .people
                        .into_iter()
                        .map(|p| {
                            let text = view! {
                                <span class="row-text">
                                    <span class="row-title t-body">{p.full_name.clone()}</span>
                                    <span class="row-caption t-caption">{p.title.clone()}</span>
                                </span>
                            };
                            match (on_open, p.person.clone()) {
                                (Some(cb), Some(id)) => view! {
                                    <button type="button" class="row row-button" on:click=move |_| cb.run(id.clone())>
                                        {text}
                                        <IconView icon=Icon::Chevron size=20 />
                                    </button>
                                }
                                .into_any(),
                                _ => view! { <div class="row">{text}</div> }.into_any(),
                            }
                        })
                        .collect_view();
                    view! {
                        <section class="boards-year">
                            <h2 class="t-headline">{format!("{}\u{2013}{}", b.start_year, b.start_year + 1)}</h2>
                            <div class="list-card">{rows}</div>
                        </section>
                    }
                })
                .collect_view()
                .into_any(),
        }
    };
    view! {
        <div class="boards" class:boards-phone=phone>
            {on_back.filter(|_| phone).map(|cb| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                </nav>
            })}
            <h1 class="t-large-title boards-title">{tr("boards-title")}</h1>
            {body}
        </div>
    }
}

/// Debug page `#boards-{full,empty,loading,error}`: Figma's two boards (34:4920).
#[cfg(debug_assertions)]
#[component]
pub fn PastBoardsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let boards: Vec<PastBoard> = serde_json::from_value(serde_json::json!([
        { "start_year": 2025, "people": [
            { "full_name": "Rania Saidi", "title": "President" },
            { "full_name": "Mahdi Haddad", "title": "Vice president" },
            { "full_name": "Ayoub Bensalem", "title": "Head of logistics" },
            { "full_name": "Amina Belkacem", "title": "Media" } ] },
        { "start_year": 2024, "people": [
            { "full_name": "Karim Ait Ali", "title": "President" },
            { "full_name": "Rania Saidi", "title": "Vice president" },
            { "full_name": "Ayoub Bensalem", "title": "Head of logistics" } ] }
    ]))
    .unwrap();
    let st = match state.as_str() {
        "loading" => BoardsState::Loading,
        "error" => BoardsState::Error("D-503".into()),
        "empty" => BoardsState::Ready(vec![]),
        _ => BoardsState::Ready(boards),
    };
    let st = StoredValue::new(st);
    let screen = move |phone: bool| {
        view! {
            <PastBoards state=Signal::stored(st.get_value()) today=(2026, 12) phone=phone
                on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("club")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
