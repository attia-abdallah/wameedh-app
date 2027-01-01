//! PC sidebar (Figma 15:293): 264 wide, or 56 when collapsed (icons with tooltips).
//! The logo, the jump field that opens the command palette (Ctrl K), the main places,
//! then Manage with only the tools the person has powers for, and Settings at the
//! bottom. The caller passes only what the person may see.
//!
//! Folding (abdallah, 11 Dec, option B with E): open, a sidebar toggle ends the logo
//! row; folded, the bulb stays at the top and the open button sits under it, always
//! visible. Clicking anywhere on the folded sidebar that isn't one of its buttons
//! opens it too. The logo is a button: it goes home (Workshops) and never opens it. Rows are 36 tall (design rules: 32 to 36).

use leptos::prelude::*;

use super::logo::Lockup;
use crate::icons::{Icon, IconView};

/// The place that is open was pressed once more.
#[derive(Clone, Copy)]
pub struct PressedAgain(pub Callback<&'static str>);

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
    /// Tools under Manage; empty hides the heading too. It follows the powers, which
    /// arrive after the profile.
    #[prop(into)]
    manage: Signal<Vec<NavItem>>,
    #[prop(into)] manage_label: Signal<String>,
    settings: NavItem,
    selected: RwSignal<&'static str>,
    #[prop(into)] jump_label: Signal<String>,
    on_jump: Callback<()>,
    /// The logo goes home (the first tab); folded, it does not open the sidebar.
    on_home: Callback<()>,
    #[prop(into)] home_label: Signal<String>,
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
    let again = use_context::<PressedAgain>();
    let folded = move || !expanded.get();
    // Hidden parts leave the tab order and the accessibility tree once they have faded.
    let item = move |it: NavItem| {
        let id = it.id;
        let label = it.label;
        view! {
            <button type="button" class="nav-item" aria-current=move || (selected.get() == id).then_some("page")
                title=move || folded().then(|| label.get())
                aria-label=move || label.get()
                on:click=move |_| {
                    if let Some(PressedAgain(again)) = again
                        && selected.get_untracked() == id
                    {
                        again.run(id);
                    }
                    selected.set(id);
                }>
                <IconView icon=it.icon size=20 />
                <span class="nav-label t-label" aria-hidden="true">{label}</span>
            </button>
        }
    };
    let main_view = main.into_iter().map(item).collect_view();

    let tip = move || format!("{} (Ctrl B)", toggle_label.get());
    let toggle = on_toggle.map(|cb| {
        view! {
            <button type="button" class="sidebar-toggle open-only" aria-label=move || toggle_label.get() title=tip
                aria-expanded="true" on:click=move |_| cb.run(())>
                <IconView icon=Icon::Sidebar size=20 />
            </button>
        }
    });
    let open_button = on_toggle.map(|cb| {
        view! {
            <button type="button" class="sidebar-open folded-only" aria-label=move || toggle_label.get() title=tip
                aria-expanded="false" on:click=move |_| cb.run(())>
                <IconView icon=Icon::Sidebar size=20 />
            </button>
        }
    });

    // One object in both states (abdallah, 11 Dec): the sidebar is always laid out 264
    // wide, and folding clips it to 56 (clip-path, so only paint moves). The icon
    // column, the bulb and every row keep their place; labels, the wordmark and the
    // jump field fade, and in the same slots the folded parts fade in.
    view! {
        <div class="sidebar-slot" class:sidebar-folded=folded class:sidebar-hover=force_hover>
            <nav class="sidebar"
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
                    <button type="button" class="brand-home" aria-label=move || home_label.get()
                        title=move || home_label.get() on:click=move |_| on_home.run(())>
                        <span class="brand-lockup open-only" aria-hidden="true"><Lockup /></span>
                        <span class="brand-mark folded-only" aria-hidden="true"></span>
                    </button>
                    {toggle}
                </div>
                <div class="sidebar-jump-slot">
                    <button type="button" class="jump open-only" on:click=move |_| on_jump.run(())>
                        <IconView icon=Icon::Search size=18 />
                        <span class="jump-text t-label-regular">{jump_label}</span>
                        <kbd class="jump-keys t-caption">"Ctrl K"</kbd>
                    </button>
                    {open_button}
                </div>
                <div class="sidebar-gap-8"><hr class="sidebar-rule folded-only" /></div>
                {main_view}
                {move || {
                    let tools = manage.get();
                    (!tools.is_empty()).then(|| view! {
                        <div class="sidebar-gap-16"></div>
                        <div class="sidebar-heading-slot">
                            <p class="sidebar-heading t-caption open-only">{manage_label}</p>
                            <hr class="sidebar-rule folded-only" />
                        </div>
                        {tools.into_iter().map(item).collect_view()}
                    })
                }}
                <div class="sidebar-fill"></div>
                {item(settings)}
            </nav>
        </div>
    }
}
