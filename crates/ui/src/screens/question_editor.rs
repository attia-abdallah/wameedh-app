//! P0.41 Profile question editor (PC 35:5193, phone 456:8712) and the admin field editor
//! (174:81172, 174:81402): the app admin adds or edits one question asked of members, or
//! one field admins fill in. Its words in three languages (only English is required,
//! R78), its answer type, and its rules said as switches with what each does under it.
//! Save shows Saving, then a banner: saved (135:25934) or not saved, with the changes
//! kept (135:26160); an empty English question says so under the field (135:25464).
//! PC lists the answer types beside it; picking one sets the type.
//! One choice and several choices list their choices under the type (742:228771, phone
//! 743:210, abdallah 16 Dec): each in English, French and Arabic (three side by side on
//! PC, stacked on a phone), dragged by the handle to reorder, removed with the cross,
//! Add a choice; fewer than two says "Add at least two choices" (744:255).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_supa::people::{ListedField, ListedQuestion};
use wameedh_supa::profile::QuestionKind;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Select, SelectOption, Sheet, Switch, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::profile_questions::ADMINS;

/// One choice as typed: its value once saved (kept, so earlier answers still match).
#[derive(Clone, Copy)]
pub(crate) struct ChoiceRow {
    pub id: usize,
    pub value: StoredValue<Option<String>>,
    pub en: RwSignal<String>,
    pub fr: RwSignal<String>,
    pub ar: RwSignal<String>,
}

pub(crate) fn choice_row(id: usize, c: Option<&wameedh_supa::profile::Choice>) -> ChoiceRow {
    ChoiceRow {
        id,
        value: StoredValue::new(c.map(|c| c.value.clone())),
        en: RwSignal::new(c.map(|c| c.words.en.clone()).unwrap_or_default()),
        fr: RwSignal::new(c.and_then(|c| c.words.fr.clone()).unwrap_or_default()),
        ar: RwSignal::new(c.and_then(|c| c.words.ar.clone()).unwrap_or_default()),
    }
}

/// The kinds that list choices.
fn has_choices(kind: &str) -> bool {
    matches!(kind, "choice" | "multi_choice" | "dropdown")
}

#[derive(Clone, Debug, PartialEq)]
pub enum EditorState {
    Idle,
    Saving,
    Saved,
    Failed(String),
}

/// What is being edited: a question, a field, or a new one of either.
#[derive(Clone, Debug, PartialEq)]
pub enum Editing {
    Question(Option<ListedQuestion>),
    Field(Option<ListedField>),
}

/// The answer types a new question can have, in Figma's order (the form builder's, P1.20).
/// Photo, username and phone are one of each and live on the profile row.
const QUESTION_KINDS: [(&str, &str); 9] = [
    ("short_text", "pq-kind-short"),
    ("long_text", "pq-kind-long"),
    ("number", "pq-kind-number"),
    ("email", "pq-kind-email"),
    ("choice", "pq-kind-choice"),
    ("multi_choice", "pq-kind-multi"),
    ("yes_no", "pq-kind-yes-no"),
    ("date", "pq-kind-date"),
    ("file", "pq-kind-file"),
];

/// A field admins fill in takes the same answer types as a question (abdallah, 16 Dec);
/// yes or no is the person page's switch, and a date its month.
const FIELD_KINDS: [(&str, &str); 9] = [
    ("short_text", "pq-kind-short"),
    ("long_text", "pq-kind-long"),
    ("number", "pq-kind-number"),
    ("email", "pq-kind-email"),
    ("choice", "pq-kind-choice"),
    ("multi_choice", "pq-kind-multi"),
    ("switch", "pq-kind-yes-no"),
    ("month", "pq-kind-date"),
    ("file", "pq-kind-file"),
];

