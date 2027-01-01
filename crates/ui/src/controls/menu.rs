//! Choice menu (P0.30 "filter open", 699:54581 and 699:55750): what a filter or a
//! Select opens, never the browser's own list (abdallah, 14 Dec). On PC a menu under
//! the control: Raised, hairline, radius 12, 4 in, rows 40 with radius 8 (concentric),
//! the chosen row carries a check at its end. On a phone the same rows, 48 tall, in a
//! Sheet titled with the control's name. It fades and rises 4 px in 180 ms ease-out
//! (design-rules: a menu fades and rises from where it opens); Esc and a tap outside
//! close it; arrow keys, Home, End and a letter move between rows. On PC it lies over
//! everything, a dialog included (abdallah, 24 Dec): nothing cuts it, it opens upwards when
//! there is no room below, and nothing behind it scrolls while it is open.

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

/// Room kept between a menu and the window's edges.
const EDGE: f64 = 8.0;

/// Where a menu goes, from its control's top, where it would open below it, how tall it is
/// and how tall the window is: how far from the top (or, upwards, from the bottom), and how
/// tall it may be.
fn placed(control_top: f64, gap: f64, below: f64, tall: f64, window: f64) -> (bool, f64, f64) {
    let room = window - below - EDGE;
    let over = control_top - gap - EDGE;
    if tall <= room || room >= over {
        (false, below, tall.min(room))
    } else {
        (true, window - control_top + gap, tall.min(over))
    }
}

