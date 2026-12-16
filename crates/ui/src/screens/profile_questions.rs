//! P0.40 Profile questions (PC 35:4970, phone 457:197) and P0.40b Filled by admins (PC
//! 174:80919, phone 457:1839): the app admin's two lists. "Asked of members" are the
//! questions of Complete your profile (P0.13), asked right after an account opens, in
//! order; "Filled by admins" are the fields admins fill in on a person's page (P0.31).
//!
//! Each row: a drag handle, the label, its settings said in words (no chips), a lock when
//! the answer locks (a field: when the person can't change it), and More (Move up, Move
//! down, Delete). Rows are dragged to reorder (moving: 135:24981): hold the handle and
//! move, with a mouse or a finger (pointer events, so it works on a phone too). The held
//! row lifts and follows, the others slide apart to show where it will land (abdallah,
//! 16 Dec), and the list scrolls when the row nears an edge;
//! a reorder that doesn't save puts the list back with a banner (135:25237). Deleting
//! asks first, with how many people answered (135:25203). PC shows the list as people see
//! it beside (Complete your profile, or the person's page part); a phone opens it from
//! Preview. Changes apply at once: the questions are rows, not code (decided 7 Dec).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::people::{ListedField, ListedQuestion, ProfileLists};
use wameedh_supa::profile::{Question, QuestionKind};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ChoiceMenu, IconButton, Sheet, SkeletonRow, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::complete_profile::{Field, Photo, link, question_view};
use fluent_bundle::FluentArgs;

#[derive(Clone, Debug, PartialEq)]
pub enum ListsState {
    Loading,
    Ready(ProfileLists),
    Error(String),
}

/// Which list: the questions asked of members, or the fields filled by admins.
pub const MEMBERS: &str = "questions";
pub const ADMINS: &str = "fields";

/// One row, whichever list it is in.
#[derive(Clone, Debug, PartialEq)]
struct Row {
    key: String,
    label: String,
    caption: String,
    lock: bool,
    answered: u32,
    /// Username and phone can't be deleted: people log in with them.
    keeps: bool,
}

fn kind_name(lang: Lang, k: QuestionKind) -> String {
    let key = match k {
        QuestionKind::Photo => "pq-kind-photo",
        QuestionKind::Username | QuestionKind::ShortText => "pq-kind-short",
        QuestionKind::Phone => "pq-kind-phone",
        QuestionKind::LongText => "pq-kind-long",
        QuestionKind::Number => "pq-kind-number",
        QuestionKind::Email => "pq-kind-email",
        QuestionKind::Choice | QuestionKind::Dropdown => "pq-kind-choice",
        QuestionKind::MultiChoice => "pq-kind-multi",
        QuestionKind::YesNo => "pq-kind-yes-no",
        QuestionKind::Date => "pq-kind-date",
        QuestionKind::File => "pq-kind-file",
    };
    t(lang, key, None)
}

/// "Short text, required, unique, everyone sees it": the settings in words, in Figma's
/// order (kind, length, required, unique, locks, who sees it, fills applications).
fn question_caption(lang: Lang, q: &ListedQuestion) -> String {
    let mut parts = vec![kind_name(lang, q.kind)];
    if let Some(n) = q.pattern.as_deref().and_then(digits) {
        let mut a = FluentArgs::new();
        a.set("n", n);
        parts.push(t(lang, "pq-digits", Some(&a)));
    }
    parts.push(t(
        lang,
        if q.required {
            "pq-required"
        } else {
            "pq-optional"
        },
        None,
    ));
    if q.kind == QuestionKind::Username {
        parts.push(t(lang, "pq-unique", None));
    }
    if q.locks {
        parts.push(t(lang, "pq-locks", None));
    }
    parts.push(t(
        lang,
        if q.seen_by == "everyone" {
            "pq-seen-everyone"
        } else {
            "pq-seen-admins"
        },
        None,
    ));
    if q.fills_applications {
        parts.push(t(lang, "pq-fills", None));
    }
    join(lang, parts)
}

/// "One choice, hidden from the person" / "Date, shown to the person, locked".
fn field_caption(lang: Lang, f: &ListedField) -> String {
    let kind = match f.kind.as_str() {
        "choice" => "pq-kind-choice",
        "month" => "pq-kind-date",
        "switch" => "pq-kind-yes-no",
        _ => "pq-kind-short",
    };
    let mut parts = vec![t(lang, kind, None)];
    if f.person_sees {
        parts.push(t(lang, "pq-field-shown", None));
        if !f.person_changes {
            parts.push(t(lang, "pq-field-locked", None));
        }
    } else {
        parts.push(t(lang, "pq-field-hidden", None));
    }
    join(lang, parts)
}

