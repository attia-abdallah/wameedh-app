//! A list of rows dragged to reorder, shared by Profile questions (P0.40) and the
//! application form (P1.19). Each row: a drag handle, the label, its settings in words, an
//! optional lock, and the caller's More button. Rows are dragged with a mouse or a finger
//! (pointer events, so it works on a phone too): the handle lifts a row at once; holding
//! the row itself drags it too, with a mouse once it moves a few pixels while pressed,
//! with a finger after a short hold (a quick swipe still scrolls). The held row lifts and
//! follows, the others slide apart to show where it will land (abdallah, 16 Dec), a
//! dashed slot marks the place, and the list scrolls when the row nears an edge. A plain
//! click or tap opens the row.

use leptos::prelude::*;

use crate::icons::{Icon, IconView};

/// One row of the list.
#[derive(Clone, Debug, PartialEq)]
pub struct ReorderRow {
    pub key: String,
    pub label: String,
    pub caption: String,
    pub lock: bool,
}

#[component]
pub fn ReorderList(
    rows: Vec<ReorderRow>,
    /// (row, gap it was dropped in, 0 being before the first row).
    on_move: Callback<(usize, usize)>,
    /// A click or tap on a row: its key.
    on_open: Callback<String>,
    /// Row `i`'s More button (and its menu).
    more: Callback<usize, AnyView>,
    /// The rows joined in one card, the handle at their end (P3.04).
    #[prop(optional)]
    joined: bool,
    /// A table (P8.11): joined, the handle first, and row `i`'s other columns after its name.
    #[prop(optional)]
    cells: Option<Vec<Vec<String>>>,
    /// The steps of something (P8.11): numbered, small, the one with this key picked.
    #[prop(optional)]
    picked: Option<Signal<String>>,
    /// What stands before row `i`'s words, its picture (P6.21): lines between the rows, no
    /// boxes. Alt and an arrow move the row too.
    #[prop(optional)]
    lead: Option<Callback<usize, AnyView>>,
) -> impl IntoView {
    let table = cells.is_some();
    let steps = picked.is_some();
    let plain = lead.is_some();
    let count = rows.len();
    let cells = cells.unwrap_or_default();
    // The row being dragged and the gap it would land in (0 is before the first row).
    let dragging = RwSignal::new(None::<usize>);
    let landing = RwSignal::new(None::<usize>);
    // While dragging: how far the held row has moved, and (fixed when it was picked up)
    // each row's middle and where the pointer was, measured from the list's top, and how
    // far a row moves to open the gap (its height and the 8 between rows).
    let drag_dy = RwSignal::new(0.0_f64);
    let picked_up = StoredValue::new((Vec::<f64>::new(), 0.0_f64, 0.0_f64));
    // Each row's top and height when it was picked up, for the slot it will land in.
    let boxes = StoredValue::new(Vec::<(f64, f64)>::new());
    // A press that may become a drag: (pointer, x, y, press).
    let pending = StoredValue::new(None::<(i32, f64, f64, u64)>);
    let presses = StoredValue::new(0_u64);
    // A drag just ended: the click it makes is not an "open".
    let just_dragged = StoredValue::new(false);
    let start_drag = move |i: usize, y: f64| {
        let (mids, start, step, bx) = measure(y, i);
        picked_up.set_value((mids, start, step));
        boxes.set_value(bx);
        drag_dy.set(0.0);
        dragging.set(Some(i));
        landing.set(Some(i));
    };
    let follow = move |i: usize, y: f64| {
        let (mids, start, _) = picked_up.get_value();
        let dy = list_top().map_or(0.0, |top| y - top - start);
        drag_dy.set(dy);
        landing.set(Some(landing_gap(&mids, i, dy)));
        edge_scroll(y);
    };
    // The slot: where the held row will sit once dropped, a faded copy of it in a dashed
    // outline, with the row's index.
    let slot = move || {
        let (Some(from), Some(gap)) = (dragging.get(), landing.get()) else {
            return None;
        };
        boxes.with_value(|b| {
            let (_, h) = *b.get(from)?;
            let t = if gap > from { gap - 1 } else { gap };
            let top = if t < from {
                b.get(t)?.0
            } else if t > from {
                let (top, height) = *b.get(t)?;
                top + height - h
            } else {
                b.get(from)?.0
            };
            Some((
                format!("inset-block-start: {top}px; block-size: {h}px"),
                from,
            ))
        })
    };
    let texts: Vec<(String, String)> = rows
        .iter()
        .map(|x| (x.label.clone(), x.caption.clone()))
        .collect();
    let items = rows
        .into_iter()
        .enumerate()
        .map(|(i, row)| {
            let key = row.key.clone();
            let current = Signal::derive(move || picked.is_some_and(|p| p.with(|p| *p == key)));
            view! {
                <div class="pq-row" class:pq-picked=current
                    class:pq-row-lifted=move || dragging.get() == Some(i)
                    class:pq-rows-moving=move || dragging.get().is_some()
                    style:transform=move || {
                        let step = picked_up.with_value(|p| p.2);
                        match (dragging.get(), landing.get()) {
                            (Some(from), _) if from == i => format!("translateY({}px)", drag_dy.get()),
                            (Some(from), Some(gap)) if from < gap && i > from && i < gap => format!("translateY({}px)", -step),
                            (Some(from), Some(gap)) if gap < from && i >= gap && i < from => format!("translateY({step}px)"),
                            _ => String::new(),
                        }
                    }
                    on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                        if ev.button() != 0 { return; }
                        use wasm_bindgen::JsCast;
                        let target = ev.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok());
                        let inside = |sel: &str| target.as_ref().and_then(|t| t.closest(sel).ok().flatten()).is_some();
                        if inside(".pq-more") { return; }
                        let (x, y) = (f64::from(ev.client_x()), f64::from(ev.client_y()));
                        // The handle lifts it at once.
                        if inside(".pq-handle") {
                            ev.prevent_default();
                            if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                                let _ = el.set_pointer_capture(ev.pointer_id());
                            }
                            start_drag(i, y);
                            return;
                        }
                        let press = presses.get_value() + 1;
                        presses.set_value(press);
                        pending.set_value(Some((ev.pointer_id(), x, y, press)));
                        if ev.pointer_type() != "mouse" {
                            set_timeout(move || {
                                let held = pending.get_value().filter(|p| p.3 == press);
                                if let Some((_, _, y0, _)) = held {
                                    pending.set_value(None);
                                    start_drag(i, y0);
                                }
                            }, std::time::Duration::from_millis(350));
                        }
                    }
                    on:pointermove=move |ev: leptos::ev::PointerEvent| {
                        let y = f64::from(ev.client_y());
                        if dragging.get_untracked().is_some() {
                            follow(i, y);
                            return;
                        }
                        let Some((id, x0, y0, _)) = pending.get_value() else { return };
                        if ev.pointer_id() != id { return; }
                        let moved = (f64::from(ev.client_x()) - x0).hypot(y - y0);
                        if ev.pointer_type() == "mouse" {
                            if moved > 5.0 {
                                pending.set_value(None);
                                use wasm_bindgen::JsCast;
                                if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                                    let _ = el.set_pointer_capture(id);
                                }
                                start_drag(i, y0);
                                follow(i, y);
                            }
                        } else if moved > 8.0 {
                            // Moving before the hold ends is a scroll.
                            pending.set_value(None);
                        }
                    }
                    on:pointerup=move |_| {
                        pending.set_value(None);
                        if let (Some(from), Some(to)) = (dragging.get_untracked(), landing.get_untracked()) {
                            on_move.run((from, to));
                            just_dragged.set_value(true);
                            set_timeout(move || just_dragged.set_value(false), std::time::Duration::ZERO);
                        }
                        dragging.set(None);
                        landing.set(None);
                    }
                    on:pointercancel=move |_| { pending.set_value(None); dragging.set(None); landing.set(None); }
                    // Once lifted by a finger, moving drags the row instead of scrolling the page.
                    on:touchmove=move |ev: leptos::ev::TouchEvent| if dragging.get_untracked().is_some() { ev.prevent_default(); }
                    on:contextmenu=move |ev: leptos::ev::MouseEvent| {
                        if dragging.get_untracked().is_some() || pending.get_value().is_some() { ev.prevent_default(); }
                    }>
                    <span class="pq-handle" aria-hidden="true">
                        <IconView icon=if steps || plain || joined && !table { Icon::Drag } else { Icon::Menu } size=20 />
                    </span>
                    {steps.then(|| view! { <span class="pq-n t-body" aria-hidden="true">{i + 1}</span> })}
                    {lead.map(|l| l.run(i))}
                    <button type="button" class="pq-text" aria-keyshortcuts=plain.then_some("Alt+ArrowUp Alt+ArrowDown")
                        on:keydown=move |ev| if plain && ev.alt_key() {
                            let to = match ev.key().as_str() {
                                "ArrowUp" if i > 0 => i - 1,
                                "ArrowDown" if i + 1 < count => i + 2,
                                _ => return,
                            };
                            ev.prevent_default();
                            on_move.run((i, to));
                        }
                        aria-current=move || current.get().then_some("true") on:click={
                        let k = row.key.clone();
                        move |_| {
                            if just_dragged.get_value() {
                                just_dragged.set_value(false);
                            } else {
                                on_open.run(k.clone())
                            }
                        }
                    }>
                        <span class="t-body pq-label" dir="auto">{row.label.clone()}</span>
                        {(!row.caption.is_empty()).then(|| view! { <span class="t-caption pq-caption">{row.caption.clone()}</span> })}
                    </button>
                    {cells.get(i).cloned().unwrap_or_default().into_iter()
                        .map(|c| view! { <span class="pq-cell t-body">{c}</span> }).collect_view()}
                    {row.lock.then(|| view! { <span class="pq-lock" aria-hidden="true"><IconView icon=Icon::Lock size=20 /></span> })}
                    <span class="menu-anchor pq-more">{more.run(i)}</span>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="pq-rows" class:pq-joined=joined || table class:pq-table=table class:pq-steps=steps class:pq-plain=plain>
            {move || slot().and_then(|(st, from)| {
                let (label, caption) = texts.get(from)?.clone();
                Some(view! {
                    <div class="pq-slot" aria-hidden="true" style=st>
                        <span class="pq-text">
                            <span class="t-body pq-label" dir="auto">{label}</span>
                            <span class="t-caption pq-caption">{caption}</span>
                        </span>
                    </div>
                })
            })}
            {items}
        </div>
    }
}