fn kind_value(k: QuestionKind) -> &'static str {
    match k {
        QuestionKind::Photo => "photo",
        QuestionKind::Username => "username",
        QuestionKind::Phone => "phone",
        QuestionKind::ShortText => "short_text",
        QuestionKind::LongText => "long_text",
        QuestionKind::Number => "number",
        QuestionKind::Email => "email",
        QuestionKind::Choice => "choice",
        QuestionKind::MultiChoice => "multi_choice",
        QuestionKind::Dropdown => "dropdown",
        QuestionKind::YesNo => "yes_no",
        QuestionKind::Date => "date",
        QuestionKind::File => "file",
    }
}

/// One rule: its name, what it does under it, its switch.
pub(crate) fn rule(
    label: Signal<String>,
    caption: Option<Signal<String>>,
    on: RwSignal<bool>,
    disabled: Signal<bool>,
) -> impl IntoView {
    view! {
        <div class="qe-rule" class:qe-rule-off=move || disabled.get()>
            <span class="qe-rule-text">
                <span class="t-body qe-rule-label">{label}</span>
                {caption.map(|c| view! { <span class="t-caption qe-rule-caption">{c}</span> })}
            </span>
            <Switch on=on label=label disabled=disabled />
        </div>
    }
}

#[component]
pub fn QuestionEditor(
    editing: Editing,
    state: RwSignal<EditorState>,
    phone: bool,
    /// (list, item): the item as `save_profile_question` or `save_admin_field` take it.
    on_save: Callback<(String, Value)>,
    /// (list, key): Remove question, after its dialog.
    on_remove: Callback<(String, String)>,
    on_back: Callback<()>,
    /// The debug page shows the empty-English error at once.
    #[prop(optional)]
    start_error: bool,
    /// The debug page shows one choice left and its error.
    #[prop(optional)]
    start_choices_error: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let is_field = matches!(editing, Editing::Field(_));
    let list = if is_field { ADMINS } else { "questions" };

    // The words and rules as typed, from the item or empty for a new one.
    let (key, words, kind, answered, fixed) = match &editing {
        Editing::Question(q) => (
            q.as_ref().map(|q| q.key.clone()),
            q.as_ref().map(|q| q.label.clone()),
            q.as_ref().map_or("short_text", |q| kind_value(q.kind)),
            q.as_ref().map_or(0, |q| q.answered),
            q.as_ref().is_some_and(|q| {
                matches!(
                    q.kind,
                    QuestionKind::Photo | QuestionKind::Username | QuestionKind::Phone
                )
            }),
        ),
        Editing::Field(f) => (
            f.as_ref().map(|f| f.key.clone()),
            f.as_ref().map(|f| f.label.clone()),
            f.as_ref()
                .and_then(|f| FIELD_KINDS.iter().find(|(k, _)| *k == f.kind))
                .map_or("short_text", |(k, _)| k),
            f.as_ref().map_or(0, |f| f.answered),
            false,
        ),
    };
    let key = StoredValue::new(key);
    let word = {
        let words = words.clone();
        move |lang: &str| {
            words
                .as_ref()
                .and_then(|w| match lang {
                    "fr" => w.fr.clone(),
                    "ar" => w.ar.clone(),
                    _ => Some(w.en.clone()),
                })
                .unwrap_or_default()
        }
    };
    let en = RwSignal::new(word("en"));
    let fr = RwSignal::new(word("fr"));
    let ar = RwSignal::new(word("ar"));
    let kind = RwSignal::new(kind.to_string());
    let (q, f) = match &editing {
        Editing::Question(q) => (q.clone(), None),
        Editing::Field(f) => (None, f.clone()),
    };
    let required = RwSignal::new(q.as_ref().is_some_and(|q| q.required));
    let locks = RwSignal::new(q.as_ref().is_some_and(|q| q.locks));
    let fills = RwSignal::new(q.as_ref().is_some_and(|q| q.fills_applications));
    let seen_by = RwSignal::new(
        q.as_ref()
            .map_or("admins".to_string(), |q| q.seen_by.clone()),
    );
    let asks_reason = RwSignal::new(f.as_ref().is_some_and(|f| f.asks_reason));
    let sees = RwSignal::new(f.as_ref().is_some_and(|f| f.person_sees));
    let changes = RwSignal::new(f.as_ref().is_some_and(|f| f.person_changes));
    let tag_note = RwSignal::new(f.as_ref().is_some_and(|f| f.tag_note));
    let changed_by = RwSignal::new(
        f.as_ref()
            .map_or("people".to_string(), |f| f.changed_by.clone()),
    );
    // The choices. A question that follows another (Group follows Level) keeps its own:
    // each belongs to an answer of the other one, which this editor doesn't draw.
    let follows = q.as_ref().is_some_and(|q| q.follows.is_some());
    let given: Vec<wameedh_supa::profile::Choice> = match (&q, &f) {
        (Some(q), _) => q.options.clone().unwrap_or_default(),
        (_, Some(f)) => f.options.clone(),
        _ => Vec::new(),
    };
    let next_choice = StoredValue::new(given.len().max(2));
    let choices = RwSignal::new(if given.is_empty() {
        vec![choice_row(0, None), choice_row(1, None)]
    } else {
        given
            .iter()
            .enumerate()
            .map(|(i, c)| choice_row(i, Some(c)))
            .collect()
    });
    let shows_choices = Signal::derive(move || !follows && has_choices(&kind.get()));
    let choices_error = RwSignal::new(None::<String>);
    if start_choices_error {
        choices.update(|c| c.truncate(1));
        choices_error.set(Some(t(ui.lang.get_untracked(), "qe-choices-two", None)));
    }
    Effect::new(move |_| {
        let filled = choices.with(|c| c.iter().filter(|r| !r.en.get().trim().is_empty()).count());
        if filled >= 2 {
            choices_error.set(None);
        }
    });

    // The person can't change what they don't see.
    Effect::new(move |_| {
        if !sees.get() && changes.get_untracked() {
            changes.set(false);
        }
    });

    let en_error = RwSignal::new(None::<String>);
    if start_error {
        en.set(String::new());
        en_error.set(Some(t(
            ui.lang.get_untracked(),
            if is_field {
                "qe-en-field"
            } else {
                "qe-en-question"
            },
            None,
        )));
    }
    Effect::new(move |_| {
        if !en.get().trim().is_empty() {
            en_error.set(None);
        }
    });

    // The title: the question in the screen's language as typed, then English, then the
    // saved English (while it is being retyped), then "New question".
    let saved_en = word("en");
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let typed = match lang {
            Lang::Fr => fr.get(),
            Lang::Ar => ar.get(),
            _ => en.get(),
        };
        for w in [typed, en.get(), saved_en.clone()] {
            if !w.trim().is_empty() {
                return w;
            }
        }
        t(
            lang,
            if is_field {
                "qe-new-field"
            } else {
                "qe-new-question"
            },
            None,
        )
    });

    let save = Callback::new(move |_| {
        if state.get_untracked() == EditorState::Saving {
            return;
        }
        if en.get_untracked().trim().is_empty() {
            en_error.set(Some(t(
                ui.lang.get_untracked(),
                if is_field {
                    "qe-en-field"
                } else {
                    "qe-en-question"
                },
                None,
            )));
            return;
        }
        if shows_choices.get_untracked() {
            let filled = choices.with_untracked(|c| {
                c.iter()
                    .filter(|r| !r.en.get_untracked().trim().is_empty())
                    .count()
            });
            if filled < 2 {
                choices_error.set(Some(t(ui.lang.get_untracked(), "qe-choices-two", None)));
                return;
            }
        }
        let label =
            json!({ "en": en.get_untracked(), "fr": fr.get_untracked(), "ar": ar.get_untracked() });
        let mut item = if is_field {
            json!({
                "label": label, "kind": kind.get_untracked(),
                "person_sees": sees.get_untracked(), "person_changes": changes.get_untracked(),
                "asks_reason": asks_reason.get_untracked(), "tag_note": tag_note.get_untracked(),
                "changed_by": changed_by.get_untracked(),
            })
        } else {
            json!({
                "label": label, "kind": kind.get_untracked(),
                "required": required.get_untracked(), "locks": locks.get_untracked(),
                "fills_applications": fills.get_untracked(), "seen_by": seen_by.get_untracked(),
            })
        };
        if let Some(k) = key.get_value() {
            item["key"] = json!(k);
        }
        if shows_choices.get_untracked() {
            item["options"] = choices.with_untracked(|c| {
                c.iter()
                    .map(|r| {
                        let mut o = json!({
                            "en": r.en.get_untracked(), "fr": r.fr.get_untracked(),
                            "ar": r.ar.get_untracked(),
                        });
                        if let Some(v) = r.value.get_value() {
                            o["value"] = json!(v);
                        }
                        o
                    })
                    .collect::<Vec<_>>()
                    .into()
            });
        }
        on_save.run((list.to_string(), item));
    });

    let kinds: &'static [(&'static str, &'static str)] = if is_field {
        &FIELD_KINDS
    } else {
        &QUESTION_KINDS
    };
    let kind_options = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut v: Vec<SelectOption> = kinds
            .iter()
            .map(|(value, label)| SelectOption {
                value: (*value).into(),
                label: t(lang, label, None),
            })
            .collect();
        // Level is a dropdown: it shows as One choice and stays a dropdown.
        let now = kind.get_untracked();
        if !v.iter().any(|o| o.value == now) {
            let label = match now.as_str() {
                "photo" => "pq-kind-photo",
                "phone" => "pq-kind-phone",
                "dropdown" => "pq-kind-choice",
                _ => "pq-kind-short",
            };
            v.insert(
                0,
                SelectOption {
                    value: now,
                    label: t(lang, label, None),
                },
            );
        }
        v
    });
    let seen_options = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![
            SelectOption {
                value: "everyone".into(),
                label: t(lang, "qe-seen-everyone", None),
            },
            SelectOption {
                value: "admins".into(),
                label: t(lang, "qe-seen-admins", None),
            },
        ]
    });
    let changer_options = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![
            SelectOption {
                value: "people".into(),
                label: t(lang, "qe-changed-people", None),
            },
            SelectOption {
                value: "people_media".into(),
                label: t(lang, "qe-changed-media", None),
            },
        ]
    });

    let banner = move || {
        match state.get() {
        EditorState::Saved => Some(view! {
            <p class="form-message form-message-success t-label-regular" role="status">
                <IconView icon=Icon::Check size=18 />
                <span>{t(ui.lang.get(), if is_field { "qe-saved-field" } else { "qe-saved" }, None)}</span>
            </p>
        }
        .into_any()),
        EditorState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            Some(view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), if is_field { "qe-failed-field" } else { "qe-failed" }, Some(&a))}</span>
                </p>
            }
            .into_any())
        }
        _ => None,
    }
    };

    let name = move |k: &'static str, f: &'static str| if is_field { f } else { k };
    let rules = if is_field {
        view! {
            {rule(tr("qe-asks-reason"), Some(tr("qe-asks-reason-caption")), asks_reason, Signal::stored(false))}
            {rule(tr("qe-sees"), Some(tr("qe-sees-caption")), sees, Signal::stored(false))}
            {rule(tr("qe-changes"), None, changes, Signal::derive(move || !sees.get()))}
            {rule(tr("qe-tag-note"), Some(tr("qe-tag-note-caption")), tag_note, Signal::stored(false))}
            <Select label=tr("qe-changed-by") options=changer_options value=changed_by />
        }
        .into_any()
    } else {
        view! {
            {rule(tr("qe-required"), None, required, Signal::stored(false))}
            {rule(tr("qe-locks"), Some(tr("qe-locks-caption")), locks, Signal::stored(false))}
            {rule(tr("qe-fills"), Some(tr("qe-fills-caption")), fills, Signal::stored(false))}
            <Select label=tr("qe-seen-by") options=seen_options value=seen_by />
        }
        .into_any()
    };

    // Remove: username and phone stay (people log in with them); a new one has nothing
    // to remove.
    let removable = key.get_value().is_some()
        && !matches!(&editing, Editing::Question(Some(q)) if matches!(q.kind, QuestionKind::Username | QuestionKind::Phone));
    let remove_open = RwSignal::new(false);
    let remove_title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        let lang = ui.lang.get();
        let w = words
            .as_ref()
            .map(|w| w.get(lang.tag()).to_string())
            .unwrap_or_default();
        a.set("name", w);
        t(lang, "pq-delete-title", Some(&a))
    });
    let remove_body = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("count", answered);
        t(
            ui.lang.get(),
            if answered == 0 {
                "pq-delete-none"
            } else {
                "pq-delete-body"
            },
            Some(&a),
        )
    });
    let remove_now = Callback::new(move |_| {
        remove_open.set(false);
        if let Some(k) = key.get_value() {
            on_remove.run((list.to_string(), k));
        }
    });

    let actions = move || {
        view! {
            <Button label=tr("qe-save") busy=Signal::derive(move || state.get() == EditorState::Saving)
                busy_label=tr("qe-saving") on_click=save />
            {removable.then(|| view! {
                <Button label=tr(name("qe-remove", "qe-remove-field")) kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| remove_open.set(true)) />
            })}
        }
    };

    let form = view! {
        <div class="qe-form">
            <nav class="qe-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
            <h1 class="t-large-title qe-title" dir="auto">{title}</h1>
            {banner}
            <div class="qe-ltr"><TextField label=tr(name("qe-en", "qe-field-en")) value=en error=en_error /></div>
            <div class="qe-ltr"><TextField label=tr(name("qe-fr", "qe-field-fr")) value=fr /></div>
            <div class="qe-ar"><TextField label=tr(name("qe-ar", "qe-field-ar")) value=ar /></div>
            <Select label=tr("qe-type") options=kind_options value=kind locks=fixed />
            <Show when=move || shows_choices.get()>
                <ChoiceList choices=choices error=choices_error next=next_choice phone=phone />
            </Show>
            <h2 class="t-headline qe-rules">{tr("qe-rules")}</h2>
            {rules}
            {(!phone).then(|| view! { <div class="qe-actions">{actions}</div> })}
        </div>
    };

    let types = (!phone).then(|| {
        let rows = kinds
            .iter()
            .map(|(value, label)| {
                let value = *value;
                view! {
                    <button type="button" class="row row-button qe-type-row" disabled=fixed
                        aria-pressed=move || if kind.get() == value { "true" } else { "false" }
                        on:click=move |_| kind.set(value.to_string())>
                        <span class="row-text"><span class="row-title t-body">{tr(label)}</span></span>
                        <IconView icon=Icon::Chevron size=20 />
                    </button>
                }
            })
            .collect_view();
        view! {
            <aside class="qe-types">
                <h2 class="t-headline qe-types-title">{tr("qe-types")}</h2>
                <p class="t-caption qe-types-note">{tr("qe-types-note")}</p>
                <div class="list-card">{rows}</div>
            </aside>
        }
    });

    view! {
        <div class="qe" class:qe-phone=phone>
            {form}
            {types}
            {phone.then(|| view! { <div class="pq-bar qe-bar">{actions}</div> })}
            <Sheet open=remove_open title=remove_title body=remove_body form=true confirm_dialog=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| remove_open.set(false)) />
                    <Button label=tr(name("pq-delete-question", "pq-delete-field")) kind=ButtonKind::Destructive on_click=remove_now />
                }.into_any()) />
        </div>
    }
}