/// Parts joined with the language's comma; only the first keeps its capital.
fn join(lang: Lang, parts: Vec<String>) -> String {
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    parts
        .into_iter()
        .enumerate()
        .map(|(i, p)| {
            if i == 0 || lang == Lang::Ar {
                p
            } else {
                let mut c = p.chars();
                match c.next() {
                    Some(f) => f.to_lowercase().chain(c).collect(),
                    None => p,
                }
            }
        })
        .collect::<Vec<_>>()
        .join(sep)
}

/// `^[0-9]{12}$` says 12 digits.
fn digits(pattern: &str) -> Option<u32> {
    pattern
        .strip_prefix("^[0-9]{")?
        .strip_suffix("}$")?
        .parse()
        .ok()
}

fn rows(lang: Lang, lists: &ProfileLists, list: &str) -> Vec<Row> {
    if list == MEMBERS {
        lists
            .questions
            .iter()
            .map(|q| Row {
                key: q.key.clone(),
                label: q.label.get(lang.tag()).to_string(),
                caption: question_caption(lang, q),
                lock: q.locks,
                answered: q.answered,
                keeps: matches!(q.kind, QuestionKind::Username | QuestionKind::Phone),
            })
            .collect()
    } else {
        lists
            .fields
            .iter()
            .map(|f| Row {
                key: f.key.clone(),
                label: f.label.get(lang.tag()).to_string(),
                caption: field_caption(lang, f),
                lock: !f.person_changes,
                answered: f.answered,
                keeps: false,
            })
            .collect()
    }
}

/// Puts `keys` of `list` in that order (the screen moves first, the database follows).
pub fn reordered(lists: &ProfileLists, list: &str, keys: &[String]) -> ProfileLists {
    let mut out = lists.clone();
    let pos = |k: &str| keys.iter().position(|x| x == k).unwrap_or(usize::MAX);
    if list == MEMBERS {
        out.questions.sort_by_key(|q| pos(&q.key));
    } else {
        out.fields.sort_by_key(|f| pos(&f.key));
    }
    out
}

/// Takes `key` out of `list`.
pub fn without(lists: &ProfileLists, list: &str, key: &str) -> ProfileLists {
    let mut out = lists.clone();
    if list == MEMBERS {
        out.questions.retain(|q| q.key != key);
    } else {
        out.fields.retain(|f| f.key != key);
    }
    out
}

fn as_question(q: &ListedQuestion) -> Question {
    Question {
        id: q.key.clone(),
        key: q.key.clone(),
        kind: q.kind,
        label: q.label.clone(),
        hint: q.hint.clone(),
        options: q.options.clone(),
        pattern: q.pattern.clone(),
        required: q.required,
        locks: q.locks,
        follows: q.follows.clone(),
        shown_when: None,
    }
}

/// The list as people see it: Complete your profile (P0.13) with these questions, which
/// can be tried; or the admins' part of a person's page with each field's name.
fn as_people_see_it(lists: ProfileLists, list: &'static str, lang: Lang) -> AnyView {
    let ui = expect_context::<Ui>();
    if list == ADMINS {
        let rows = lists
            .fields
            .iter()
            .map(|f| {
                view! {
                    <div class="pq-preview-row"><span class="t-body">{f.label.get(lang.tag()).to_string()}</span></div>
                }
            })
            .collect_view();
        return view! {
            <p class="t-label pq-preview-note">{t(lang, "pq-preview-page", None)}</p>
            <h2 class="t-headline pq-preview-title">{t(lang, "person-admin-fields", None)}</h2>
            <div class="list-card pq-preview-card">{rows}</div>
        }
        .into_any();
    }
    let fields = link(
        lists
            .questions
            .iter()
            .map(|q| Field::new(as_question(q), "", false))
            .collect(),
    );
    let photo = RwSignal::new(Photo::default());
    let items = fields
        .into_iter()
        .map(|f| question_view(f, photo, None, ui.lang, true, Signal::stored(String::new())))
        .collect_view();
    view! {
        <p class="t-label pq-preview-note">{t(lang, "pq-preview-note", None)}</p>
        <h2 class="t-title pq-preview-title">{t(lang, "profile-title", None)}</h2>
        <div class="pq-preview-form">{items}</div>
    }
    .into_any()
}

