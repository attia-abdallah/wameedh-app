//! P0.04 Phone shell (Figma 27:705 full, 27:816 visitor, 27:905 account, 27:990
//! scrolled, 27:1084 loading, 27:1164 offline). The frame every tab screen sits in:
//! the top bar with the tab's large title, the inbox bell and search; the content; the
//! tab bar. Workshops, Projects, Club and Me for visitors and accounts, plus Manage for
//! anyone with a power (screen map, R64, 9 Dec). Inbox is the bell, never a tab. Offline,
//! a quiet line above the title says what still works.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{IconButton, Tab, TabBar, TopBar};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

/// Who is looking decides the tabs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Who {
    Visitor,
    Account,
    /// Holds at least one power, so sees Manage.
    PowerHolder,
}

/// The tabs, in order. Manage sits before Me.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TabId {
    Workshops,
    Projects,
    Club,
    Manage,
    Me,
}

impl TabId {
    pub fn all(who: Who) -> Vec<TabId> {
        let mut tabs = vec![TabId::Workshops, TabId::Projects, TabId::Club];
        if who == Who::PowerHolder {
            tabs.push(TabId::Manage);
        }
        tabs.push(TabId::Me);
        tabs
    }
    fn icon(self) -> Icon {
        match self {
            TabId::Workshops => Icon::Workshop,
            TabId::Projects => Icon::Projects,
            TabId::Club => Icon::Club,
            TabId::Manage => Icon::Manage,
            TabId::Me => Icon::Me,
        }
    }
    pub fn label_id(self) -> &'static str {
        match self {
            TabId::Workshops => "tab-workshops",
            TabId::Projects => "tab-projects",
            TabId::Club => "tab-club",
            TabId::Manage => "tab-manage",
            TabId::Me => "tab-me",
        }
    }
}

#[component]
pub fn PhoneShell(
    who: Signal<Who>,
    selected: RwSignal<TabId>,
    /// New items in the inbox; nothing shows next to the bell when there are none.
    #[prop(into)]
    inbox: Signal<u32>,
    #[prop(into)] offline: Signal<bool>,
    on_inbox: Callback<()>,
    on_search: Callback<()>,
    children: Children,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let title = Signal::derive(move || t(ui.lang.get(), selected.get().label_id(), None));

    // The tab bar works by position; keep it in step with the tab id.
    let index = RwSignal::new(0usize);
    Effect::new(move |_| {
        let tabs = TabId::all(who.get());
        let i = tabs.iter().position(|t| *t == selected.get()).unwrap_or(0);
        if index.get_untracked() != i {
            index.set(i);
        }
    });
    Effect::new(move |_| {
        let i = index.get();
        if let Some(t) = TabId::all(who.get_untracked()).get(i).copied()
            && selected.get_untracked() != t
        {
            selected.set(t);
        }
    });

    let bell_label = Signal::derive(move || {
        let n = inbox.get();
        let word = t(ui.lang.get(), "inbox", None);
        if n == 0 { word } else { format!("{word}, {n}") }
    });

    view! {
        <div class="shell">
            <Show when=move || offline.get()>
                <p class="offline-line t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    {tr("offline-line")}
                </p>
            </Show>
            <TopBar title=title actions=Box::new(move || view! {
                <button type="button" class="inbox-bell" aria-label=bell_label title=bell_label
                    on:click=move |_| on_inbox.run(())>
                    <IconView icon=Icon::Bell />
                    <Show when=move || { inbox.get() > 0 }>
                        <span class="inbox-count" aria-hidden="true">{move || inbox.get().to_string()}</span>
                    </Show>
                </button>
                <IconButton icon=Icon::Search label=tr("search") on_click=on_search />
            }.into_any()) />
            <div class="shell-content">{children()}</div>
            {move || {
                let tabs = TabId::all(who.get())
                    .into_iter()
                    .map(|id| Tab { icon: id.icon(), label: tr(id.label_id()) })
                    .collect::<Vec<_>>();
                view! { <TabBar tabs=tabs selected=index /> }
            }}
        </div>
    }
}
