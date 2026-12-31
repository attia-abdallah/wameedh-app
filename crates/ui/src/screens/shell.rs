//! P0.04 Phone shell (Figma 27:705 full, 27:816 visitor, 27:905 account, 27:990
//! scrolled, 27:1084 loading, 27:1164 offline). The frame every tab screen sits in:
//! the top bar with the tab's large title, the inbox bell and search; the content; the
//! tab bar. Workshops, Projects, Club and Me for visitors and accounts, plus Manage for
//! anyone with a power (screen map, R64, 9 Dec). Inbox is the bell, never a tab. Offline,
//! a quiet line above the title says what still works.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{
    CommandPalette, IconButton, NavItem, PaletteGroup, PaletteItem, Sidebar, Tab, TabBar, TopBar,
    use_ctrl_k,
};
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
    /// The tab draws its own title (Me, as on P0.07 27:2174): no top bar.
    #[prop(optional, into)]
    bare: Signal<bool>,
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

    view! {
        <div class="shell" class:shell-bare=move || bare.get()>
            <Show when=move || offline.get()>
                <p class="offline-line t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    {tr("offline-line")}
                </p>
            </Show>
            {move || (!bare.get()).then(|| view! { <TopBar title=title actions=Box::new(move || view! {
                <InboxBell count=inbox on_click=on_inbox />
                <IconButton icon=Icon::Search label=tr("search") on_click=on_search />
            }.into_any()) /> })}
            <div class="shell-content">{children()}</div>
            {move || {
                let tabs = TabId::all(who.get())
                    .into_iter()
                    .map(|id| Tab { icon: id.icon(), label: tr(id.label_id()) })
                    .collect::<Vec<_>>();
                view! { <TabBar tabs=tabs selected=index
                    on_again=Callback::new(move |_| selected.set(selected.get_untracked())) /> }
            }}
        </div>
    }
}

/// The inbox bell of the phone's top bar (and of Me's own title row): the count of new
/// items beside it, nothing when there are none.
#[component]
pub fn InboxBell(#[prop(into)] count: Signal<u32>, on_click: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || {
        let n = count.get();
        let word = t(ui.lang.get(), "inbox", None);
        if n == 0 { word } else { format!("{word}, {n}") }
    });
    view! {
        <button type="button" class="inbox-bell" aria-label=label title=label
            on:click=move |_| on_click.run(())>
            <IconView icon=Icon::Bell />
            <Show when=move || { count.get() > 0 }>
                <span class="inbox-count" aria-hidden="true">{move || count.get().to_string()}</span>
            </Show>
        </button>
    }
}

/// A tool under Manage on PC; only those the person has powers for are passed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    People,
    /// Workshops in preparation, running and past, with their feedback (abdallah,
    /// 12 Dec: one tool, "Workshop management"; was "In preparation").
    WorkshopManagement,
    CheckIn,
    Media,
    Certificates,
    Logistics,
    Tickets,
    Contacts,
    OfficialPapers,
    Timetables,
    AuditLog,
}

impl Tool {
    /// The sidebar's order (Figma P0.05, 12 Dec).
    pub const ALL: [Tool; 11] = [
        Tool::People,
        Tool::WorkshopManagement,
        Tool::CheckIn,
        Tool::Media,
        Tool::Certificates,
        Tool::Logistics,
        Tool::Tickets,
        Tool::Contacts,
        Tool::OfficialPapers,
        Tool::Timetables,
        Tool::AuditLog,
    ];
    /// The tools these powers open, in the sidebar's order. The app admin gets all.
    pub fn for_powers(p: &wameedh_supa::people::MyPowers) -> Vec<Tool> {
        Tool::ALL
            .into_iter()
            .filter(|t| match t {
                Tool::People => p.people() || p.sees("change_email"),
                Tool::WorkshopManagement => p.sees("workshops") || p.asked || !p.some.is_empty(),
                Tool::CheckIn => p.sees_somewhere("attendance"),
                Tool::Media => p.sees("pictures"),
                Tool::Certificates => {
                    p.certificates()
                        || p.sees("certificate_designs")
                        || p.sees_somewhere("feedback")
                }
                Tool::Logistics => p.sees("inventory"),
                Tool::Tickets => p.sees("tickets"),
                Tool::Contacts => p.sees("contacts") || p.contacts,
                Tool::OfficialPapers => p.sees("archive"),
                Tool::Timetables => p.sees("schedules") || p.timetables,
                Tool::AuditLog => p.sees("audit_log"),
            })
            .collect()
    }
    /// Its section's key in the sidebar ("people").
    pub fn key(self) -> &'static str {
        self.parts().0
    }
    /// The tool's name ("tool-people").
    pub fn label_id(self) -> &'static str {
        self.parts().2
    }
    /// The line under its name on the phone's Manage (P1.10): "tool-people-line".
    pub fn line_id(self) -> &'static str {
        match self {
            Tool::People => "tool-people-line",
            Tool::WorkshopManagement => "tool-workshops-line",
            Tool::CheckIn => "tool-checkin-line",
            Tool::Media => "tool-media-line",
            Tool::Certificates => "tool-certificates-line",
            Tool::Logistics => "tool-logistics-line",
            Tool::Tickets => "tool-tickets-line",
            Tool::Contacts => "tool-contacts-line",
            Tool::OfficialPapers => "tool-papers-line",
            Tool::Timetables => "tool-timetables-line",
            Tool::AuditLog => "tool-audit-line",
        }
    }
    fn parts(self) -> (&'static str, Icon, &'static str) {
        match self {
            Tool::People => ("people", Icon::Me, "tool-people"),
            Tool::WorkshopManagement => ("workshop-management", Icon::Workshop, "tool-workshops"),
            Tool::CheckIn => ("checkin", Icon::Qr, "tool-checkin"),
            Tool::Media => ("media", Icon::Media, "tool-media"),
            Tool::Certificates => ("certificates", Icon::Certificate, "tool-certificates"),
            Tool::Logistics => ("logistics", Icon::Component, "tool-logistics"),
            Tool::Tickets => ("tickets", Icon::Letter, "tool-tickets"),
            Tool::Contacts => ("contacts", Icon::At, "tool-contacts"),
            Tool::OfficialPapers => ("papers", Icon::Cards, "tool-papers"),
            Tool::Timetables => ("timetables", Icon::Calendar, "tool-timetables"),
            Tool::AuditLog => ("audit", Icon::List, "tool-audit"),
        }
    }
}

