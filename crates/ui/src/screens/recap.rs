//! P8.05 Your year recap, for the person it is about: on a phone the whole screen, on PC the
//! same story in the middle with an arrow on each side (305:45530). Before it is sent, or when
//! it doesn't load, the same frame says so (305:45232, 305:45270).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::recap::Recap;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, StateBlock};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::certificates_confirm::with;
use crate::screens::recap_story::{Story, StoryActs, StoryPictures};
use crate::screens::recap_words::{screens, steps, your_year};
use crate::shared::load::Load;

pub type RecapState = Load<Recap>;

#[component]
pub fn RecapPage(
    #[prop(into)] state: Signal<RecapState>,
    /// The year asked for, said while it loads.
    #[prop(into)]
    year: Signal<i32>,
    step: RwSignal<usize>,
    pictures: StoryPictures,
    acts: StoryActs,
    #[prop(into)] saved: Signal<Option<Result<(), String>>>,
    #[prop(into)] saving: Signal<bool>,
    on_retry: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let recap = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(r) if !r.waits => Some(r.clone()),
            _ => None,
        })
    });
    let has = Memo::new(move |_| recap.with(Option::is_some));
    let last = move || {
        recap.with(|r| {
            r.as_ref().map_or(0, |r| {
                steps(&screens(ui.lang.get(), r)).len().saturating_sub(1)
            })
        })
    };
    let other = move || {
        let inner = state.with(|s| match s {
            Load::Loading => view! {
                <div class="rcp-waits" aria-hidden="true">
                    <span class="sk rcp-sk-1"></span>
                    <span class="sk rcp-sk-2"></span>
                    <span class="sk rcp-sk-3"></span>
                </div>
            }
            .into_any(),
            Load::Error(code) if code == "W-404" => view! {
                <StateBlock icon=Icon::Workshop title=tr("rcp-none") body=tr("rcp-none-body") />
            }
            .into_any(),
            Load::Error(code) => {
                let code = code.clone();
                let body = Signal::derive(move || {
                    let key = if code == "D-503" { "rcp-lost" } else { "rcp-failed" };
                    with(ui.lang.get(), key, &[("code", code.clone())])
                });
                view! {
                    <StateBlock icon=Icon::Alert title=tr("rcp-not-loaded") body=body
                        action=Box::new(move || view! { <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry /> }.into_any()) />
                }
                .into_any()
            }
            Load::Ready(r) => {
                let on = r.on.clone();
                let body = Signal::derive(move || {
                    let lang = ui.lang.get();
                    match on.as_deref().and_then(Day::parse) {
                        Some(d) => with(lang, "rcp-ready-on", &[("day", d.short_with_weekday(lang))]),
                        None => t(lang, "rcp-ready-later", None),
                    }
                });
                view! { <StateBlock icon=Icon::Workshop title=tr("rcp-comes") body=body /> }.into_any()
            }
        });
        view! {
            <div class="rcp rcp-live rcp-empty">
                <div class="rcp-top">
                    <div class="rcp-bars" aria-hidden="true">
                        {(0..9).map(|i| view! { <span class="rcp-bar" class:rcp-bar-on=i == 0></span> }).collect_view()}
                    </div>
                    <div class="rcp-head">
                        <p class="t-label rcp-copy">{move || your_year(ui.lang.get(), year.get())}</p>
                        <IconButton icon=Icon::Close label=tr("panel-close") on_click=acts.close />
                    </div>
                </div>
                {inner}
            </div>
        }
    };
    let story = move || {
        view! {
            <Show when=move || has.get() fallback=other>
                <Story recap=Signal::derive(move || recap.get().unwrap_or_default()) step=step pictures=pictures
                    acts=Some(acts) saved=saved saving=saving />
            </Show>
        }
    };
    if phone {
        return view! { <main class="rcp-page">{story()}</main> }.into_any();
    }
    // Forward is to the end side, in every language.
    view! {
        <main class="rcp-page rcp-page-pc pc-main">
            <div class="rcp-side">
                <Show when=move || has.get() && step.get() != 0>
                    <IconButton icon=Icon::Back label=tr("rcp-before")
                        on_click=Callback::new(move |()| {
                            // From thank you, past the light, which is lit already.
                            let n = step.get_untracked().min(last());
                            let by = if n == last() && ends_lit(recap, ui) { 2 } else { 1 };
                            step.set(n.saturating_sub(by));
                        }) />
                </Show>
            </div>
            <div class="rcp-card">{story()}</div>
            <div class="rcp-side">
                <Show when=move || has.get() && step.get() < last()>
                    <IconButton icon=Icon::Chevron label=tr("rcp-next")
                        on_click=Callback::new(move |()| step.set((step.get_untracked() + 1).min(last()))) />
                </Show>
            </div>
        </main>
    }
    .into_any()
}

fn ends_lit(recap: Memo<Option<Recap>>, ui: Ui) -> bool {
    recap.with_untracked(|r| {
        r.as_ref().is_some_and(|r| {
            screens(ui.lang.get_untracked(), r)
                .last()
                .is_some_and(|s| s.kind == "light")
        })
    })
}

/// The row in Me: "Your year, 2026–2027" over "Ready since Mon 28 Jun".
pub fn me_row(lang: Lang, year: i32, since: &str) -> (String, String) {
    let day = Day::parse(since)
        .map(|d| d.short_with_weekday(lang))
        .unwrap_or_default();
    (
        your_year(lang, year),
        with(lang, "rcp-since", &[("day", day)]),
    )
}