#[component]
pub fn ProfileQuestions(
    #[prop(into)] state: Signal<ListsState>,
    /// Which list shows: [`MEMBERS`] or [`ADMINS`].
    list: RwSignal<&'static str>,
    phone: bool,
    /// A reorder or a delete that didn't save: its error code.
    failed: RwSignal<Option<(String, String)>>,
    /// (list, keys in their new order).
    on_reorder: Callback<(String, Vec<String>)>,
    /// (list, key).
    on_delete: Callback<(String, String)>,
    on_retry: Callback<()>,
    /// Add question / Add a field: the question editor (P0.41).
    #[prop(optional)]
    on_add: Option<Callback<()>>,
    /// Edit one (its key): the question editor (P0.41).
    #[prop(optional)]
    on_edit: Option<Callback<String>>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// The debug page opens the delete dialog or the phone preview at once.
    #[prop(optional, into)]
    start_delete: Option<String>,
    #[prop(optional)] start_preview: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let preview_open = RwSignal::new(start_preview);
    let deleting = RwSignal::new(start_delete);
    let delete_open = RwSignal::new(false);
    // The dialog opens when a row is picked for deleting, and closing it forgets the row.
    // Each side writes only on a real change, so the two never wake each other forever.
    Effect::new(move |_| {
        let want = deleting.get().is_some();
        if delete_open.get_untracked() != want {
            delete_open.set(want);
        }
    });
    Effect::new(move |_| {
        if !delete_open.get() && deleting.with_untracked(Option::is_some) {
            deleting.set(None);
        }
    });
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
    // Holding the row itself drags it too (abdallah, 16 Dec): with a mouse once it moves a
    // few pixels while pressed, with a finger after a short hold (a quick swipe still
    // scrolls). A plain click or tap still opens the question. (pointer, x, y, press).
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
    let add = move |_| {
        if let Some(cb) = on_add {
            cb.run(());
        }
    };

    let current = move || match state.get() {
        ListsState::Ready(l) => Some(rows(ui.lang.get(), &l, list.get())),
        _ => None,
    };
    let send_order = move |keys: Vec<String>| {
        failed.set(None);
        on_reorder.run((list.get_untracked().to_string(), keys));
    };
    let move_row = move |from: usize, to: usize| {
        let Some(mut r) = current() else { return };
        if from >= r.len() || to > r.len() || to == from || to == from + 1 {
            return;
        }
        let row = r.remove(from);
        let at = if to > from { to - 1 } else { to };
        r.insert(at, row);
        send_order(r.into_iter().map(|x| x.key).collect());
    };

    let header = move || {
        let add_label = Signal::derive(move || {
            t(
                ui.lang.get(),
                if list.get() == ADMINS {
                    "pq-add-field"
                } else {
                    "pq-add"
                },
                None,
            )
        });
        view! {
            <div class="pq-header">
                <h1 class="t-large-title pq-title">{tr("pq-title")}</h1>
                <Button label=tr("pq-preview") kind=ButtonKind::Secondary
                    on_click=Callback::new(move |_| preview_open.update(|o| *o = !*o)) />
                {(!phone).then(|| view! { <Button label=add_label on_click=Callback::new(add) /> })}
            </div>
            <div class="pq-segments" role="tablist">
                {[(MEMBERS, "pq-members"), (ADMINS, "pq-admins")].into_iter().map(|(v, k)| view! {
                    <button type="button" role="tab" class="pq-segment t-label"
                        aria-selected=move || if list.get() == v { "true" } else { "false" }
                        on:click=move |_| { failed.set(None); list.set(v) }>{tr(k)}</button>
                }).collect_view()}
            </div>
            <p class="t-body pq-lead">{move || t(ui.lang.get(),
                if list.get() == ADMINS { "pq-admins-lead" } else { "pq-members-lead" }, None)}</p>
        }
    };

    let body = move || {
        let lang = ui.lang.get();
        let list_now = list.get();
        match state.get() {
            ListsState::Loading => view! {
                <div class="powers-skeleton">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            ListsState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "pq-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            ListsState::Ready(lists) => {
                let r = rows(lang, &lists, list_now);
                if r.is_empty() {
                    let (title, text) = if list_now == ADMINS {
                        ("pq-admins-empty", "pq-admins-empty-body")
                    } else {
                        ("pq-empty", "pq-empty-body")
                    };
                    let label = if list_now == ADMINS { "pq-add-field" } else { "pq-add" };
                    return view! {
                        <StateBlock icon=Icon::Workshop title=t(lang, title, None) body=t(lang, text, None)
                            action=Box::new(move || view! {
                                <Button label=tr(label) kind=ButtonKind::Secondary on_click=Callback::new(add) />
                            }.into_any()) />
                    }
                    .into_any();
                }
                let count = r.len();
                let texts: Vec<(String, String)> =
                    r.iter().map(|x| (x.label.clone(), x.caption.clone())).collect();
                let items = r
                    .into_iter()
                    .enumerate()
                    .map(|(i, row)| {
                        let menu_open = RwSignal::new(false);
                        let action = RwSignal::new(String::new());
                        let key = row.key.clone();
                        Effect::new(move |_| {
                            let a = action.get();
                            if a.is_empty() {
                                return;
                            }
                            action.set(String::new());
                            match a.as_str() {
                                "up" => move_row(i, i - 1),
                                "down" => move_row(i, i + 2),
                                "delete" => deleting.set(Some(key.clone())),
                                "edit" => {
                                    if let Some(cb) = on_edit {
                                        cb.run(key.clone());
                                    }
                                }
                                _ => {}
                            }
                        });
                        let mut options = vec![("edit".to_string(), t(lang, "pq-edit", None))];
                        if i > 0 {
                            options.push(("up".to_string(), t(lang, "pq-move-up", None)));
                        }
                        if i + 1 < count {
                            options.push(("down".to_string(), t(lang, "pq-move-down", None)));
                        }
                        if !row.keeps {
                            options.push(("delete".to_string(), t(lang, "pq-delete", None)));
                        }
                        let label = row.label.clone();
                        let more = Signal::derive(move || {
                            let mut a = FluentArgs::new();
                            a.set("name", label.clone());
                            t(ui.lang.get(), "pq-more", Some(&a))
                        });
                        let menu_title = Signal::stored(row.label.clone());
                        view! {
                            <div class="pq-row"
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
                                        move_row(from, to);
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
                                    <IconView icon=Icon::Menu size=20 />
                                </span>
                                <button type="button" class="pq-text" on:click={
                                    let k = row.key.clone();
                                    move |_| {
                                        if just_dragged.get_value() {
                                            just_dragged.set_value(false);
                                        } else if let Some(cb) = on_edit {
                                            cb.run(k.clone())
                                        }
                                    }
                                }>
                                    <span class="t-body pq-label">{row.label.clone()}</span>
                                    <span class="t-caption pq-caption">{row.caption.clone()}</span>
                                </button>
                                {row.lock.then(|| view! { <span class="pq-lock" aria-hidden="true"><IconView icon=Icon::Lock size=20 /></span> })}
                                <span class="menu-anchor pq-more">
                                    <IconButton icon=Icon::More label=more on_click=Callback::new(move |_| menu_open.update(|o| *o = !*o)) />
                                    <ChoiceMenu title=menu_title options=Signal::stored(options) value=action open=menu_open phone=Signal::stored(phone) />
                                </span>
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="pq-rows">
                        {move || slot().and_then(|(st, from)| {
                            let (label, caption) = texts.get(from)?.clone();
                            Some(view! {
                                <div class="pq-slot" aria-hidden="true" style=st>
                                    <span class="pq-text">
                                        <span class="t-body pq-label">{label}</span>
                                        <span class="t-caption pq-caption">{caption}</span>
                                    </span>
                                </div>
                            })
                        })}
                        {items}
                    </div>
                }
                .into_any()
            }
        }
    };

    let banner = move || {
        failed.get().map(|(what, code)| {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=20 />
                    <span>{t(ui.lang.get(), if what == "delete" { "pq-delete-failed" } else { "pq-order-failed" }, Some(&a))}</span>
                </p>
            }
        })
    };

    let preview = move || match state.get() {
        ListsState::Ready(l) => Some(as_people_see_it(l, list.get(), ui.lang.get())),
        _ => None,
    };

    // The delete dialog: "Delete “Where did you hear about the app?”".
    let gone = Signal::derive(move || {
        let k = deleting.get()?;
        let ListsState::Ready(l) = state.get() else {
            return None;
        };
        rows(ui.lang.get(), &l, list.get())
            .into_iter()
            .find(|r| r.key == k)
    });
    let delete_title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", gone.get().map(|r| r.label).unwrap_or_default());
        t(ui.lang.get(), "pq-delete-title", Some(&a))
    });
    let delete_body = Signal::derive(move || {
        let n = gone.get().map(|r| r.answered).unwrap_or(0);
        let mut a = FluentArgs::new();
        a.set("count", n);
        t(
            ui.lang.get(),
            if n == 0 {
                "pq-delete-none"
            } else {
                "pq-delete-body"
            },
            Some(&a),
        )
    });
    let delete_label = Signal::derive(move || {
        t(
            ui.lang.get(),
            if list.get() == ADMINS {
                "pq-delete-field"
            } else {
                "pq-delete-question"
            },
            None,
        )
    });
    let delete_now = Callback::new(move |_| {
        if let Some(k) = deleting.get_untracked() {
            failed.set(None);
            on_delete.run((list.get_untracked().to_string(), k));
        }
        delete_open.set(false);
    });

    if phone {
        return view! {
            <div class="pq pq-phone">
                <Show when=move || preview_open.get() fallback=move || view! {
                    <div class="pq-list">
                        {on_back.map(|cb| view! {
                            <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=cb /></nav>
                        })}
                        {header}
                        {banner}
                        {body}
                    </div>
                    <div class="pq-bar">
                        <Button label=Signal::derive(move || t(ui.lang.get(), if list.get() == ADMINS { "pq-add-field" } else { "pq-add" }, None))
                            on_click=Callback::new(add) />
                    </div>
                }>
                    <div class="pq-list pq-preview">
                        <nav class="auth-nav give-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| preview_open.set(false)) />
                        </nav>
                        {preview}
                    </div>
                </Show>
                <Sheet open=delete_open title=delete_title body=delete_body form=true confirm_dialog=true actions_start=true
                    actions=Box::new(move || view! {
                        <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| delete_open.set(false)) />
                        <Button label=delete_label kind=ButtonKind::Destructive on_click=delete_now />
                    }.into_any()) />
            </div>
        }
        .into_any();
    }

    // A click on empty space closes the preview beside (abdallah, 16 Dec), as it does
    // for every side panel; Preview opens it again.
    let close_on_empty = move |ev: leptos::ev::MouseEvent| {
        use wasm_bindgen::JsCast;
        let on_row = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| el.closest(".pq-row, .pq-slot").ok().flatten().is_some());
        if !on_row && crate::screens::shell::on_empty(&ev) {
            preview_open.set(true);
        }
    };
    view! {
        <div class="pq" on:click=close_on_empty>
            <div class="pq-list">
                {on_back.map(|cb| view! {
                    <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=cb /></nav>
                })}
                {header}
                {banner}
                {body}
            </div>
            <Show when=move || !preview_open.get()>
                <aside class="pq-preview">{preview}</aside>
            </Show>
            <Sheet open=delete_open title=delete_title body=delete_body form=true confirm_dialog=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| delete_open.set(false)) />
                    <Button label=delete_label kind=ButtonKind::Destructive on_click=delete_now />
                }.into_any()) />
        </div>
    }
    .into_any()
}

