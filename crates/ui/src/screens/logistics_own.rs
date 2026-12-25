//! The rows an item has of its own in its form (P9.03, R78): a name, what it says, taken out
//! with the cross, put in another order by dragging the handle or from its menu. The names
//! other items use are offered while one is typed (1067:498407).

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::wasm_bindgen::prelude::Closure;
use wameedh_supa::logistics::Inventory;

use super::logistics_form::{ItemForm, OwnField};
use super::logistics_inventory::InventoryState;
use super::reorder::{landing_gap, moved};
use crate::app::Ui;
use crate::controls::menu::lift;
use crate::controls::{ChoiceMenu, IconButton, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::search::plain;
use crate::shared::own_field::{OwnAnswer, OwnKind};

/// How many names are offered at once.
const OFFERED: usize = 5;
/// A press that moved less than this opens the handle's menu instead of dragging.
const PRESS: f64 = 4.0;

/// The names other items give their rows, that hold every word typed: those of the same
/// category first, then the most used. `has` are the form's own, not offered again.
fn names_used(
    inv: &Inventory,
    item: Option<&str>,
    category: &str,
    has: &[String],
    typed: &str,
) -> Vec<String> {
    let words: Vec<String> = typed.split_whitespace().map(plain).collect();
    let has: Vec<String> = has.iter().map(|h| plain(h.trim())).collect();
    // As the first one wrote it, and how often it is here and anywhere.
    let mut used: HashMap<String, (String, u32, u32)> = HashMap::new();
    for i in inv.items.iter().filter(|i| Some(i.id.as_str()) != item) {
        let same = !category.is_empty() && i.category.as_deref() == Some(category);
        for f in &i.fields {
            let key = plain(&f.name);
            if !has.contains(&key) && words.iter().all(|w| key.contains(w.as_str())) {
                let u = used.entry(key).or_insert((f.name.clone(), 0, 0));
                u.1 += u32::from(same);
                u.2 += 1;
            }
        }
    }
    let mut l: Vec<_> = used.into_values().collect();
    l.sort_by(|a, b| (b.1, b.2).cmp(&(a.1, a.2)).then_with(|| a.0.cmp(&b.0)));
    l.into_iter().take(OFFERED).map(|u| u.0).collect()
}

/// The input of a row, by its place among those the form shows.
fn focus_soon(of: &'static str, at: usize) {
    request_animation_frame(move || {
        if let Ok(all) = document().query_selector_all(of)
            && let Some(e) = all.item(at as u32)
            && let Ok(e) = e.dyn_into::<web_sys::HtmlElement>()
        {
            let _ = e.focus();
        }
    });
}

#[component]
pub(super) fn OwnRows(
    form: ItemForm,
    state: Signal<InventoryState>,
    /// The row that has something in it and no name, once Add was pressed.
    nameless: Signal<Option<u32>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let list = NodeRef::<leptos::html::Div>::new();
    // Dragging: the row held and how far it moved; every row's middle when it was picked up.
    let held = RwSignal::new(None::<usize>);
    let by = RwSignal::new(0.0_f64);
    let picked = StoredValue::new((Vec::<f64>::new(), 0.0_f64));
    let put = move |from: usize, gap: usize| {
        if let Some(l) = moved(form.fields.get_untracked(), from, gap) {
            form.fields.set(l);
        }
    };
    let pick_up = move |i: usize, y: f64| {
        let mut mids = Vec::new();
        if let Some(rows) = list
            .get_untracked()
            .and_then(|l| l.query_selector_all(".lg-own-field").ok())
        {
            for n in 0..rows.length() {
                if let Some(e) = rows
                    .item(n)
                    .and_then(|x| x.dyn_into::<web_sys::Element>().ok())
                {
                    let b = e.get_bounding_client_rect();
                    mids.push(b.top() + b.height() / 2.0);
                }
            }
        }
        picked.set_value((mids, y));
        by.set(0.0);
        held.set(Some(i));
    };
    let named = move |f: OwnField, key: &'static str, bare: &'static str| {
        Signal::derive(move || {
            let name = f.name.with(|n| n.trim().to_string());
            if name.is_empty() {
                return t(ui.lang.get(), bare, None);
            }
            let mut a = FluentArgs::new();
            a.set("name", name);
            t(ui.lang.get(), key, Some(&a))
        })
    };
    let handle = move |i: usize, last: usize, f: OwnField| {
        let open = RwSignal::new(false);
        // The sheet on a phone: the row's own name.
        let of = Signal::derive(move || {
            let name = f.name.with(|n| n.trim().to_string());
            if name.is_empty() {
                t(ui.lang.get(), "itf-field-move-new", None)
            } else {
                name
            }
        });
        let dragged = StoredValue::new(false);
        let ways = Signal::derive(move || {
            let lang = ui.lang.get();
            [
                (i > 0, "up", "pq-move-up"),
                (i < last, "down", "pq-move-down"),
            ]
            .into_iter()
            .filter(|w| w.0)
            .map(|w| (w.1.to_string(), t(lang, w.2, None)))
            .collect::<Vec<_>>()
        });
        view! {
            <span class="menu-anchor lg-own-order" on:keydown=move |ev| if ev.key() == "Escape" && open.get_untracked() { ev.stop_propagation(); ev.prevent_default(); open.set(false) }>
                <button type="button" class="lg-own-handle" aria-haspopup="listbox"
                    aria-label=named(f, "itf-field-move", "itf-field-move-new") aria-expanded=move || open.get().to_string()
                    on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                        if ev.button() != 0 { return; }
                        if let Some(e) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                            let _ = e.set_pointer_capture(ev.pointer_id());
                        }
                        dragged.set_value(false);
                        pick_up(i, f64::from(ev.client_y()));
                    }
                    on:pointermove=move |ev: leptos::ev::PointerEvent| {
                        if held.get_untracked() == Some(i) {
                            let moved = f64::from(ev.client_y()) - picked.with_value(|p| p.1);
                            if dragged.get_value() || moved.abs() >= PRESS {
                                dragged.set_value(true);
                                by.set(moved);
                            }
                        }
                    }
                    on:pointerup=move |_| {
                        held.set(None);
                        if dragged.get_value() {
                            put(i, picked.with_value(|p| landing_gap(&p.0, i, by.get_untracked())));
                        }
                    }
                    on:pointercancel=move |_| held.set(None)
                    on:click=move |_| if !dragged.try_get_value().unwrap_or(true) { open.update(|o| *o = !*o) } else { dragged.try_set_value(false); }>
                    <IconView icon=Icon::Menu size=20 />
                </button>
                <ChoiceMenu title=of options=ways value=RwSignal::new(String::new()) open=open
                    phone=Signal::stored(phone)
                    on_pick=Callback::new(move |way: String| {
                        let to = if way == "up" { i - 1 } else { i + 1 };
                        put(i, if way == "up" { i - 1 } else { i + 2 });
                        focus_soon(".lg-own-handle", to);
                    }) />
            </span>
        }
    };
    let names = move |f: OwnField| {
        Signal::derive(move || {
            let has: Vec<String> = form.fields.with(|l| {
                l.iter()
                    .filter(|x| x.key != f.key)
                    .map(|x| x.name.get())
                    .collect()
            });
            let typed = f.name.get();
            let of = form.item.with(|i| i.as_ref().map(|i| i.id.clone()));
            state.with(|s| match s {
                InventoryState::Ready(inv) => {
                    let mut l = form
                        .category
                        .with(|c| names_used(inv, of.as_deref(), c, &has, &typed));
                    // Typed whole already: nothing to offer.
                    if l.len() == 1 && l[0] == typed.trim() {
                        l.clear();
                    }
                    l
                }
                _ => vec![],
            })
        })
    };
    let rows = move || {
        let all = form.fields.get();
        let last = all.len().saturating_sub(1);
        all.into_iter()
            .enumerate()
            .map(|(i, f)| {
                let drop =
                    Callback::new(move |_| form.fields.update(|l| l.retain(|x| x.key != f.key)));
                let missing = Signal::derive(move || {
                    (nameless.get() == Some(f.key))
                        .then(|| t(ui.lang.get(), "itf-field-no-name", None))
                });
                let to_value = Callback::new(move |_| {
                    focus_soon(".lg-own-field .lg-own-value :is(input, textarea, button)", i)
                });
                let inputs = if f.known {
                    view! { <div class="lg-own-value"><OwnAnswer of=f.says label=f.name /></div> }.into_any()
                } else {
                    view! {
                        <div class="lg-own-new">
                            <OwnKind of=f.says />
                            <div class="lg-own-pair">
                                <FieldName value=f.name names=names(f) error=missing on_pick=to_value />
                                <div class="lg-own-value"><OwnAnswer of=f.says /></div>
                            </div>
                        </div>
                    }
                    .into_any()
                };
                view! {
                    <div class="lg-own-field" class:lg-own-held=move || held.get() == Some(i)
                        style:transform=move || if held.get() == Some(i) { format!("translateY({}px)", by.get()) } else { String::new() }>
                        {(last > 0).then(|| handle(i, last, f))}
                        {inputs}
                        <span class="lg-own-drop">
                            <IconButton icon=Icon::Close label=named(f, "itf-field-remove", "itf-field-remove-new") on_click=drop />
                        </span>
                    </div>
                }
            })
            .collect_view()
    };
    let any = Memo::new(move |_| form.fields.with(|l| !l.is_empty()));
    move || {
        any.get()
            .then(|| view! { <div class="lg-own-rows" node_ref=list>{rows}</div> })
    }
}