/// P0.05 PC shell (Figma 27:1264 full, 27:1451 empty inspector, 27:1587 collapsed,
/// 557:141692 collapsed and hovered, 135:28544 loading, 135:28744 offline). The window frame is the system's own
/// (Tauri keeps its decorations), so the app starts under it: the sidebar (R64:
/// Workshops, Projects, Club, Inbox, Me, then Manage), and the section beside it,
/// usually a list pane with the inspector of the picked item.
#[component]
pub fn PcShell(
    /// Open or folded; the toggle, Ctrl B and (with P0.06) Ctrl K change it.
    expanded: RwSignal<bool>,
    /// Shows the folded sidebar as hovered (debug page only).
    #[prop(optional)]
    force_hover: bool,
    /// Manage tools the person has powers for; none hides Manage.
    #[prop(into)]
    tools: Signal<Vec<Tool>>,
    selected: RwSignal<&'static str>,
    /// Pages the palette opens that the sidebar doesn't list (P0.33 Powers list).
    #[prop(optional, into)]
    pages: Signal<Vec<PaletteItem>>,
    children: Children,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // Ctrl K, or the jump field, opens the command palette (P0.06).
    let palette = RwSignal::new(false);
    let query = RwSignal::new(String::new());
    use_ctrl_k(palette);
    let on_jump = Callback::new(move |_| palette.set(true));
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let nav = move |id, icon, key| NavItem {
        id,
        icon,
        label: tr(key),
    };
    let main = vec![
        nav("workshops", Icon::Workshop, "tab-workshops"),
        nav("projects", Icon::Projects, "tab-projects"),
        nav("club", Icon::Club, "tab-club"),
        nav("inbox", Icon::Inbox, "inbox"),
        nav("me", Icon::Me, "tab-me"),
    ];
    let manage = Signal::derive(move || {
        tools
            .get()
            .into_iter()
            .map(|tool| {
                let (id, icon, key) = tool.parts();
                nav(id, icon, key)
            })
            .collect::<Vec<_>>()
    });
    let toggle = Callback::new(move |_| expanded.update(|open| *open = !*open));
    // Ctrl B folds and opens the sidebar, as in most desktop apps.
    let keys = window_event_listener(leptos::ev::keydown, move |e| {
        if e.ctrl_key() && !e.alt_key() && !e.shift_key() && e.key().eq_ignore_ascii_case("b") {
            e.prevent_default();
            toggle.run(());
        }
    });
    on_cleanup(move || keys.remove());
    let toggle_label = Signal::derive(move || {
        let id = if expanded.get() {
            "sidebar-collapse"
        } else {
            "sidebar-open"
        };
        t(ui.lang.get(), id, None)
    });
    // Each phase adds its results; for now the palette knows the sidebar command.
    let groups = Signal::derive(move || {
        let lang = ui.lang.get();
        let q = query.get().trim().to_lowercase();
        let actions: Vec<PaletteItem> = [(
            Icon::Sidebar,
            toggle_label.get(),
            Some("Ctrl B".to_string()),
            toggle,
        )]
        .into_iter()
        .filter(|(_, title, _, _)| q.is_empty() || title.to_lowercase().contains(&q))
        .map(|(icon, title, meta, run)| PaletteItem {
            icon,
            title,
            meta,
            run,
        })
        .chain(
            pages
                .get()
                .into_iter()
                .filter(|p| q.is_empty() || p.title.to_lowercase().contains(&q)),
        )
        .collect();
        if actions.is_empty() {
            return Vec::new();
        }
        vec![PaletteGroup {
            heading: t(lang, "palette-actions", None),
            items: actions,
        }]
    });
    let no_results = Signal::derive(move || {
        let q = query.get();
        if q.trim().is_empty() || !groups.with(Vec::is_empty) {
            return None;
        }
        let lang = ui.lang.get();
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("query", q.trim().to_string());
        Some((
            t(lang, "palette-none", Some(&args)),
            t(lang, "palette-none-hint", None),
        ))
    });
    // A new opening starts from an empty field.
    Effect::new(move |_| {
        if !palette.get() {
            query.set(String::new());
        }
    });
    // The section slides with the sidebar's edge instead of jumping (only transform
    // moves): it takes its new place at once, starts where it was, and glides there.
    let main_ref = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |was: Option<bool>| {
        let open = expanded.get();
        if let (Some(was), Some(el)) = (was, main_ref.get_untracked())
            && was != open
        {
            let rtl = ui.lang.get_untracked().dir() == wameedh_core::Dir::Rtl;
            let mut shift = if open { -208 } else { 208 };
            if rtl {
                shift = -shift;
            }
            let reduce = web_sys::window()
                .and_then(|w| {
                    w.match_media("(prefers-reduced-motion: reduce)")
                        .ok()
                        .flatten()
                })
                .is_some_and(|m| m.matches());
            if !reduce {
                let style = web_sys::HtmlElement::style(&el);
                let _ = style.set_property("transition", "none");
                let _ = style.set_property("transform", &format!("translateX({shift}px)"));
                let _ = el.offset_width();
                let curve = if open {
                    "var(--t-ui)"
                } else {
                    "var(--t-close)"
                };
                let _ = style.set_property("transition", &format!("transform {curve}"));
                let _ = style.set_property("transform", "none");
            }
        }
        open
    });
    view! {
        <div class="pc-shell">
            <Sidebar expanded=expanded.into() main=main manage=manage manage_label=tr("tab-manage")
                settings=nav("settings", Icon::Manage, "settings") selected=selected
                jump_label=tr("jump") on_jump=on_jump
                on_home=Callback::new(move |_| selected.set("workshops")) home_label=tr("home") on_toggle=toggle toggle_label=toggle_label
                force_hover=force_hover />
            <div class="pc-main" node_ref=main_ref>{children()}<crate::shared::names::OverThePage phone=false /></div>
            <CommandPalette open=palette query=query groups=groups label=tr("jump")
                placeholder=tr("palette-placeholder") no_results=no_results />
        </div>
    }
}