/// Figma's lists, for the debug pages.
#[cfg(debug_assertions)]
pub fn sample() -> ProfileLists {
    serde_json::from_value(serde_json::json!({
        "questions": [
            { "key": "username", "kind": "username", "label": { "en": "Username", "fr": "Nom d’utilisateur", "ar": "اسم المستخدم" },
              "required": true, "locks": false, "seen_by": "everyone", "fills_applications": false, "answered": 412 },
            { "key": "phone", "kind": "phone", "label": { "en": "Phone", "fr": "Téléphone", "ar": "الهاتف" },
              "required": true, "locks": false, "seen_by": "admins", "fills_applications": false, "answered": 409 },
            { "key": "student_id", "kind": "short_text", "label": { "en": "Student ID", "fr": "Matricule", "ar": "رقم التسجيل" },
              "hint": { "en": "12 digits, printed on your student card", "fr": "12 chiffres, imprimés sur ta carte d’étudiant", "ar": "12 رقمًا، مطبوعة على بطاقتك الطلابية" },
              "pattern": "^[0-9]{12}$", "required": false, "locks": true, "seen_by": "admins", "fills_applications": true, "answered": 380 },
            { "key": "igee_student", "kind": "yes_no", "label": { "en": "Are you an IGEE student?", "fr": "Es-tu étudiant à l’IGEE ?", "ar": "هل أنت طالب في IGEE؟" },
              "required": true, "locks": true, "seen_by": "admins", "fills_applications": false, "answered": 405 },
            { "key": "level", "kind": "dropdown", "label": { "en": "Level", "fr": "Niveau", "ar": "المستوى" },
              "options": [{ "value": "L1", "en": "L1" }, { "value": "L2", "en": "L2" }, { "value": "L3", "en": "L3" }],
              "required": true, "locks": false, "seen_by": "everyone", "fills_applications": true, "answered": 401 },
            { "key": "heard_from", "kind": "choice", "label": { "en": "Where did you hear about the app?", "fr": "Où as-tu entendu parler de l’app ?", "ar": "أين سمعت عن التطبيق؟" },
              "options": [{ "value": "friend", "en": "A friend" }, { "value": "instagram", "en": "Instagram" }],
              "required": false, "locks": true, "seen_by": "admins", "fills_applications": false, "answered": 214 },
            { "key": "knew_wameedh", "kind": "long_text", "label": { "en": "What did you know about Wameedh?", "fr": "Que savais-tu de Wameedh ?", "ar": "ماذا كنت تعرف عن وميض؟" },
              "required": true, "locks": true, "seen_by": "admins", "fills_applications": false, "answered": 398 }
        ],
        "fields": [
            { "key": "gender", "kind": "choice", "label": { "en": "Gender", "fr": "Genre", "ar": "الجنس" },
              "person_sees": false, "person_changes": false, "answered": 120 },
            { "key": "member_card", "kind": "short_text", "label": { "en": "Member card", "fr": "Carte de membre", "ar": "بطاقة العضو" },
              "person_sees": true, "person_changes": false, "answered": 412 },
            { "key": "joined", "kind": "month", "label": { "en": "Joined the club", "fr": "A rejoint le club", "ar": "انضم إلى النادي" },
              "person_sees": true, "person_changes": false, "answered": 40 },
            { "key": "no_posts", "kind": "switch", "label": { "en": "Doesn’t want to appear in posts", "fr": "Ne veut pas apparaître dans les publications", "ar": "لا يريد الظهور في المنشورات" },
              "person_sees": false, "person_changes": false, "answered": 3 }
        ]
    }))
    .unwrap()
}