/// A new row's name, with the names other items use under it while it has the focus.
#[component]
fn FieldName(
    value: RwSignal<String>,
    names: Signal<Vec<String>>,
    error: Signal<Option<String>>,
    /// One was picked.
    on_pick: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let on = RwSignal::new(false);
    let menu = NodeRef::<leptos::html::Div>::new();
    let offers = Memo::new(move |_| on.get() && names.with(|l| !l.is_empty()));
    let place = move || {
        if let Some(e) = menu.try_get_untracked().flatten() {
            let _ = e.remove_attribute("popover");
            let _ = e.remove_attribute("style");
            let _ = lift(&e);
        }
    };
    // Its height follows what is typed, and its place what scrolls under it.
    Effect::new(move |_| {
        if offers.get() && menu.get().is_some() {
            names.track();
            request_animation_frame(place);
        }
    });
    let scrolled = Closure::<dyn FnMut()>::new(place);
    let on_scroll = scrolled
        .as_ref()
        .unchecked_ref::<js_sys::Function>()
        .clone();
    let _ = document().add_event_listener_with_callback_and_bool("scroll", &on_scroll, true);
    let kept = StoredValue::new_local((scrolled, on_scroll));
    on_cleanup(move || {
        kept.with_value(|(_, f)| {
            let _ = document().remove_event_listener_with_callback_and_bool("scroll", f, true);
        });
    });
    let inside = |ev: &web_sys::FocusEvent| {
        let to = ev
            .related_target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        let here = ev
            .current_target()
            .and_then(|t| t.dyn_into::<web_sys::Node>().ok());
        here.is_some_and(|h| h.contains(to.as_ref()))
    };
    view! {
        <div class="lg-own-name menu-anchor menu-anchor-wide"
            on:focusin=move |_| on.set(true)
            on:focusout=move |ev| if !inside(&ev) { on.set(false) }
            on:keydown=move |ev| if ev.key() == "Escape" && offers.get_untracked() { ev.stop_propagation(); ev.prevent_default(); on.set(false) }
            on:input=move |_| on.set(true)>
            <TextField label=tr("itf-field-name") value=value error=error autocomplete="off" />
            {move || offers.get().then(|| view! {
                <div class="menu" role="group" aria-label=tr("itf-field-names") node_ref=menu
                    on:mousedown=|ev| ev.prevent_default()>
                    {move || names.get().into_iter().map(|n| {
                        let name = n.clone();
                        view! {
                            <button type="button" class="menu-row t-body"
                                on:click=move |_| { on.set(false); value.set(name.clone()); on_pick.run(()) }>
                                <span class="lg-own">{n}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::{Field, Item};

    #[test]
    fn names_of_the_same_category_come_first() {
        let item = |id: &str, category: &str, names: &[&str]| Item {
            id: id.into(),
            category: Some(category.into()),
            fields: names
                .iter()
                .map(|n| Field {
                    name: n.to_string(),
                    value: "x".into(),
                    ..Field::default()
                })
                .collect(),
            ..Default::default()
        };
        let inv = Inventory {
            items: vec![
                item("1", "sen", &["Range", "Voltage"]),
                item("2", "mcu", &["Datasheet", "Voltage"]),
                item("3", "sen", &["voltage", "Bought from"]),
                item("4", "sen", &["Bought from"]),
                item("5", "pwr", &["Datasheet"]),
            ],
            ..Default::default()
        };
        let of = |item: Option<&str>, category: &str, has: &[&str], typed: &str| {
            let has: Vec<String> = has.iter().map(|h| h.to_string()).collect();
            names_used(&inv, item, category, &has, typed)
        };
        assert_eq!(
            of(None, "sen", &[], ""),
            ["Voltage", "Bought from", "Range", "Datasheet"]
        );
        assert_eq!(of(None, "mcu", &["VOLTAGE "], "")[0], "Datasheet");
        assert_eq!(of(None, "", &[], "sheet"), ["Datasheet"]);
        assert_eq!(of(Some("1"), "sen", &[], "ran"), [""; 0], "its own only");
        assert!(of(None, "sen", &[], "colour").is_empty());
    }
}
