//! P1.20 Question editor of the application form (PC 59:3961, phone 85:9333), redrawn on
//! 17 Dec in three languages (abdallah, 16 Dec: "we will have to give em in the right
//! langugage to be professional"): the question and its help text in English, French and
//! Arabic (816:501), the type, then what the type needs: choices side by side in the three
//! languages (816:1435), a scale's ends (817:928), a grid's rows and columns (817:1311), a
//! file's formats, size and count (816:501), a picture and its caption (406:67175). Rules:
//! Required; Auto-flag with the answer that flags, for the kinds with set answers (vision
//! 7.6: the application goes to the bottom of the list with a quiet mark, never declined);
//! "Flag answers that look machine-written" on a paragraph (R25, a hint for reviewers).
//! The 16 types sit beside on PC. Save writes the question into the form and saves the
//! form whole; Delete question asks first, in the builder.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::profile::{Choice, Words};
use wameedh_supa::workshops::{Flag, FormQuestion, QuestionSettings};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Select, SelectOption, TextField, menu::MANY_SEP,
    menu::split_many,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::form_builder::FormBuilder;
use crate::screens::question_editor::{ChoiceList, ChoiceRow, EditorState, choice_row};
use crate::screens::question_picture::PictureEditor;

/// The types in Figma's order (406:67175): the picture first, the file last.
pub const KINDS: [&str; 16] = [
    "picture",
    "short",
    "paragraph",
    "number",
    "phone",
    "email",
    "choice",
    "checkboxes",
    "dropdown",
    "yes_no",
    "scale",
    "choice_grid",
    "checkbox_grid",
    "date",
    "time",
    "file",
];

const FORMATS: [&str; 8] = [
    "pdf", "image", "doc", "sheet", "slides", "zip", "video", "audio",
];
const SIZES: [u32; 6] = [1, 5, 10, 25, 50, 100];
const COUNTS: [u32; 5] = [1, 2, 3, 5, 10];

fn has_choices(kind: &str) -> bool {
    matches!(kind, "choice" | "checkboxes" | "dropdown")
}

/// The kinds whose answers are set in advance, so a rule can name one.
fn flaggable(kind: &str) -> bool {
    has_choices(kind) || kind == "yes_no"
}

fn grid(kind: &str) -> bool {
    matches!(kind, "choice_grid" | "checkbox_grid")
}

/// A row of three-language words, for a list that has no values (a grid's rows).
fn words_row(id: usize, w: Option<&Words>) -> ChoiceRow {
    choice_row(
        id,
        w.map(|w| Choice {
            value: String::new(),
            for_answer: None,
            words: w.clone(),
        })
        .as_ref(),
    )
}

fn row_words(r: &ChoiceRow) -> Words {
    let opt = |s: String| {
        let s = s.trim().to_string();
        (!s.is_empty()).then_some(s)
    };
    Words {
        en: r.en.get_untracked().trim().to_string(),
        fr: opt(r.fr.get_untracked()),
        ar: opt(r.ar.get_untracked()),
    }
}

fn opt_words(en: RwSignal<String>, fr: RwSignal<String>, ar: RwSignal<String>) -> Option<Words> {
    let w = Words {
        en: en.get_untracked().trim().to_string(),
        fr: Some(fr.get_untracked().trim().to_string()).filter(|s| !s.is_empty()),
        ar: Some(ar.get_untracked().trim().to_string()).filter(|s| !s.is_empty()),
    };
    (!w.en.is_empty()).then_some(w)
}

/// The type's name: in the list beside, and in the Type box ("File" there).
fn type_label(lang: Lang, kind: &str, in_box: bool) -> String {
    if in_box && kind == "file" {
        return t(lang, "fb-kind-file", None);
    }
    t(lang, &format!("fq-type-{kind}"), None)
}

/// The key a choice goes by in the Auto-flag box: its value, or one for a new choice.
fn choice_key(r: &ChoiceRow) -> String {
    r.value
        .get_value()
        .unwrap_or_else(|| format!("new{}", r.id))
}

