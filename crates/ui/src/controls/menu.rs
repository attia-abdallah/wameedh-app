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

/// Lower case without accents, so "Belkacem" finds "belkacem" and "é" finds "e".
pub(crate) fn plain(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'à' | 'á' | 'â' | 'ä' | 'ã' => 'a',
            'ç' => 'c',
            'è' | 'é' | 'ê' | 'ë' => 'e',
            'ì' | 'í' | 'î' | 'ï' => 'i',
            'ñ' => 'n',
            'ò' | 'ó' | 'ô' | 'ö' => 'o',
            'ù' | 'ú' | 'û' | 'ü' => 'u',
            _ => c,
        })
        .collect()
}

/// Writing one's own in the search field of a menu.
#[derive(Clone, Copy)]
pub struct OwnChoice {
    /// The last row for what is typed, "Add “Alumni”" (and a line under it); None when the
    /// menu has it already.
    pub offer: Callback<String, Option<String>>,
    /// The row was picked: what was typed becomes a choice, ticked.
    pub add: Callback<String>,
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
    /// A search field over the rows, with this placeholder (picked people, 851:162790):
    /// typing keeps the rows whose words hold every word typed; with nothing typed the
    /// picked rows come first. A label "Name\n@username" shows on two lines.
    #[prop(optional, into)]
    search: Option<Signal<String>>,
    /// Under the rows when several can be picked: "24 picked".
    #[prop(optional)]
    picked_line: Option<Callback<usize, String>>,
    /// The rows keep their order while searching has nothing typed.
    #[prop(optional)]
    still: bool,
    /// What is typed can be added to the choices.
    #[prop(optional_no_strip)]
    own: Option<OwnChoice>,
    /// A list of actions (a ⋯ menu): picking one runs it, and `value` stays as it was: the
    /// row it names is ticked.
    #[prop(optional, into)]
    on_pick: Option<Callback<String>>,
) -> impl IntoView {
    let list = NodeRef::<html::Div>::new();
    let query = RwSignal::new(String::new());
    Effect::new(move |_| {
        if !open.get() {
            query.set(String::new());
        }
    });
    let pick = move |v: String| {
        if let Some(run) = on_pick {
            open.set(false);
            run.run(v);
        } else if many {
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
    let there = move || {
        let mut all = options.get();
        if search.is_none() {
            return all;
        }
        let words: Vec<String> = plain(&query.get())
            .split_whitespace()
            .map(str::to_string)
            .collect();
        if !words.is_empty() {
            all.retain(|(_, l)| {
                let l = plain(l);
                words.iter().all(|w| l.contains(w.as_str()))
            });
        } else if !still {
            let picked = value.with(|v| split_many(v));
            all.sort_by_key(|(v, _)| !picked.contains(v));
        }
        all.truncate(50);
        all
    };
    let words = |l: String| match l.split_once('\n') {
        Some((a, b)) => view! {
            <span class="menu-two"><span>{a.to_string()}</span>
                <span class="t-caption menu-sub">{b.to_string()}</span></span>
        }
        .into_any(),
        None => view! { <span>{l}</span> }.into_any(),
    };
    // Typing goes on where it was: the row that was picked is gone.
    let add = move |ev: &web_sys::Event| {
        let Some(own) = own else { return };
        let typed = query.get_untracked();
        if own.offer.run(typed.clone()).is_none() {
            return;
        }
        own.add.run(typed);
        query.set(String::new());
        let field = ev
            .target()
            .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
            .and_then(|e| e.closest(".menu, .sheet").ok().flatten())
            .and_then(|e| e.query_selector(".menu-search").ok().flatten())
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok());
        if let Some(f) = field {
            let _ = f.focus();
        }
    };
    let own_row = move |tall: bool| {
        let offered = own?.offer.run(query.get())?;
        Some(view! {
            <button type="button" role="option" class="menu-row menu-row-add t-body" class:menu-row-tall=tall
                aria-selected="false" on:click=move |ev| add(&ev)>{words(offered)}</button>
        })
    };
    let rows = move |tall: bool| {
        let all = there()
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
                        {words(l)}
                        <IconView icon=Icon::Check size=20 />
                    </button>
                }
            })
            .collect_view();
        view! { {all}{own_row(tall)} }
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
            if search.is_some()
                && let Some(i) = el
                    .query_selector(".menu-search")
                    .ok()
                    .flatten()
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = i.focus();
                return;
            }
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
            // Back to what opened it, so the keyboard carries on from there.
            if let Some(b) = list
                .get_untracked()
                .and_then(|el| el.closest(".menu-anchor").ok().flatten())
                .and_then(|el| el.query_selector("button").ok().flatten())
                .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
            {
                let _ = b.focus();
            }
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

    let search_box = move || {
        search.map(|ph| {
            view! {
                <input class="menu-search t-body" type="search" autocomplete="off"
                    placeholder=move || ph.get() aria-label=move || ph.get()
                    prop:value=move || query.get()
                    on:input=move |ev| query.set(event_target_value(&ev))
                    on:keydown=move |ev| {
                        if ev.key() == "Enter" && own.is_some() {
                            ev.prevent_default();
                            add(&ev);
                        }
                    } />
            }
        })
    };
    let foot = move || {
        picked_line.filter(|_| many).map(|f| {
            view! {
                <p class="t-caption menu-foot">{move || f.run(value.with(|v| split_many(v).len()))}</p>
            }
        })
    };
    view! {
        <Show when=move || open.get() && !phone.get()>
            <div class="menu-away" on:click=move |_| open.set(false)></div>
            <div class="menu" class:menu-wide=wide class:menu-searching=search.is_some() role="listbox" aria-label=title
                aria-multiselectable=many.then_some("true") node_ref=list on:keydown=keys>
                {search_box}
                {move || rows(false)}
                {foot}
            </div>
        </Show>
        <Sheet open=sheet_open title=title>
            {search_box}
            <div class="menu-sheet" role="listbox" aria-label=title>{move || rows(true)}</div>
            {foot}
        </Sheet>
    }
}
