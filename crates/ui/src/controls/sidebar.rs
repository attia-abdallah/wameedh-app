//! PC sidebar (Figma 15:293): 264 wide, or 56 when collapsed (icons with tooltips).
//! The logo, the jump field that opens the command palette (Ctrl K), the main places,
//! then Manage with only the tools the person has powers for, and Settings at the
//! bottom. The caller passes only what the person may see.
//!
//! Folding (abdallah, 11 Dec, option B with E): open, a sidebar toggle ends the logo
//! row; folded, the bulb stays at the top and the open button sits under it, always
//! visible. Clicking anywhere on the folded sidebar that isn't one of its buttons
//! opens it too. Rows are 36 tall (design rules: 32 to 36).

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
    /// Folds or opens the sidebar; none shows no toggle.
    #[prop(optional)]
    on_toggle: Option<Callback<()>>,
    /// "Collapse the sidebar" when open, "Open the sidebar" when folded.
    #[prop(optional, into)]
    toggle_label: Signal<String>,
    /// Shows the folded sidebar as if hovered (the debug page's `hover` state).
    #[prop(optional)]
    force_hover: bool,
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

    let tip = move || format!("{} (Ctrl B)", toggle_label.get());
    let toggle = move || {
        on_toggle.map(|cb| {
            view! {
                <button type="button" class="sidebar-toggle" aria-label=move || toggle_label.get() title=tip
                    aria-expanded="true" on:click=move |_| cb.run(())>
                    <IconView icon=Icon::Sidebar size=20 />
                </button>
            }
        })
    };
    let folded = move || {
        match on_toggle {
        Some(cb) => view! {
            <button type="button" class="sidebar-open" aria-label=move || toggle_label.get() title=tip
                aria-expanded="false" on:click=move |_| cb.run(())>
                <IconView icon=Icon::Sidebar size=20 />
            </button>
        }
        .into_any(),
        None => ().into_any(),
    }
    };

    view! {
        <nav class="sidebar" class:sidebar-collapsed=move || !expanded.get() class:sidebar-hover=force_hover
            on:click=move |ev| {
                use wasm_bindgen::JsCast;
                let on_button = ev
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|el| el.closest("button").ok().flatten().is_some());
                if !expanded.get_untracked() && !on_button && let Some(cb) = on_toggle {
                    cb.run(());
                }
            }>
            <div class="sidebar-brand">
                <Show when=move || expanded.get() fallback=|| view! { <SmallMark /> }>
                    <Lockup />
                    {toggle()}
                </Show>
            </div>
            <Show when=move || expanded.get() fallback=move || view! {
                {folded()}
                <div class="sidebar-gap-4"></div>
                <hr class="sidebar-rule" />
                <div class="sidebar-gap-4"></div>
            }>
                <button type="button" class="jump" on:click=move |_| on_jump.run(())>
                    <IconView icon=Icon::Search size=18 />
                    <span class="jump-text t-label-regular">{jump_label}</span>
                    <kbd class="jump-keys t-caption">"Ctrl K"</kbd>
                </button>
                <div class="sidebar-gap-8"></div>
            </Show>
            {main_view}
            {has_manage.then(|| view! {
                <Show when=move || expanded.get() fallback=|| view! {
                    <div class="sidebar-gap-4"></div>
                    <hr class="sidebar-rule" />
                    <div class="sidebar-gap-4"></div>
                }>
                    <div class="sidebar-gap-16"></div>
                    <p class="sidebar-heading t-caption">{manage_label}</p>
                </Show>
                {manage_view}
            })}
            <div class="sidebar-fill"></div>
            {item(settings)}
        </nav>
    }
}