#[component]
pub fn FormQuestionEditor(
    form: FormBuilder,
    /// The question's place, or None for a new one (added at the end).
    at: Option<usize>,
    phone: bool,
    /// Saves the whole form (the app's side).
    on_save: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let start = form.start.get_value();
    let kinds: Vec<&'static str> = KINDS
        .into_iter()
        .filter(|k| !form.meeting || !matches!(*k, "picture" | "file"))
        .collect();
    let given = at.and_then(|i| form.questions.with_untracked(|q| q.get(i).cloned()));
    let at = StoredValue::new(at);
    let q = given.clone().unwrap_or_else(|| FormQuestion {
        kind: "short".into(),
        ..Default::default()
    });
    let s = q.settings.clone();
    let sig = |w: Option<&Words>, lang: &str| {
        RwSignal::new(
            w.map(|w| match lang {
                "fr" => w.fr.clone().unwrap_or_default(),
                "ar" => w.ar.clone().unwrap_or_default(),
                _ => w.en.clone(),
            })
            .unwrap_or_default(),
        )
    };
    let label = (q.kind != "picture").then_some(&q.label);
    let (en, fr, ar) = (sig(label, "en"), sig(label, "fr"), sig(label, "ar"));
    let help = q.help.as_ref();
    let (hen, hfr, har) = (sig(help, "en"), sig(help, "fr"), sig(help, "ar"));
    let cap = s.caption.as_ref();
    let (cen, cfr, car) = (sig(cap, "en"), sig(cap, "fr"), sig(cap, "ar"));
    let kind = RwSignal::new(q.kind.clone());
    let required = RwSignal::new(q.required);
    let flag_on = RwSignal::new(q.flag.is_some());
    let flag_answer = RwSignal::new(
        q.flag
            .as_ref()
            .map(|f| f.answer.clone())
            .unwrap_or_default(),
    );
    let machine = RwSignal::new(s.machine);
    let picture = form.picture;
    picture.fill(s.picture.clone());

    // Choices, a grid's rows and columns, a scale's two ends.
    let next = StoredValue::new(1000usize);
    let rows_of = |list: Vec<ChoiceRow>| -> Vec<ChoiceRow> {
        if list.is_empty() {
            vec![choice_row(0, None), choice_row(1, None)]
        } else {
            list
        }
    };
    let choices = RwSignal::new(rows_of(
        s.choices
            .iter()
            .enumerate()
            .map(|(i, c)| choice_row(i, Some(c)))
            .collect(),
    ));
    let grid_rows = RwSignal::new(rows_of(
        s.rows
            .iter()
            .enumerate()
            .map(|(i, w)| words_row(i, Some(w)))
            .collect(),
    ));
    let grid_columns = RwSignal::new(rows_of(
        s.columns
            .iter()
            .enumerate()
            .map(|(i, w)| words_row(i, Some(w)))
            .collect(),
    ));
    let ends = RwSignal::new(vec![
        words_row(0, s.low.as_ref()),
        words_row(1, s.high.as_ref()),
    ]);
    let from = RwSignal::new(s.from.unwrap_or(1).to_string());
    let to = RwSignal::new(s.to.unwrap_or(5).to_string());
    let formats = RwSignal::new(s.formats.join(MANY_SEP));
    let size = RwSignal::new(s.size_mb.unwrap_or(10).to_string());
    let files = RwSignal::new(s.files.unwrap_or(1).to_string());

    let en_error = RwSignal::new(None::<String>);
    let choices_error = RwSignal::new(None::<String>);
    let grid_error = RwSignal::new(None::<String>);
    let no_error = RwSignal::new(None::<String>);
    let types_error = RwSignal::new(false);
    let state = RwSignal::new(EditorState::Idle);
    Effect::new(move |_| {
        if !en.get().trim().is_empty() {
            en_error.set(None);
        }
    });
    Effect::new(move |_| {
        if !formats.get().is_empty() {
            types_error.set(false);
        }
    });
    // The form's save is back: the question saved, or the form's error shows here.
    Effect::new(move |_| {
        let busy = form.saving.get();
        if state.get_untracked() == EditorState::Saving && !busy {
            state.set(match form.failed.get_untracked() {
                Some(code) => EditorState::Failed(code.as_str().to_string()),
                None => EditorState::Saved,
            });
        }
    });

    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let (a, b, c) = if kind.get() == "picture" {
            (cen, cfr, car)
        } else {
            (en, fr, ar)
        };
        let typed = match lang {
            Lang::Fr => b.get(),
            Lang::Ar => c.get(),
            _ => a.get(),
        };
        for w in [typed, a.get()] {
            if !w.trim().is_empty() {
                return w;
            }
        }
        t(lang, "qe-new-question", None)
    });

    let save = Callback::new(move |_| {
        if state.get_untracked() == EditorState::Saving {
            return;
        }
        let lang = ui.lang.get_untracked();
        let k = kind.get_untracked();
        let mut wrong = false;
        if k != "picture" && en.get_untracked().trim().is_empty() {
            en_error.set(Some(t(lang, "qe-en-question", None)));
            wrong = true;
        }
        let filled = |list: RwSignal<Vec<ChoiceRow>>| {
            list.with_untracked(|c| {
                c.iter()
                    .filter(|r| !r.en.get_untracked().trim().is_empty())
                    .count()
            })
        };
        if has_choices(&k) && filled(choices) < 2 {
            choices_error.set(Some(t(lang, "qe-choices-two", None)));
            wrong = true;
        }
        if grid(&k) && (filled(grid_rows) == 0 || filled(grid_columns) == 0) {
            grid_error.set(Some(t(lang, "fq-grid-empty", None)));
            wrong = true;
        }
        if k == "file" && formats.get_untracked().is_empty() {
            types_error.set(true);
            wrong = true;
        }
        if k == "picture" && picture.picture.get_untracked().is_none() {
            picture.missing.set(true);
            wrong = true;
        }
        if wrong || (k == "picture" && picture.sending.with_untracked(Option::is_some)) {
            return;
        }
        // Choices keep their values; a new one takes the first free "c<n>".
        let mut taken: Vec<String> = choices.with_untracked(|c| {
            c.iter()
                .filter_map(|r| r.value.get_value())
                .collect::<Vec<_>>()
        });
        let mut renamed = Vec::new();
        let mut settings = QuestionSettings::default();
        if has_choices(&k) {
            settings.choices = choices.with_untracked(|c| {
                c.iter()
                    .filter(|r| !r.en.get_untracked().trim().is_empty())
                    .map(|r| {
                        let value = r.value.get_value().unwrap_or_else(|| {
                            let v = (1..)
                                .map(|n| format!("c{n}"))
                                .find(|v| !taken.contains(v))
                                .unwrap_or_default();
                            taken.push(v.clone());
                            renamed.push((choice_key(r), v.clone()));
                            r.value.set_value(Some(v.clone()));
                            v
                        });
                        Choice {
                            value,
                            for_answer: None,
                            words: row_words(r),
                        }
                    })
                    .collect()
            });
        }
        if grid(&k) {
            let words = |list: RwSignal<Vec<ChoiceRow>>| {
                list.with_untracked(|c| {
                    c.iter()
                        .filter(|r| !r.en.get_untracked().trim().is_empty())
                        .map(row_words)
                        .collect()
                })
            };
            settings.rows = words(grid_rows);
            settings.columns = words(grid_columns);
        }
        if k == "scale" {
            settings.from = from.get_untracked().parse().ok();
            settings.to = to.get_untracked().parse().ok();
            let end = |i: usize| {
                ends.with_untracked(|e| e.get(i).map(row_words))
                    .filter(|w| !w.en.is_empty())
            };
            settings.low = end(0);
            settings.high = end(1);
        }
        if k == "file" {
            settings.formats = split_many(&formats.get_untracked());
            settings.size_mb = size.get_untracked().parse().ok();
            settings.files = files.get_untracked().parse().ok();
        }
        if k == "picture" {
            settings.caption = opt_words(cen, cfr, car);
            settings.picture = picture.picture.get_untracked();
        }
        settings.machine = !form.feedback && k == "paragraph" && machine.get_untracked();
        let mut answer = flag_answer.get_untracked();
        if let Some((_, v)) = renamed.iter().find(|(key, _)| *key == answer) {
            answer = v.clone();
            flag_answer.set(answer.clone());
        }
        let flag =
            (!form.feedback && flaggable(&k) && flag_on.get_untracked() && !answer.is_empty())
                .then_some(Flag { answer });
        let question = FormQuestion {
            id: given.as_ref().map(|g| g.id.clone()).unwrap_or_default(),
            kind: k.clone(),
            label: if k == "picture" {
                Words::default()
            } else {
                opt_words(en, fr, ar).unwrap_or_default()
            },
            help: (k != "picture").then(|| opt_words(hen, hfr, har)).flatten(),
            required: k != "picture" && required.get_untracked(),
            flag,
            settings,
            answered: given.as_ref().map_or(0, |g| g.answered),
        };
        form.questions.update(|qs| match at.get_value() {
            Some(i) if i < qs.len() => qs[i] = question,
            _ => {
                qs.push(question);
                at.set_value(Some(qs.len() - 1));
            }
        });
        form.no_questions.set(false);
        state.set(EditorState::Saving);
        on_save.run(());
        if !form.saving.get_untracked() {
            state.set(match form.failed.get_untracked() {
                Some(code) => EditorState::Failed(code.as_str().to_string()),
                None => EditorState::Saved,
            });
        }
    });

    // The debug pages' states.
    match start.as_deref() {
        Some("noquestion") => {
            en.set(String::new());
            en_error.set(Some(t(ui.lang.get_untracked(), "qe-en-question", None)));
        }
        Some("notypes") => {
            formats.set(String::new());
            types_error.set(true);
        }
        #[cfg(debug_assertions)]
        Some(s) if s.starts_with("picture") => {
            crate::screens::question_picture::sample(&picture, s)
        }
        Some("saved") => state.set(EditorState::Saved),
        Some("notsaved") => state.set(EditorState::Failed("D-500".into())),
        _ => {}
    }

    let banner = move || match state.get() {
        EditorState::Saved => Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>{t(ui.lang.get(), "fq-saved", None)}</span>
                </p>
            }
            .into_any(),
        ),
        EditorState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(ui.lang.get(), if form.meeting { "mee-not-added" } else { "fq-failed" }, Some(&a))}</span>
                    </p>
                }
                .into_any(),
            )
        }
        _ => None,
    };

    let of_kinds = kinds.clone();
    let kind_options = Signal::derive(move || {
        let lang = ui.lang.get();
        of_kinds
            .iter()
            .map(|k| SelectOption {
                value: (*k).into(),
                label: type_label(lang, k, true),
            })
            .collect::<Vec<_>>()
    });
    let numbers = move |list: Vec<u32>, key: Option<&'static str>| {
        Signal::derive(move || {
            let lang = ui.lang.get();
            list.iter()
                .map(|n| SelectOption {
                    value: n.to_string(),
                    label: match key {
                        Some(k) => {
                            let mut a = FluentArgs::new();
                            a.set("n", *n);
                            t(lang, k, Some(&a))
                        }
                        None => n.to_string(),
                    },
                })
                .collect::<Vec<_>>()
        })
    };
    let format_options = Signal::derive(move || {
        let lang = ui.lang.get();
        FORMATS
            .iter()
            .map(|f| SelectOption {
                value: (*f).into(),
                label: t(lang, &format!("fb-format-{f}"), None),
            })
            .collect::<Vec<_>>()
    });
    let flag_options = Signal::derive(move || {
        let lang = ui.lang.get();
        if kind.get() == "yes_no" {
            return vec![
                SelectOption {
                    value: "yes".into(),
                    label: t(lang, "fq-yes", None),
                },
                SelectOption {
                    value: "no".into(),
                    label: t(lang, "fq-no", None),
                },
            ];
        }
        choices.with(|c| {
            c.iter()
                .filter(|r| !r.en.get().trim().is_empty())
                .map(|r| SelectOption {
                    value: choice_key(r),
                    label: match lang {
                        Lang::Fr if !r.fr.get().trim().is_empty() => r.fr.get(),
                        Lang::Ar if !r.ar.get().trim().is_empty() => r.ar.get(),
                        _ => r.en.get(),
                    },
                })
                .collect()
        })
    });

    let words3 = move |keys: [&'static str; 3],
                       values: [RwSignal<String>; 3],
                       error: Option<RwSignal<Option<String>>>| {
        let error = error.unwrap_or(no_error);
        view! {
            <div class="qe-ltr"><TextField label=tr(keys[0]) value=values[0] error=error /></div>
            <div class="qe-ltr"><TextField label=tr(keys[1]) value=values[1] /></div>
            <div class="qe-ar"><TextField label=tr(keys[2]) value=values[2] /></div>
        }
    };

    let settings_view = move || {
        let k = kind.get();
        match k.as_str() {
            _ if has_choices(&k) => view! {
                <ChoiceList choices=choices error=choices_error next=next phone=phone />
            }
            .into_any(),
            _ if grid(&k) => view! {
                <ChoiceList choices=grid_rows error=no_error next=next phone=phone
                    title=tr("fq-rows") add=tr("fq-add-row") />
                <ChoiceList choices=grid_columns error=grid_error next=next phone=phone
                    title=tr("fq-columns") add=tr("fq-add-column") />
            }
            .into_any(),
            "scale" => view! {
                <div class="fq-pair">
                    <Select label=tr("fq-from") options=numbers(vec![0, 1], None) value=from />
                    <Select label=tr("fq-to") options=numbers((2..=10).collect(), None) value=to />
                </div>
                <ChoiceList choices=ends error=no_error next=next phone=phone title=tr("fq-ends") plain=true />
            }
            .into_any(),
            "file" => view! {
                <h2 class="t-headline qe-rules">{tr("fq-limits")}</h2>
                <div class="fq-limits">
                    <Select label=tr("fq-formats") options=format_options value=formats many=true />
                    <Select label=tr("fq-size") options=numbers(SIZES.to_vec(), Some("fb-size")) value=size />
                    <Select label=tr("fq-files") options=numbers(COUNTS.to_vec(), None) value=files />
                </div>
                {move || types_error.get().then(|| view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(ui.lang.get(), "fq-no-types", None)}</span>
                    </p>
                })}
            }
            .into_any(),
            "picture" => view! { <PictureEditor form=picture /> }.into_any(),
            _ => ().into_any(),
        }
    };

    let rule = crate::screens::question_editor::rule;
    let rules = move || {
        let k = kind.get();
        if k == "picture" || form.meeting {
            return ().into_any();
        }
        view! {
            <h2 class="t-headline qe-rules">{tr("qe-rules")}</h2>
            {rule(tr("qe-required"), None, required, Signal::stored(false))}
            {(!form.feedback && flaggable(&k)).then(|| view! {
                {rule(tr("fq-flag"), Some(tr("fq-flag-caption")), flag_on, Signal::stored(false))}
                <Show when=move || flag_on.get()>
                    <Select label=tr("fq-flag-when") options=flag_options value=flag_answer />
                </Show>
            })}
            {(!form.feedback && k == "paragraph").then(|| rule(tr("fq-machine"), Some(tr("fq-machine-caption")), machine, Signal::stored(false)))}
        }
        .into_any()
    };

    let delete = Callback::new(move |_| {
        if let Some(i) = at.get_value() {
            form.chosen.set(Some(i));
            form.deleting.set(Some(i));
        }
        on_back.run(());
    });
    let saving = Signal::derive(move || state.get() == EditorState::Saving);
    let sending = Signal::derive(move || kind.get() == "picture" && picture.uploading());
    let actions = move |bar: bool| {
        view! {
            <Button label=tr(if form.meeting { "mee-ask-it" } else { "qe-save" }) busy=saving busy_label=tr("qe-saving") disabled=sending on_click=save />
            {(!bar && !form.meeting && at.get_value().is_some()).then(|| view! {
                <Button label=tr("fq-delete") kind=ButtonKind::Quiet on_click=delete />
            })}
        }
    };

    let words_part = move || {
        if kind.get() == "picture" {
            words3(
                ["fq-cap-en", "fq-cap-fr", "fq-cap-ar"],
                [cen, cfr, car],
                None,
            )
            .into_any()
        } else {
            view! {
                {words3(["qe-en", "qe-fr", "qe-ar"], [en, fr, ar], Some(en_error))}
                {words3(["fq-help-en", "fq-help-fr", "fq-help-ar"], [hen, hfr, har], None)}
            }
            .into_any()
        }
    };
    let main = view! {
        <div class="qe-form">
            <nav class="qe-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
            <h1 class="t-large-title qe-title" dir="auto">{title}</h1>
            {banner}
            {words_part}
            <Select label=tr("fq-type") options=kind_options value=kind />
            {settings_view}
            {rules}
            {(!phone).then(|| view! { <div class="qe-actions">{actions(false)}</div> })}
        </div>
    };
    let types = (!phone).then(|| {
        let n = kinds.len();
        let rows = kinds
            .iter()
            .map(|value| {
                let value = *value;
                view! {
                    <button type="button" class="row row-button qe-type-row"
                        aria-pressed=move || if kind.get() == value { "true" } else { "false" }
                        on:click=move |_| kind.set(value.to_string())>
                        <span class="row-text"><span class="row-title t-body">
                            {move || type_label(ui.lang.get(), value, false)}
                        </span></span>
                    </button>
                }
            })
            .collect_view();
        let count = Signal::derive(move || {
            let mut a = FluentArgs::new();
            a.set("n", n);
            t(ui.lang.get(), "fq-types", Some(&a))
        });
        view! {
            <aside class="qe-types">
                <h2 class="t-headline qe-types-title">{count}</h2>
                <div class="list-card">{rows}</div>
            </aside>
        }
    });
    view! {
        <div class="qe fq" class:qe-phone=phone>
            {main}
            {types}
            {phone.then(|| view! { <div class="pq-bar qe-bar">{actions(true)}</div> })}
        </div>
    }
}

