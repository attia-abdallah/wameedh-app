//! Tab bar on the phone (Figma 15:144). A plain bar of equal tabs, a thin ink indicator
//! over the selected one, glass over the content scrolling behind it. Visitors, account
//! holders and people with a power see different sets of tabs; the caller decides
//! which. Tab switches are instant.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

#[derive(Clone)]
pub struct Tab {
    pub icon: Icon,
    pub label: Signal<String>,
}

#[component]
pub fn TabBar(
    tabs: Vec<Tab>,
    selected: RwSignal<usize>,
    /// The selected tab, tapped again: back to its first screen.
    #[prop(optional)]
    on_again: Option<Callback<()>>,
) -> impl IntoView {
    let items = tabs
        .into_iter()
        .enumerate()
        .map(|(i, tab)| {
            let on = move || selected.get() == i;
            view! {
                <button type="button" class="tab" aria-current=move || on().then_some("page")
                    on:click=move |_| match on_again {
                        Some(again) if selected.get_untracked() == i => again.run(()),
                        _ => selected.set(i),
                    }>
                    <IconView icon=tab.icon />
                    <span class="t-caption">{tab.label}</span>
                </button>
            }
        })
        .collect_view();
    view! { <nav class="tab-bar">{items}</nav> }
}
