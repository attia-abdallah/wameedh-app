//! Command palette (Figma 16:155; the screen is P0.06): Ctrl K on PC and web, 640
//! wide, 108 below the top of the window, over the page scrim at 60%. Keyboard first:
//! arrows move, Enter runs, Esc closes. It opens in 0 ms. The caller builds the
//! results from the query and lists only what the person's powers allow.
//!
//! States (P0.06): recent (empty field, its placeholder, recent items and actions),
//! no results (a line and a hint inside the panel), searching (skeleton rows) and
//! offline (a message under the field, then what is saved on this device).

use leptos::html;
use leptos::prelude::*;

use super::SkeletonRow;
use crate::icons::{Icon, IconView};

#[derive(Clone)]
pub struct PaletteItem {
    pub icon: Icon,
    pub title: String,
    /// Muted text at the end: a status, or the item's shortcut.
    pub meta: Option<String>,
    pub run: Callback<()>,
}

#[derive(Clone)]
pub struct PaletteGroup {
    pub heading: String,
    pub items: Vec<PaletteItem>,
}

#[component]
pub fn CommandPalette(
    open: RwSignal<bool>,
    query: RwSignal<String>,
    #[prop(into)] groups: Signal<Vec<PaletteGroup>>,
    /// The field's accessible name.
    #[prop(into)]
    label: Signal<String>,
    /// Shown in the empty field.
    #[prop(optional, into)]
    placeholder: Signal<String>,
    /// Results are on their way: skeleton rows replace them.
    #[prop(optional, into)]
    loading: Signal<bool>,
    /// The offline message, shown under the field when there is no connection.
    #[prop(optional, into)]
    offline: Signal<Option<String>>,
    /// The line and the hint shown when the query matches nothing.
    #[prop(optional, into)]
    no_results: Signal<Option<(String, String)>>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let input = NodeRef::<html::Input>::new();
    let active = RwSignal::new(0usize);
    let flat = move || groups.with(|g| g.iter().flat_map(|g| g.items.clone()).collect::<Vec<_>>());

    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        if open.get() {
            if !d.open() {
                active.set(0);
                let _ = d.show_modal();
                if let Some(i) = input.get_untracked() {
                    let _ = i.focus();
                }
            }
        } else if d.open() {
            d.close();
        }
    });
    // A new query starts again from the first result.
    Effect::new(move |_| {
        query.track();
        active.set(0);
    });

    let run = move |i: usize| {
        if let Some(item) = flat().get(i) {
            open.set(false);
            item.run.run(());
        }
    };
    let on_key = move |ev: leptos::ev::KeyboardEvent| {
        let count = flat().len();
        match ev.key().as_str() {
            "ArrowDown" if count > 0 => {
                ev.prevent_default();
                active.update(|a| *a = (*a + 1) % count);
            }
            "ArrowUp" if count > 0 => {
                ev.prevent_default();
                active.update(|a| *a = (*a + count - 1) % count);
            }
            "Enter" => {
                ev.prevent_default();
                run(active.get_untracked());
            }
            _ => {}
        }
    };

    let list = move || {
        let mut index = 0usize;
        groups
            .get()
            .into_iter()
            .map(|g| {
                let rows = g
                    .items
                    .into_iter()
                    .map(|item| {
                        let i = index;
                        index += 1;
                        view! {
                            <li class="palette-row" role="option" aria-selected=move || if active.get() == i { "true" } else { "false" }
                                on:mousemove=move |_| active.set(i) on:click=move |_| run(i)>
                                <IconView icon=item.icon size=20 />
                                <span class="palette-title t-body">{item.title}</span>
                                {item.meta.map(|m| view! { <span class="palette-meta t-caption">{m}</span> })}
                            </li>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="palette-group">
                        <p class="palette-heading t-caption">{g.heading}</p>
                        <ul role="listbox">{rows}</ul>
                    </div>
                }
            })
            .collect_view()
    };

    view! {
        <dialog class="palette" node_ref=dialog
            on:cancel=move |ev: leptos::ev::Event| { ev.prevent_default(); open.set(false); }
            on:click=move |ev| {
                if let Some(d) = dialog.get_untracked()
                    && ev.target().is_some_and(|t| t == ****d)
                {
                    open.set(false)
                }
            }>
            <div class="palette-box">
                <div class="palette-input">
                    <IconView icon=Icon::Search />
                    <input class="field-input t-body" node_ref=input type="text" role="combobox" aria-expanded="true"
                        aria-label=move || label.get()
                        placeholder=move || placeholder.get()
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                        on:keydown=on_key />
                </div>
                {move || offline.get().map(|m| view! {
                    <p class="palette-offline t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{m}</span>
                    </p>
                })}
                {move || if loading.get() {
                    (0..4).map(|_| view! { <SkeletonRow /> }).collect_view().into_any()
                } else if let Some((line, hint)) = no_results.get() {
                    view! {
                        <div class="palette-none" role="status">
                            <p class="t-body">{line}</p>
                            <p class="t-caption">{hint}</p>
                        </div>
                    }.into_any()
                } else {
                    list().into_any()
                }}
            </div>
        </dialog>
    }
}

/// Opens the palette on Ctrl K (Cmd K on a Mac keyboard), from anywhere.
pub fn use_ctrl_k(open: RwSignal<bool>) {
    let handle = window_event_listener(leptos::ev::keydown, move |ev| {
        if (ev.ctrl_key() || ev.meta_key()) && ev.key().eq_ignore_ascii_case("k") {
            ev.prevent_default();
            open.update(|o| *o = !*o);
        }
    });
    on_cleanup(move || handle.remove());
}