/// The choices under the answer type: drag by the handle, remove, Add a choice. The
/// application form's editor (P1.20) also lists a grid's rows and columns with it, and a
/// scale's two ends without handle, remove or add (`plain`).
#[component]
pub(crate) fn ChoiceList(
    choices: RwSignal<Vec<ChoiceRow>>,
    error: RwSignal<Option<String>>,
    next: StoredValue<usize>,
    phone: bool,
    /// Instead of "Choices".
    #[prop(optional, into)]
    title: Option<Signal<String>>,
    /// Instead of "Add a choice".
    #[prop(optional, into)]
    add: Option<Signal<String>>,
    #[prop(optional)] plain: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = title.unwrap_or_else(|| tr("qe-choices"));
    let add = add.unwrap_or_else(|| tr("qe-choices-add"));
    let list_ref = NodeRef::<leptos::html::Div>::new();
    // Dragging: the held row and how far it moved; every row's middle when picked up.
    let held = RwSignal::new(None::<usize>);
    let drag_dy = RwSignal::new(0.0_f64);
    let picked = StoredValue::new((Vec::<f64>::new(), 0.0_f64));
    let measure = move |y: f64| {
        use wasm_bindgen::JsCast;
        let mut mids = Vec::new();
        let Some(list) = list_ref.get_untracked() else {
            return;
        };
        if let Ok(rows) = list.query_selector_all(".qe-choice") {
            for n in 0..rows.length() {
                if let Some(el) = rows
                    .item(n)
                    .and_then(|x| x.dyn_into::<web_sys::Element>().ok())
                {
                    let b = el.get_bounding_client_rect();
                    mids.push(b.top() + b.height() / 2.0);
                }
            }
        }
        picked.set_value((mids, y));
    };
    let lang_label = move |k: &'static str| tr(k);
    let input = move |value: RwSignal<String>, label: Signal<String>, ar: bool| {
        view! {
            <div class="field-box qe-choice-box" class:qe-ar=ar>
                <input class="field-input t-body" type="text" aria-label=label dir=if ar { "rtl" } else { "ltr" }
                    prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev)) />
            </div>
        }
    };
    let rows = move || {
        let list = choices.get();
        let count = list.len();
        list.into_iter()
            .enumerate()
            .map(|(i, r)| {
                view! {
                    <div class="qe-choice" class:qe-choice-plain=plain class:qe-choice-held=move || held.get() == Some(i)
                        style:transform=move || if held.get() == Some(i) { format!("translateY({}px)", drag_dy.get()) } else { String::new() }>
                        <span class="pq-handle qe-choice-handle" aria-hidden="true" hidden=plain
                            on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                                if ev.button() != 0 { return; }
                                ev.prevent_default();
                                use wasm_bindgen::JsCast;
                                if let Some(el) = ev.current_target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()) {
                                    let _ = el.set_pointer_capture(ev.pointer_id());
                                }
                                measure(f64::from(ev.client_y()));
                                drag_dy.set(0.0);
                                held.set(Some(i));
                            }
                            on:pointermove=move |ev: leptos::ev::PointerEvent| {
                                if held.get_untracked().is_some() {
                                    drag_dy.set(f64::from(ev.client_y()) - picked.with_value(|p| p.1));
                                }
                            }
                            on:pointerup=move |_| {
                                if let Some(from) = held.get_untracked() {
                                    let gap = picked.with_value(|p| crate::screens::reorder::landing_gap(&p.0, from, drag_dy.get_untracked()));
                                    let to = if gap > from { gap - 1 } else { gap };
                                    if to != from && to < count {
                                        choices.update(|c| { let r = c.remove(from); c.insert(to, r); });
                                    }
                                }
                                held.set(None);
                            }
                            on:pointercancel=move |_| held.set(None)>
                            <IconView icon=Icon::Menu size=20 />
                        </span>
                        <div class="qe-choice-words">
                            {input(r.en, lang_label("qe-choices-en"), false)}
                            {input(r.fr, lang_label("qe-choices-fr"), false)}
                            {input(r.ar, lang_label("qe-choices-ar"), true)}
                        </div>
                        {(!plain).then(|| view! {
                            <IconButton icon=Icon::Close label=tr("qe-choices-remove")
                                on_click=Callback::new(move |_| choices.update(|c| { c.retain(|x| x.id != r.id); })) />
                        })}
                    </div>
                }
            })
            .collect_view()
    };
    view! {
        <div class="qe-choices" class:qe-choices-phone=phone class:qe-choices-plain=plain>
            <span class="t-label qe-choices-title">{title}</span>
            {if phone && !plain {
                view! { <span class="t-caption qe-choices-note">{tr("qe-choices-order")}</span> }.into_any()
            } else {
                view! {
                    <div class="qe-choices-langs t-caption" aria-hidden="true">
                        <span>{tr("qe-choices-en")}</span><span>{tr("qe-choices-fr")}</span><span>{tr("qe-choices-ar")}</span>
                    </div>
                }.into_any()
            }}
            <div class="qe-choice-list" node_ref=list_ref>{rows}</div>
            {move || error.get().map(|e| view! {
                <p class="field-note field-note-error t-caption qe-choices-error" role="alert">
                    <IconView icon=Icon::Alert size=16 />
                    <span>{e}</span>
                </p>
            })}
            {(!plain).then(|| view! {
                <div>
                    <Button label=add kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                        let id = next.get_value();
                        next.set_value(id + 1);
                        choices.update(|c| c.push(choice_row(id, None)));
                    }) />
                </div>
            })}
        </div>
    }
}

