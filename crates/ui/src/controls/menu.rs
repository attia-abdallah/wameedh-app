//! Choice menu (P0.30 "filter open", 699:54581 and 699:55750): what a filter or a
//! Select opens, never the browser's own list (abdallah, 14 Dec). On PC a menu under
//! the control: Raised, hairline, radius 12, 4 in, rows 40 with radius 8 (concentric),
//! the chosen row carries a check at its end. On a phone the same rows, 48 tall, in a
//! Sheet titled with the control's name. It fades and rises 4 px in 180 ms ease-out
//! (design-rules: a menu fades and rises from where it opens); Esc and a tap outside
//! close it; arrow keys move between rows.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

use super::sheet::Sheet;
use crate::icons::{Icon, IconView};

/// Joins the values of a menu where several can be picked.
pub const MANY_SEP: &str = "\u{1f}";

/// The values picked in a menu where several can be picked, in the order picked.
pub fn split_many(all: &str) -> Vec<String> {
    all.split(MANY_SEP)
        .filter(|v| !v.is_empty())
        .map(str::to_string)
        .collect()
}

#[component]
pub fn ChoiceMenu(
    /// The control's name: the sheet's title on a phone, the list's label everywhere.
    #[prop(into)]
    title: Signal<String>,
    /// (value, label) in order.
    #[prop(into)]
    options: Signal<Vec<(String, String)>>,
    value: RwSignal<String>,
    open: RwSignal<bool>,
    /// A phone shows the choices in a sheet.
    #[prop(into)]
    phone: Signal<bool>,
    /// As wide as its control (a Select), instead of 220.
    #[prop(optional)]
    wide: bool,
    /// Several can be picked (P0.43 "is one of"): `value` holds them joined by
    /// [`MANY_SEP`], picking toggles one and the menu stays open.
    #[prop(optional)]
    many: bool,
) -> impl IntoView {
    let list = NodeRef::<html::Div>::new();
    let pick = move |v: String| {
        if many {
            value.update(|all| {
                let mut picked = split_many(all);
                match picked.iter().position(|p| *p == v) {
                    Some(i) => {
                        picked.remove(i);
                    }
                    None => picked.push(v),
                }
                *all = picked.join(MANY_SEP);
            });
        } else {
            value.set(v);
            open.set(false);
        }
    };
    let rows = move |tall: bool| {
        options
            .get()
            .into_iter()
            .map(|(v, l)| {
                let chosen = {
                    let v = v.clone();
                    move || {
                        if many {
                            value.with(|all| split_many(all).contains(&v))
                        } else {
                            value.get() == v
                        }
                    }
                };
                let v2 = v.clone();
                view! {
                    <button type="button" role="option" class="menu-row t-body" class:menu-row-tall=tall
                        aria-selected=move || if chosen() { "true" } else { "false" }
                        on:click=move |_| pick(v2.clone())>
                        <span>{l}</span>
                        <IconView icon=Icon::Check size=20 />
                    </button>
                }
            })
            .collect_view()
    };

    // Focus the chosen row when the menu opens, so the keyboard starts there.
    Effect::new(move |_| {
        if !open.get() || phone.get() {
            return;
        }
        request_animation_frame(move || {
            let Some(el) = list.get_untracked() else {
                return;
            };
            let target = el
                .query_selector("[aria-selected=\"true\"]")
                .ok()
                .flatten()
                .or_else(|| el.query_selector(".menu-row").ok().flatten());
            if let Some(b) = target.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                let _ = b.focus();
            }
        });
    });
    let keys = move |ev: leptos::ev::KeyboardEvent| {
        let key = ev.key();
        if key == "Escape" || key == "Tab" {
            open.set(false);
            return;
        }
        if key != "ArrowDown" && key != "ArrowUp" {
            return;
        }
        ev.prevent_default();
        let Some(el) = list.get_untracked() else {
            return;
        };
        let Ok(all) = el.query_selector_all(".menu-row") else {
            return;
        };
        let n = all.length();
        if n == 0 {
            return;
        }
        let active = document().active_element();
        let mut at = None;
        for i in 0..n {
            if let (Some(node), Some(a)) = (all.item(i), active.as_ref())
                && node.is_same_node(Some(a))
            {
                at = Some(i);
            }
        }
        let next = match (at, key.as_str()) {
            (Some(i), "ArrowDown") => (i + 1) % n,
            (Some(i), _) => (i + n - 1) % n,
            (None, _) => 0,
        };
        if let Some(b) = all
            .item(next)
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = b.focus();
        }
    };

    // The sheet keeps its own switch; closing it (swipe, scrim, Esc) closes the menu.
    let sheet_open = RwSignal::new(false);
    Effect::new(move |_| {
        let want = open.get() && phone.get();
        if sheet_open.get_untracked() != want {
            sheet_open.set(want);
        }
    });
    Effect::new(move |prev: Option<bool>| {
        let now = sheet_open.get();
        if prev == Some(true) && !now && open.get_untracked() && phone.get_untracked() {
            open.set(false);
        }
        now
    });

    view! {
        <Show when=move || open.get() && !phone.get()>
            <div class="menu-away" on:click=move |_| open.set(false)></div>
            <div class="menu" class:menu-wide=wide role="listbox" aria-label=title
                aria-multiselectable=many.then_some("true") node_ref=list on:keydown=keys>
                {rows(false)}
            </div>
        </Show>
        <Sheet open=sheet_open title=title>
            <div class="menu-sheet" role="listbox" aria-label=title>{move || rows(true)}</div>
        </Sheet>
    }
}
