//! P9.09 My loans (section 337:36611, phone 337:37239): what someone holds themselves, or with
//! a team, since when and from whom. From Me, only when there is something.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::loans::MyLoans;

use super::logistics_borrower::{LoanCard, my_line};
use super::logistics_inventory::one_piece;
use super::logistics_words::within;
use crate::app::Ui;
use crate::controls::{IconButton, SkeletonCard, StateBlock};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::media::Thumbs;
use crate::shared::load::{Load, load_error};

pub type MyLoansState = Load<MyLoans>;

/// "3 loans"; None when they never held anything (R110).
pub fn count(lang: wameedh_core::Lang, l: &MyLoans) -> Option<String> {
    if l.loans.is_empty() {
        // Once there was something, the page stays reachable to say all is back.
        return l.held.then(|| t(lang, "ln-mine-none", None));
    }
    Some(super::logistics_inventory::with_n(
        lang,
        "ln-count",
        l.loans.len() as u32,
    ))
}

#[component]
pub fn MyLoansScreen(
    #[prop(into)] state: Signal<MyLoansState>,
    phone: bool,
    thumbs: Thumbs,
    #[prop(into)] today: String,
    /// Opens an item, for someone who sees the inventory.
    #[prop(into)]
    on_item: Signal<Option<Callback<String>>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let body = move || {
        let lang = ui.lang.get();
        let all = match state.get() {
            Load::Loading => {
                return view! { <div class="lg-loading" aria-busy="true"><SkeletonCard /><SkeletonCard /></div> }.into_any();
            }
            Load::Error(code) => return load_error(lang, "ln-error", one_piece(&code), on_retry),
            Load::Ready(l) => l.loans,
        };
        if all.is_empty() {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "ln-mine-none", None) body=t(lang, "ln-mine-none-body", None) />
            }
            .into_any();
        }
        // Their own first, then each team's under its name.
        let mut teams: Vec<Option<String>> = vec![None];
        for l in &all {
            if !teams.contains(&l.team) {
                teams.push(l.team.clone());
            }
        }
        teams
            .into_iter()
            .map(|team| {
                let of = all.iter().filter(|l| l.team == team).cloned();
                let cards = of
                    .map(|l| {
                        let today = today.get_value();
                        let line = my_line(lang, &l, &today);
                        view! { <LoanCard loan=l thumbs=thumbs line=line on_item=on_item.get() /> }
                    })
                    .collect_view();
                let head = team.map(|name| {
                    let mut a = FluentArgs::new();
                    a.set("team", within(lang, &name));
                    view! { <h2 class="t-label lg-copy">{t(lang, "ln-with", Some(&a))}</h2> }
                });
                view! { {head}{cards} }
            })
            .collect_view()
            .into_any()
    };
    view! {
        <div class="lg ln-mine" class:lg-phone=phone class:lg-full=phone>
            <div class="lg-main">
                <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
                <h1 class="t-large-title lg-title">{tr("ln-mine")}</h1>
                {body}
            </div>
        </div>
    }
}

/// Debug pages: `#ml-*`, with Figma's samples (P9.09).
#[cfg(debug_assertions)]
#[component]
pub fn MyLoansPreview(state: String) -> impl IntoView {
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let st = StoredValue::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "none" => Load::Ready(MyLoans {
            held: true,
            loans: vec![],
        }),
        _ => Load::Ready(sample::mine(lang)),
    });
    let sees = state != "nolinks";
    let thumbs = sample::thumbs();
    let nothing = Callback::new(|_: ()| ());
    let screen = move |phone: bool| {
        view! {
            <MyLoansScreen state=Signal::stored(st.get_value()) phone=phone thumbs=thumbs today="2026-12-09"
                on_item=Signal::stored(sees.then(|| Callback::new(|_: String| ()))) on_retry=nothing on_back=nothing />
        }
        .into_any()
    };
    sample::full_in("me", screen)
}