/// The sidebar's open or folded state, remembered on this device.
pub fn use_sidebar() -> RwSignal<bool> {
    let open = RwSignal::new(crate::prefs::sidebar_open());
    Effect::new(move |_| crate::prefs::store_sidebar_open(open.get()));
    open
}

/// The list side of a PC section: the section's large title, the offline message
/// when there is no connection, then the list (440 wide, hairline at its end).
#[component]
pub fn ListPane(
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] offline: Signal<bool>,
    /// Nothing picked yet (P0.07, decided 11 Dec): the list alone, 32 by 40 in, its
    /// field and rows 640 wide; picking an item brings the inspector beside it.
    #[prop(optional, into)]
    alone: Signal<bool>,
    /// A click on the list's empty space: closes the inspector beside it.
    #[prop(optional)]
    on_empty_click: Option<Callback<()>>,
    children: Children,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    // The web keeps what it loaded, not "your tickets", so it says so (P0.07).
    let offline_key = if is_web() {
        "offline-web"
    } else {
        "offline-pc"
    };
    view! {
        <section class="list-pane" class:list-alone=move || alone.get()
            on:click=move |ev| if let Some(cb) = on_empty_click && on_empty(&ev) { cb.run(()) }>
            <h1 class="t-large-title">{title}</h1>
            <Show when=move || offline.get()>
                <p class="offline-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{move || t(ui.lang.get(), offline_key, None)}</span>
                </p>
            </Show>
            {children()}
        </section>
    }
}

/// In a browser (app.wameedh.tech), not inside the Tauri app. The debug page can
/// force it with `?web` in the address.
pub fn is_web() -> bool {
    let w = window();
    let tauri = js_sys::Reflect::has(&w, &"__TAURI_INTERNALS__".into()).unwrap_or(false);
    let forced = w.location().search().is_ok_and(|q| q.contains("web"));
    forced || !tauri
}