/// `rows` with row `from` dropped in gap `to` (0 is before the first row); `None` when it
/// stays where it was.
pub fn moved<T>(mut rows: Vec<T>, from: usize, to: usize) -> Option<Vec<T>> {
    if from >= rows.len() || to > rows.len() || to == from || to == from + 1 {
        return None;
    }
    let row = rows.remove(from);
    let at = if to > from { to - 1 } else { to };
    rows.insert(at, row);
    Some(rows)
}

/// The list's top on screen.
fn list_top() -> Option<f64> {
    document()
        .query_selector(".pq-rows")
        .ok()
        .flatten()
        .map(|e| e.get_bounding_client_rect().top())
}

/// When row `held` is picked up at height `y`: every row's middle and the pointer,
/// measured from the list's top, and how far rows move aside (the held row's height
/// and the 8 between rows).
#[allow(clippy::type_complexity)]
fn measure(y: f64, held: usize) -> (Vec<f64>, f64, f64, Vec<(f64, f64)>) {
    use wasm_bindgen::JsCast;
    let top = list_top().unwrap_or(0.0);
    let mut mids = Vec::new();
    let mut boxes = Vec::new();
    let mut step = 0.0;
    if let Ok(rows) = document().query_selector_all(".pq-rows > .pq-row") {
        for n in 0..rows.length() {
            if let Some(el) = rows
                .item(n)
                .and_then(|x| x.dyn_into::<web_sys::Element>().ok())
            {
                let b = el.get_bounding_client_rect();
                mids.push(b.top() - top + b.height() / 2.0);
                boxes.push((b.top() - top, b.height()));
                if n as usize == held {
                    step = b.height();
                }
            }
        }
    }
    // And what is between two of them: 8, or nothing when they are joined.
    if let [(a, height), (b, _), ..] = boxes[..] {
        step += b - a - height;
    }
    (mids, y - top, step, boxes)
}

