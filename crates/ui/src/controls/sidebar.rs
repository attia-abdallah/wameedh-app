//! PC sidebar (Figma 15:293): 264 wide, or 72 when collapsed (icons with tooltips).
//! The logo, the jump field that opens the command palette (Ctrl K), the main places,
//! then Manage with only the tools the person has powers for, and Settings at the
//! bottom. The caller passes only what the person may see.

use leptos::prelude::*;

use super::logo::{Lockup, SmallMark};
use crate::icons::{Icon, IconView};

#[derive(Clone)]
pub struct NavItem {
    pub id: &'static str,
    pub icon: Icon,
    pub label: Signal<String>,
}

#[component]
pub fn Sidebar(
    expanded: Signal<bool>,
    main: Vec<NavItem>,
    /// Tools under Manage; empty hides the heading too.
    manage: Vec<NavItem>,
    #[prop(into)] manage_label: Signal<String>,
    settings: NavItem,
    selected: RwSignal<&'static str>,
    #[prop(into)] jump_label: Signal<String>,
    on_jump: Callback<()>,
) -> impl IntoView {
    let item = move |it: NavItem| {
        let id = it.id;
        let label = it.label;
        view! {
            <button type="button" class="nav-item" aria-current=move || (selected.get() == id).then_some("page")
                title=move || (!expanded.get()).then(|| label.get())
                aria-label=move || label.get()
                on:click=move |_| selected.set(id)>
                <IconView icon=it.icon size=20 />
                <Show when=move || expanded.get()>
                    <span class="t-label">{label}</span>
                </Show>
            </button>
        }
    };
    let has_manage = !manage.is_empty();
    let main_view = main.into_iter().map(item).collect_view();
    let manage_view = manage.into_iter().map(item).collect_view();

    view! {
        <nav class="sidebar" class:sidebar-collapsed=move || !expanded.get()>
            <div class="sidebar-brand">
                <Show when=move || expanded.get() fallback=|| view! { <SmallMark /> }>
                    <Lockup />
                </Show>
            </div>
            <Show when=move || expanded.get()>
                <button type="button" class="jump" on:click=move |_| on_jump.run(())>
                    <IconView icon=Icon::Search size=18 />
                    <span class="jump-text t-label-regular">{jump_label}</span>
                    <kbd class="jump-keys t-caption">"Ctrl K"</kbd>
                </button>
            </Show>
            <div class="sidebar-gap-8"></div>
            {main_view}
            {has_manage.then(|| view! {
                <div class="sidebar-gap-16"></div>
                <Show when=move || expanded.get() fallback=|| view! { <hr class="sidebar-rule" /> }>
                    <p class="sidebar-heading t-caption">{manage_label}</p>
                </Show>
                {manage_view}
            })}
            <div class="sidebar-fill"></div>
            {item(settings)}
        </nav>
    }
}