/// The debug pages' questions (`#wf-q<file|choice|scale|grid|paragraph|picture|new>` and
/// the states `#wf-q<noquestion|notypes|saved|notsaved>`, all on the file question).
#[cfg(debug_assertions)]
pub fn sample(form: &FormBuilder, state: &str) -> Option<usize> {
    let w = |en: &str, fr: &str, ar: &str| Words {
        en: en.into(),
        fr: Some(fr.into()),
        ar: Some(ar.into()),
    };
    let blank = |kind: &str, label: Words| FormQuestion {
        id: format!("x{kind}"),
        kind: kind.into(),
        label,
        ..Default::default()
    };
    let q = match state {
        "new" => {
            form.start.set_value(None);
            return None;
        }
        "choice" => {
            let c = |v: &str, en: &str, fr: &str, ar: &str| Choice {
                value: v.into(),
                for_answer: None,
                words: w(en, fr, ar),
            };
            FormQuestion {
                required: true,
                flag: Some(Flag {
                    answer: "yes".into(),
                }),
                settings: QuestionSettings {
                    choices: vec![c("yes", "Yes", "Oui", "نعم"), c("no", "No", "Non", "لا")],
                    ..Default::default()
                },
                ..blank(
                    "choice",
                    w(
                        "Have you programmed a microcontroller before?",
                        "As-tu déjà programmé un microcontrôleur ?",
                        "هل برمجت متحكمًا دقيقًا من قبل؟",
                    ),
                )
            }
        }
        "scale" => FormQuestion {
            required: true,
            settings: QuestionSettings {
                from: Some(1),
                to: Some(5),
                low: Some(w("Not at all", "Pas du tout", "إطلاقًا")),
                high: Some(w("Very sure", "Très à l’aise", "متمكن جدًا")),
                ..Default::default()
            },
            ..blank(
                "scale",
                w(
                    "How sure are you about C?",
                    "À quel point es-tu à l’aise en C ?",
                    "ما مدى تمكنك من لغة C؟",
                ),
            )
        },
        "grid" => FormQuestion {
            required: true,
            settings: QuestionSettings {
                rows: (1..=3)
                    .map(|n| {
                        w(
                            &format!("Session {n}"),
                            &format!("Séance {n}"),
                            &format!("الحصة {n}"),
                        )
                    })
                    .collect(),
                columns: vec![
                    w("Morning", "Matin", "صباحًا"),
                    w("Afternoon", "Après-midi", "مساءً"),
                ],
                ..Default::default()
            },
            ..blank(
                "choice_grid",
                w(
                    "When can you come to each session?",
                    "Quand peux-tu venir à chaque séance ?",
                    "متى يمكنك الحضور في كل حصة؟",
                ),
            )
        },
        "paragraph" => FormQuestion {
            required: true,
            help: Some(w(
                "A few lines is enough",
                "Quelques lignes suffisent",
                "بضعة أسطر تكفي",
            )),
            settings: QuestionSettings {
                machine: true,
                ..Default::default()
            },
            ..blank(
                "paragraph",
                w(
                    "Why do you want to join?",
                    "Pourquoi veux-tu participer ?",
                    "لماذا تريد الانضمام؟",
                ),
            )
        },
        "picturenone" | "picturemissing" => blank("picture", Words::default()),
        "picture" | "pictureuploading" | "picturestopped" | "picturebig" | "picturewrong" => {
            FormQuestion {
                settings: QuestionSettings {
                    picture: (state == "picture").then(|| "3".into()),
                    caption: Some(w(
                        "The circuit for the next question",
                        "Le circuit pour la question suivante",
                        "الدارة الخاصة بالسؤال التالي",
                    )),
                    ..Default::default()
                },
                ..blank("picture", Words::default())
            }
        }
        _ => FormQuestion {
            help: Some(w(
                "A PDF or a photo is enough",
                "Un PDF ou une photo suffit",
                "يكفي ملف PDF أو صورة",
            )),
            settings: QuestionSettings {
                formats: vec!["pdf".into(), "image".into()],
                size_mb: Some(10),
                files: Some(1),
                ..Default::default()
            },
            answered: 14,
            ..blank(
                "file",
                w(
                    "Your CV or a project you made",
                    "Ton CV ou un projet que tu as réalisé",
                    "سيرتك الذاتية أو مشروع أنجزته",
                ),
            )
        },
    };
    form.start.set_value(Some(state.to_string()));
    form.questions.update(|qs| qs.push(q));
    Some(form.questions.with_untracked(Vec::len) - 1)
}