/// The gap the held row lands in (0 is before the first row): it goes past every other
/// row whose middle its own middle has crossed.
pub(crate) fn landing_gap(mids: &[f64], held: usize, dy: f64) -> usize {
    let Some(centre) = mids.get(held).map(|m| m + dy) else {
        return held;
    };
    let before = mids
        .iter()
        .enumerate()
        .filter(|(j, m)| *j != held && **m < centre)
        .count();
    if before <= held { before } else { before + 1 }
}

/// While dragging near the top or bottom of the window, scroll what holds the list.
fn edge_scroll(y: f64) {
    let h = window()
        .inner_height()
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let dy = if y < 96.0 {
        -12.0
    } else if y > h - 96.0 {
        12.0
    } else {
        return;
    };
    let mut el = document()
        .query_selector(".pq-rows")
        .ok()
        .flatten()
        .and_then(|e| e.parent_element());
    while let Some(e) = el {
        if e.scroll_height() > e.client_height() {
            let style = window().get_computed_style(&e).ok().flatten();
            let o = style
                .and_then(|s| s.get_property_value("overflow-y").ok())
                .unwrap_or_default();
            if o == "auto" || o == "scroll" {
                e.scroll_by_with_x_and_y(0.0, dy);
                return;
            }
        }
        el = e.parent_element();
    }
    window().scroll_by_with_x_and_y(0.0, dy);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_lands_where_its_middle_crossed() {
        let mids = [10.0, 60.0, 110.0];
        assert_eq!(landing_gap(&mids, 0, 0.0), 0);
        assert_eq!(landing_gap(&mids, 0, 55.0), 2);
        assert_eq!(landing_gap(&mids, 2, -60.0), 1);
    }

    #[test]
    fn moving_to_its_own_gap_changes_nothing() {
        assert_eq!(moved(vec![1, 2, 3], 1, 1), None);
        assert_eq!(moved(vec![1, 2, 3], 1, 2), None);
        assert_eq!(moved(vec![1, 2, 3], 0, 3), Some(vec![2, 3, 1]));
        assert_eq!(moved(vec![1, 2, 3], 2, 0), Some(vec![3, 1, 2]));
    }
}