/// The debug page `#pq-<full|loading|empty|moving|delete|error|unloaded|admins|preview>`.
#[cfg(debug_assertions)]
#[component]
pub fn ProfileQuestionsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let lists = match state.as_str() {
        "loading" => ListsState::Loading,
        "unloaded" => ListsState::Error("D-503".into()),
        "empty" => ListsState::Ready(ProfileLists::default()),
        _ => ListsState::Ready(sample()),
    };
    let st = RwSignal::new(lists);
    let list = RwSignal::new(if state == "admins" { ADMINS } else { MEMBERS });
    let failed =
        RwSignal::new((state == "error").then(|| ("order".to_string(), "D-500".to_string())));
    let on_reorder = Callback::new(move |(l, keys): (String, Vec<String>)| {
        st.update(|s| {
            if let ListsState::Ready(x) = s {
                *x = reordered(x, &l, &keys);
            }
        })
    });
    let on_delete = Callback::new(move |(l, k): (String, String)| {
        st.update(|s| {
            if let ListsState::Ready(x) = s {
                *x = without(x, &l, &k);
            }
        })
    });
    let start_delete = (state == "delete").then(|| "heard_from".to_string());
    let start_preview = state == "preview";
    let screen = move |phone: bool| {
        let start_delete = start_delete.clone();
        let mut v = view! {
            <ProfileQuestions state=st list=list phone=phone failed=failed
                on_reorder=on_reorder on_delete=on_delete on_retry=Callback::new(|_| {})
                on_back=Callback::new(|_| {}) start_preview=start_preview />
        }
        .into_any();
        if let Some(k) = start_delete {
            v = view! {
                <ProfileQuestions state=st list=list phone=phone failed=failed
                    on_reorder=on_reorder on_delete=on_delete on_retry=Callback::new(|_| {})
                    on_back=Callback::new(|_| {}) start_delete=k start_preview=start_preview />
            }
            .into_any();
        }
        v
    };
    let pc = use_pc();
    let screen = StoredValue::new(screen);
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen.get_value()(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("settings")>
                {screen.get_value()(false)}
            </PcShell>
        </Show>
    }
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
                    step = b.height() + 8.0;
                }
            }
        }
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