/// iOS Safari before Wameedh is on the Home Screen: the only way to get push there
/// is to add it, so Me starts with a card that says how (P0.07).
pub fn needs_home_screen() -> bool {
    let w = window();
    let ua = w.navigator().user_agent().unwrap_or_default();
    let ios = ua.contains("iPhone") || ua.contains("iPad");
    let standalone = js_sys::Reflect::get(&w.navigator(), &"standalone".into())
        .ok()
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    ios && !standalone && is_web()
}

/// The Add to Home Screen card (P0.07, 27:2190): first in Me, only in Safari.
#[component]
pub fn HomeScreenCard() -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <section class="home-card">
            <h2 class="home-card-title t-body-strong"><IconView icon=Icon::Share size=20 />
                {move || t(ui.lang.get(), "homescreen-title", None)}</h2>
            <p class="t-body">{move || t(ui.lang.get(), "homescreen-body", None)}</p>
        </section>
    }
}

/// Whether a click landed on empty space: not on a row, a button, a field, a link or
/// anything else that does something. A click on empty space beside an inspector closes
/// it (abdallah, 16 Dec: "when i click in an empty space it collapses that right menu,
/// not just in people but in general").
pub fn on_empty(ev: &web_sys::MouseEvent) -> bool {
    use wasm_bindgen::JsCast;
    const ACTIVE: &str = "a, button, input, select, textarea, label, summary, dialog, \
        [role=row], [role=button], [role=option], [role=menu], [role=listbox], [role=tab], \
        [tabindex], .menu, .menu-away, aside, .inspector";
    // Selecting text isn't a click on empty space.
    let selecting = window()
        .get_selection()
        .ok()
        .flatten()
        .is_some_and(|s| !s.is_collapsed());
    !selecting
        && ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| el.closest(ACTIVE).ok().flatten().is_none())
}

/// Closes a side panel on PC, from its top corner (abdallah, 24 Dec: "shouldn't the side
/// thing have a visual thing or button to close it"). Escape closes it too, unless a menu
/// or a dialog is open, or someone is typing: there it is theirs.
#[component]
pub fn PanelClose(on_close: Callback<()>) -> impl IntoView {
    use wasm_bindgen::{JsCast, closure::Closure};
    const THEIRS: &str = "input, textarea, select, [contenteditable]";
    const OPEN: &str = "dialog[open], [role=dialog], [role=menu], .menu";
    let ui = expect_context::<crate::app::Ui>();
    let keys =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |ev: web_sys::KeyboardEvent| {
            let typing = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|el| el.closest(THEIRS).ok().flatten().is_some());
            let covered = document().query_selector(OPEN).ok().flatten().is_some();
            if ev.key() == "Escape" && !typing && !covered {
                on_close.run(());
            }
        });
    // Heard on the way down: on the way up, a menu this Escape closes is gone already.
    let _ = window().add_event_listener_with_callback_and_bool(
        "keydown",
        keys.as_ref().unchecked_ref(),
        true,
    );
    let keys = StoredValue::new_local(keys);
    on_cleanup(move || {
        let _ = keys.try_with_value(|k| {
            window().remove_event_listener_with_callback_and_bool(
                "keydown",
                k.as_ref().unchecked_ref(),
                true,
            )
        });
    });
    view! {
        <div class="panel-close">
            <IconButton icon=Icon::Close label=Signal::derive(move || t(ui.lang.get(), "panel-close", None))
                on_click=on_close />
        </div>
    }
}

/// The detail beside the list on PC.
#[component]
pub fn Inspector(children: Children) -> impl IntoView {
    view! { <section class="inspector">{children()}</section> }
}

/// The inspector before anything is picked: the section's icon and one line.
#[component]
pub fn InspectorEmpty(icon: Icon, #[prop(into)] text: Signal<String>) -> impl IntoView {
    view! {
        <div class="inspector-empty">
            <IconView icon=icon size=32 />
            <p class="t-body">{text}</p>
        </div>
    }
}

/// Phone or PC: from 840 wide the app is laid out for PC (sidebar, split view), as
/// the launch and first opening already switch at 840. Two layouts, never one
/// stretched.
pub fn use_pc() -> Signal<bool> {
    let wide = || {
        window()
            .inner_width()
            .ok()
            .and_then(|w| w.as_f64())
            .is_some_and(|w| w >= 840.0)
    };
    let pc = RwSignal::new(wide());
    let handle = window_event_listener(leptos::ev::resize, move |_| {
        let now = wide();
        if pc.get_untracked() != now {
            pc.set(now);
        }
    });
    on_cleanup(move || handle.remove());
    pc.into()
}