/// Lifts an open menu over everything, in the place its styles gave it.
pub(crate) fn lift(menu: &web_sys::HtmlElement) -> Option<()> {
    let show = js_sys::Reflect::get(menu, &"showPopover".into())
        .ok()?
        .dyn_into::<js_sys::Function>()
        .ok()?;
    let from = menu.offset_parent()?.get_bounding_client_rect();
    let control = menu
        .closest(".menu-anchor")
        .ok()??
        .get_bounding_client_rect();
    // As wide as its control: in a dialog, a scrollbar may have narrowed it meanwhile.
    let now = if menu.class_list().contains("menu-wide") {
        control.clone()
    } else {
        menu.get_bounding_client_rect()
    };
    let size = |v: Result<wasm_bindgen::JsValue, wasm_bindgen::JsValue>| v.ok()?.as_f64();
    let (wide, high) = (
        size(window().inner_width())?,
        size(window().inner_height())?,
    );
    let below = from.top() + f64::from(menu.offset_top());
    let (up, at, tall) = placed(
        control.top(),
        (below - control.bottom()).max(0.0),
        below,
        f64::from(menu.offset_height()),
        high,
    );
    // Rows come and go while searching, and one can be added: all the room there is.
    let tall = if menu.class_list().contains("menu-searching") {
        let most = window().get_computed_style(menu).ok()??;
        let most = most.get_property_value("max-height").ok()?;
        let most = most.trim_end_matches("px").parse().unwrap_or(tall);
        let room = if up { high - at } else { high - below };
        (room - EDGE).min(most)
    } else {
        tall
    };
    let left = now.left().min(wide - now.width() - EDGE).max(EDGE);
    let style = menu.style();
    let (side, other) = if up {
        ("bottom", "top")
    } else {
        ("top", "bottom")
    };
    for (name, value) in [
        ("position", "fixed".to_string()),
        ("margin", "0".into()),
        ("right", "auto".into()),
        (other, "auto".into()),
        (side, format!("{at}px")),
        ("left", format!("{left}px")),
        ("width", format!("{}px", now.width())),
        ("max-height", format!("{tall}px")),
    ] {
        style.set_property(name, &value).ok()?;
    }
    menu.set_attribute("popover", "manual").ok()?;
    show.call0(menu).ok().map(|_| ())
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
    /// The mark before a row, by its value (Add a part, 268:88717).
    #[prop(optional)]
    lead: Option<fn(&str) -> Icon>,
) -> impl IntoView {
    let list = NodeRef::<html::Div>::new();
    let query = RwSignal::new(String::new());
    Effect::new(move |_| {
        if !open.get() {
            query.set(String::new());
        }
    });
    // Back to what opened it, so the keyboard carries on from there.
    let leave = move || {
        if let Some(b) = list
            .get_untracked()
            .and_then(|el| el.closest(".menu-anchor").ok().flatten())
            .and_then(|el| el.query_selector("button").ok().flatten())
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = b.focus();
        }
        open.set(false);
    };
    Effect::new(move |_| {
        if let Some(el) = list.get() {
            let _ = lift(&el);
        }
    });
    // Its place was measured in the window as it was.
    let resized = window_event_listener(leptos::ev::resize, move |_| {
        if !phone.get_untracked() && open.get_untracked() {
            open.set(false);
        }
    });
    on_cleanup(move || resized.remove());
    let pick = move |v: String| {
        if let Some(run) = on_pick {
            leave();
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
            leave();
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
                let mark = lead.map(|f| f(&v));
                view! {
                    <button type="button" role="option" class="menu-row t-body" class:menu-row-tall=tall
                        aria-selected=move || if chosen() { "true" } else { "false" }
                        on:click=move |_| pick(v2.clone())>
                        {mark.map(|i| view! { <span class="menu-lead"><IconView icon=i size=20 /></span> })}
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
            let Some(el) = list.try_get_untracked().flatten() else {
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
            if key == "Escape" {
                // Only the menu: the dialog it is in stays.
                ev.prevent_default();
                ev.stop_propagation();
            }
            leave();
            return;
        }
        let letter = search.is_none()
            && key.chars().count() == 1
            && key != " "
            && !(ev.ctrl_key() || ev.meta_key() || ev.alt_key());
        let ends = search.is_none() && (key == "Home" || key == "End");
        if key != "ArrowDown" && key != "ArrowUp" && !ends && !letter {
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
        // A letter goes to the next row that starts with it, as in the system's own lists.
        let starts = |i: u32| {
            all.item(i)
                .and_then(|r| r.text_content())
                .is_some_and(|l| plain(l.trim()).starts_with(&plain(&key)))
        };
        let next = match (at, key.as_str()) {
            (_, "Home") => 0,
            (_, "End") => n - 1,
            (at, _) if letter => {
                let from = at.map_or(0, |i| i + 1);
                match (0..n).map(|k| (from + k) % n).find(|i| starts(*i)) {
                    Some(i) => i,
                    None => return,
                }
            }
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
            <div class="menu-away" on:click=move |_| leave() on:wheel=move |ev| ev.prevent_default()></div>
            <div class="menu" class:menu-wide=wide class:menu-searching=search.is_some() role="listbox" aria-label=title
                aria-multiselectable=many.then_some("true") node_ref=list on:keydown=keys
                on:wheel=move |ev| if list.get_untracked().is_some_and(|l| l.scroll_height() <= l.client_height()) { ev.prevent_default() }>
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

#[cfg(test)]
mod tests {
    use super::placed;

    #[test]
    fn a_menu_opens_where_there_is_room() {
        // Room below: as tall as it is.
        assert_eq!(
            placed(300.0, 8.0, 356.0, 208.0, 900.0),
            (false, 356.0, 208.0)
        );
        // None below: upwards, 8 over its control.
        assert_eq!(
            placed(700.0, 8.0, 756.0, 208.0, 800.0),
            (true, 108.0, 208.0)
        );
        // Too tall for either: the side with more room, and it scrolls.
        assert_eq!(
            placed(200.0, 8.0, 256.0, 328.0, 500.0),
            (false, 256.0, 236.0)
        );
        assert_eq!(
            placed(300.0, 8.0, 356.0, 328.0, 500.0),
            (true, 208.0, 284.0)
        );
    }
}
