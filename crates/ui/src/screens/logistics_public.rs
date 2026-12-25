//! "Shown on the public list" on an item (1213:103193): the switch of the public components
//! (P9.11), without leaving the item. Only for who may change that list.

use leptos::prelude::*;

use super::logistics_lend::{with_code, wrong};
use crate::app::Ui;
use crate::controls::{ListCard, Switch};
use crate::i18n::t;

/// How each item stands on the public list, by its id.
#[derive(Clone, Copy)]
pub struct OnPublicList {
    /// None: it isn't known, or not theirs to change.
    pub shown: Callback<String, Option<bool>>,
    pub set: Callback<(String, bool)>,
    /// The code of the change that didn't save.
    pub failed: Callback<String, Option<String>>,
}

#[component]
pub(super) fn PublicRow(
    list: OnPublicList,
    #[prop(into)] item: Signal<String>,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || t(ui.lang.get(), "cp-shown", None));
    let shown = Memo::new(move |_| list.shown.run(item.get()));
    let on = RwSignal::new(shown.get_untracked().unwrap_or_default());
    // It goes back by itself when the change didn't save.
    Effect::new(move |_| {
        if let Some(now) = shown.get().filter(|now| *now != on.get_untracked()) {
            on.set(now);
        }
    });
    Effect::new(move |_| {
        let now = on.get();
        if shown.get_untracked().is_some_and(|s| s != now) {
            list.set.run((item.get_untracked(), now));
        }
    });
    let there = Memo::new(move |_| shown.get().is_some());
    move || {
        there.get().then(|| {
            view! {
                <ListCard>
                    <div class="row">
                        <span class="row-text"><span class="row-title t-body">{label}</span></span>
                        <Switch on=on label=label disabled=offline />
                    </div>
                </ListCard>
                {move || list.failed.run(item.get()).map(|c| wrong(with_code(ui.lang.get(), "ln-not-saved", &c)))}
            }
        })
    }
}

/// The debug pages: on, off, or a change that didn't save.
#[cfg(debug_assertions)]
pub(super) fn sample(state: &str) -> Option<OnPublicList> {
    let failed = (state == "listnotsaved").then(|| "D-503".to_string());
    let on = RwSignal::new(state != "unlisted");
    (state != "view").then(|| OnPublicList {
        shown: Callback::new(move |_| Some(on.get())),
        set: Callback::new(move |(_, now)| on.set(now)),
        failed: Callback::new(move |_| failed.clone()),
    })
}