/// The debug page `#qe-<full|new|error|saving|saved|failed|field|hidden|choice|fewchoices>`.
#[cfg(debug_assertions)]
#[component]
pub fn QuestionEditorPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let lists = crate::screens::profile_questions::sample();
    let knew = lists
        .questions
        .iter()
        .find(|q| q.key == "knew_wameedh")
        .cloned();
    let mut posts = lists.fields.iter().find(|f| f.key == "no_posts").cloned();
    if let Some(p) = posts.as_mut() {
        p.asks_reason = true;
        p.tag_note = true;
        p.changed_by = "people_media".into();
        p.person_sees = state != "hidden";
    }
    let heard = lists
        .questions
        .iter()
        .find(|q| q.key == "heard_from")
        .cloned()
        .map(|mut q| {
            // Figma's choices (742:228771).
            q.kind = QuestionKind::Choice;
            q.options = serde_json::from_value(json!([
                { "value": "friends", "en": "Friends", "fr": "Des amis", "ar": "من الأصدقاء" },
                { "value": "instagram", "en": "Instagram", "fr": "Instagram", "ar": "إنستغرام" },
                { "value": "workshop", "en": "A workshop", "fr": "Un atelier", "ar": "ورشة" },
                { "value": "stand", "en": "The club’s stand", "fr": "Le stand du club", "ar": "جناح النادي" },
                { "value": "other", "en": "Other", "fr": "Autre", "ar": "أخرى" },
            ]))
            .ok();
            q
        });
    let editing = match state.as_str() {
        "new" => Editing::Question(None),
        "choice" | "fewchoices" => Editing::Question(heard),
        "field" | "hidden" => Editing::Field(posts),
        _ => Editing::Question(knew),
    };
    let st = RwSignal::new(match state.as_str() {
        "saving" => EditorState::Saving,
        "saved" => EditorState::Saved,
        "failed" => EditorState::Failed("D-500".into()),
        _ => EditorState::Idle,
    });
    let start_error = state == "error";
    // "fewchoices": Save pressed with one choice left (744:255).
    let start_choices_error = state == "fewchoices";
    let editing = StoredValue::new(editing);
    let screen = move |phone: bool| {
        view! {
            <QuestionEditor editing=editing.get_value() state=st phone=phone start_error=start_error
                start_choices_error=start_choices_error
                on_save=Callback::new(move |_| st.set(EditorState::Saved))
                on_remove=Callback::new(|_| {}) on_back=Callback::new(|_| {}) />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("settings")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
