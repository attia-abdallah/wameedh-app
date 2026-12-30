//! P1.19 Application form (PC 59:3762, phone 457:33504): the workshop's name, "No
//! questions, one-tap apply", then the questions in order, each with its settings in words
//! ("One choice, required, auto-flag “Yes”"), dragged to reorder like Profile questions.
//! More shows the question's actions: beside the list on PC ("Question 2": Move to…,
//! Duplicate, Required, Delete), in a sheet on a phone (806:644, drawn 16 Dec). Deleting
//! asks first, with how many people answered (140:13241). No questions on: the list gives
//! way to "People apply in one tap" (140:13034), the questions are kept for when it's off.
//!
//! Every change saves the whole form at once; one that doesn't save keeps the changes on
//! screen with a banner (140:13280), and the next change sends them again. The lock Figma
//! drew on every row was taken out (16 Dec): on every row it said nothing.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::workshops::{Editor, Flag, FormQuestion};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Sheet, StateBlock,
    Switch,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::question_picture::PictureForm;
use crate::screens::reorder::{ReorderList, ReorderRow, moved};

/// The application form being built, filled from the draft.
#[derive(Clone, Copy)]
pub struct FormBuilder {
    /// The feedback questions (P4.11), built with the same pages: no one-tap, no auto-flag.
    pub feedback: bool,
    /// One question for the people of a meeting (P7.14): nothing about a form's rules, no
    /// picture and no file, which are added there another way.
    pub meeting: bool,
    pub no_questions: RwSignal<bool>,
    pub questions: RwSignal<Vec<FormQuestion>>,
    /// The last save that failed.
    pub failed: RwSignal<Option<ErrorCode>>,
    /// The question whose actions show (beside on PC, in a sheet on a phone).
    pub chosen: RwSignal<Option<usize>>,
    pub menu_open: RwSignal<bool>,
    pub deleting: RwSignal<Option<usize>>,
    /// A save is on its way; another change during it saves again once it's back.
    pub saving: RwSignal<bool>,
    pub again: RwSignal<bool>,
    /// P1.20 open: a question's place, or None for a new one.
    pub editing: RwSignal<Option<Option<usize>>>,
    /// P1.21 open.
    pub previewing: RwSignal<bool>,
    /// The picture of the question open in P1.20.
    pub picture: PictureForm,
    /// The debug pages' state for the question editor.
    pub start: StoredValue<Option<String>>,
}

impl FormBuilder {
    pub fn new() -> Self {
        Self {
            feedback: false,
            meeting: false,
            no_questions: RwSignal::new(false),
            questions: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
            chosen: RwSignal::new(None),
            menu_open: RwSignal::new(false),
            deleting: RwSignal::new(None),
            saving: RwSignal::new(false),
            again: RwSignal::new(false),
            editing: RwSignal::new(None),
            previewing: RwSignal::new(false),
            picture: PictureForm::new(),
            start: StoredValue::new(None),
        }
    }
    pub fn for_feedback() -> Self {
        Self {
            feedback: true,
            ..Self::new()
        }
    }
    pub fn for_meeting() -> Self {
        Self {
            meeting: true,
            ..Self::for_feedback()
        }
    }
    pub fn fill(&self, e: &Editor) {
        if self.feedback {
            self.questions.set(e.feedback.questions.clone());
        } else {
            self.no_questions.set(e.no_questions);
            self.questions.set(e.questions.clone());
        }
        self.failed.set(None);
        self.chosen.set(None);
        self.menu_open.set(false);
        self.deleting.set(None);
        self.editing.set(None);
        self.previewing.set(false);
    }
}

impl Default for FormBuilder {
    fn default() -> Self {
        Self::new()
    }
}

/// "PDF or image", "PDF, image or ZIP".
fn formats(lang: Lang, f: &[String]) -> Option<String> {
    let words: Vec<String> = f
        .iter()
        .map(|x| t(lang, &format!("fb-format-{x}"), None))
        .collect();
    let (last, rest) = words.split_last()?;
    if rest.is_empty() {
        return Some(last.clone());
    }
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    let mut a = FluentArgs::new();
    a.set("a", rest.join(sep));
    a.set("b", last.clone());
    Some(t(lang, "fb-or", Some(&a)))
}

/// A question's label on its row; a picture shows its caption, or what it is.
pub fn label(lang: Lang, q: &FormQuestion) -> String {
    if q.kind == "picture" {
        return q
            .settings
            .caption
            .as_ref()
            .map(|c| c.get(lang.tag()).to_string())
            .filter(|c| !c.trim().is_empty())
            .unwrap_or_else(|| t(lang, "fb-kind-picture", None));
    }
    q.label.get(lang.tag()).to_string()
}

/// The answer an auto-flag rule names, in the screen's language.
fn answer_words(lang: Lang, q: &FormQuestion, answer: &str) -> String {
    if q.kind == "yes_no" {
        return t(lang, if answer == "no" { "fq-no" } else { "fq-yes" }, None);
    }
    q.settings
        .choices
        .iter()
        .find(|c| c.value == answer)
        .map_or_else(
            || answer.to_string(),
            |c| c.words.get(lang.tag()).to_string(),
        )
}

/// "File, optional, PDF or image, 10 MB, 1 file": the settings in words, in Figma's order.
pub fn caption(lang: Lang, q: &FormQuestion) -> String {
    let mut parts = vec![t(lang, &format!("fb-kind-{}", q.kind), None)];
    if q.kind == "picture" {
        return parts.remove(0);
    }
    parts.push(t(lang, if q.required { "fb-req" } else { "fb-opt" }, None));
    if let Some(Flag { answer }) = &q.flag {
        let mut a = FluentArgs::new();
        a.set("answer", answer_words(lang, q, answer));
        parts.push(t(lang, "fb-flag", Some(&a)));
    }
    if q.kind == "file" {
        parts.extend(formats(lang, &q.settings.formats));
        if let Some(n) = q.settings.size_mb {
            let mut a = FluentArgs::new();
            a.set("n", n);
            parts.push(t(lang, "fb-size", Some(&a)));
        }
        if let Some(n) = q.settings.files {
            let mut a = FluentArgs::new();
            a.set("n", n);
            parts.push(t(lang, "fb-files", Some(&a)));
        }
    }
    if q.missing_language() {
        parts.push(t(lang, "fb-english-only", None));
    }
    parts.join(if lang == Lang::Ar { "، " } else { ", " })
}

/// The same under a feedback question: a picture asks nothing, a scale says its ends (642:983).
pub fn feedback_caption(lang: Lang, q: &FormQuestion) -> String {
    match q.kind.as_str() {
        "picture" => t(lang, "fd-picture", None),
        "scale" => {
            let mut a = FluentArgs::new();
            let kind = t(lang, "fb-kind-scale", None);
            a.set("kind", kind.clone());
            a.set("from", q.settings.from.unwrap_or(1));
            a.set("to", q.settings.to.unwrap_or(5));
            caption(lang, q).replacen(&kind, &t(lang, "fd-scale", Some(&a)), 1)
        }
        _ => caption(lang, q),
    }
}

#[component]
pub fn FormBuilderPage(
    form: FormBuilder,
    /// The workshop's name, under the title.
    #[prop(into)]
    workshop: Signal<String>,
    phone: bool,
    can_edit: bool,
    /// Saves the whole form (the app's side).
    on_save: Callback<()>,
    on_back: Callback<()>,
    /// P1.20: a question to edit (its place), or a new one (None).
    #[prop(optional)]
    on_edit: Option<Callback<Option<usize>>>,
    /// P1.21.
    #[prop(optional)]
    on_preview: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let change = move |f: &dyn Fn(&mut Vec<FormQuestion>)| {
        form.questions.update(|q| f(q));
        on_save.run(());
    };
    // The switch saves when it's flipped, not when the form fills.
    Effect::new(move |was: Option<bool>| {
        let now = form.no_questions.get();
        if was.is_some_and(|w| w != now) {
            on_save.run(());
        }
        now
    });
    let edit = move |i: Option<usize>| {
        form.chosen.set(None);
        form.start.set_value(None);
        form.editing.set(Some(i));
        if let Some(cb) = on_edit {
            cb.run(i);
        }
    };
    let move_question = move |from: usize, to: usize| {
        let Some(q) = moved(form.questions.get_untracked(), from, to) else {
            return;
        };
        let at = if to > from { to - 1 } else { to };
        if form.chosen.get_untracked() == Some(from) {
            form.chosen.set(Some(at));
        }
        form.questions.set(q);
        on_save.run(());
    };

    let banner = move || {
        form.failed.get().map(|code| {
            let mut a = FluentArgs::new();
            a.set("code", code.as_str());
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=20 />
                    <span>{t(ui.lang.get(), "fb-failed", Some(&a))}</span>
                </p>
            }
        })
    };

    let list = move || {
        let lang = ui.lang.get();
        if form.no_questions.get() {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "fb-empty", None) body=t(lang, "fb-empty-body", None) />
            }
            .into_any();
        }
        let qs = form.questions.get();
        if qs.is_empty() {
            return ().into_any();
        }
        let rows: Vec<ReorderRow> = qs
            .iter()
            .enumerate()
            .map(|(i, q)| ReorderRow {
                key: i.to_string(),
                label: label(lang, q),
                caption: if form.feedback {
                    feedback_caption(lang, q)
                } else {
                    caption(lang, q)
                },
                lock: false,
            })
            .collect();
        let more = Callback::new(move |i: usize| {
            let name = qs.get(i).map(|q| label(lang, q)).unwrap_or_default();
            let mut a = FluentArgs::new();
            a.set("name", name);
            let more = t(lang, "fb-more", Some(&a));
            view! {
                <IconButton icon=Icon::More label=more on_click=Callback::new(move |_| {
                    form.chosen.set(Some(i));
                    if phone {
                        form.menu_open.set(true);
                    }
                }) />
            }
            .into_any()
        });
        let open = Callback::new(move |k: String| edit(k.parse().ok()));
        view! {
            <ReorderList rows=rows on_move=Callback::new(move |(f, t)| move_question(f, t)) on_open=open more=more />
        }
        .into_any()
    };

    // The chosen question's actions: Move to…, Duplicate, Required, Delete.
    let actions = move || {
        let i = form.chosen.get()?;
        let lang = ui.lang.get_untracked();
        let qs = form.questions.get_untracked();
        let q = qs.get(i)?.clone();
        let required = RwSignal::new(q.required);
        Effect::new(move |was: Option<bool>| {
            let now = required.get();
            if was.is_some_and(|w| w != now) {
                change(&|qs| {
                    if let Some(q) = qs.get_mut(i) {
                        q.required = now;
                    }
                });
            }
            now
        });
        // Move to…: "To the top", then after each other question.
        let mut places = Vec::new();
        if i > 0 {
            places.push(("0".to_string(), t(lang, "fb-move-top", None)));
        }
        for (j, other) in qs.iter().enumerate() {
            if j != i && j + 1 != i {
                let mut a = FluentArgs::new();
                a.set("name", label(lang, other));
                places.push(((j + 1).to_string(), t(lang, "fb-move-after", Some(&a))));
            }
        }
        let place = RwSignal::new(String::new());
        let place_open = RwSignal::new(false);
        Effect::new(move |_| {
            let p = place.get();
            if let Ok(gap) = p.parse::<usize>() {
                place.set(String::new());
                form.menu_open.set(false);
                move_question(i, gap);
            }
        });
        let duplicate = Callback::new(move |_| {
            change(&|qs| {
                if let Some(q) = qs.get(i).cloned() {
                    qs.insert(
                        i + 1,
                        FormQuestion {
                            id: String::new(),
                            answered: 0,
                            ..q
                        },
                    );
                }
            });
            form.chosen.set(Some(i + 1));
            form.menu_open.set(false);
        });
        let delete = Callback::new(move |_| {
            form.menu_open.set(false);
            form.deleting.set(Some(i));
        });
        let has_required = q.kind != "picture";
        Some(view! {
            <ListCard>
                <span class="menu-anchor fb-move">
                    <ListRow title=tr("fb-move") end=RowEnd::Chevron
                        on_click=Callback::new(move |_| place_open.update(|o| *o = !*o)) />
                    <ChoiceMenu title=tr("fb-move") options=Signal::stored(places) value=place open=place_open
                        phone=Signal::stored(phone) />
                </span>
                <ListRow title=tr("fb-duplicate") end=RowEnd::Chevron on_click=duplicate />
                {has_required.then(|| view! { <ListRow title=tr("fb-required") end=RowEnd::Switch(required) /> })}
                <ListRow title=tr("fb-delete") destructive=true end=RowEnd::Nothing on_click=delete />
            </ListCard>
        })
    };

    // Delete “Your CV or a project you made”? with how many answered.
    let delete_open = RwSignal::new(false);
    Effect::new(move |_| {
        let want = form.deleting.get().is_some();
        if delete_open.get_untracked() != want {
            delete_open.set(want);
        }
    });
    Effect::new(move |_| {
        if !delete_open.get() && form.deleting.with_untracked(Option::is_some) {
            form.deleting.set(None);
        }
    });
    let gone = Signal::derive(move || {
        let i = form.deleting.get()?;
        form.questions.with(|q| q.get(i).cloned())
    });
    let delete_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set(
            "name",
            gone.get().map(|q| label(lang, &q)).unwrap_or_default(),
        );
        t(lang, "fb-delete-title", Some(&a))
    });
    let delete_body = Signal::derive(move || {
        let q = gone.get();
        let n = q.as_ref().map_or(0, |q| q.answered);
        let key = match q {
            _ if n == 0 => "fb-delete-none",
            _ if form.feedback => "fd-delete-body",
            Some(q) if q.kind == "file" => "fb-delete-files",
            _ => "fb-delete-body",
        };
        let mut a = FluentArgs::new();
        a.set("count", n);
        t(ui.lang.get(), key, Some(&a))
    });
    let delete_now = Callback::new(move |_| {
        if let Some(i) = form.deleting.get_untracked() {
            form.chosen.set(None);
            change(&|qs| {
                if i < qs.len() {
                    qs.remove(i);
                }
            });
        }
        delete_open.set(false);
    });

    let menu_title = Signal::derive(move || {
        let lang = ui.lang.get();
        form.chosen
            .get()
            .and_then(|i| form.questions.with(|q| q.get(i).map(|q| label(lang, q))))
            .unwrap_or_default()
    });
    let place_label = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", form.chosen.get().map_or(0, |i| i + 1));
        t(ui.lang.get(), "fb-question", Some(&a))
    });
    let disabled = Signal::stored(!can_edit);
    let page = view! {
        <div class="fb-main">
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <h1 class="t-large-title fb-title">{tr(if form.feedback { "fd-questions-title" } else { "fb-title" })}</h1>
            <p class="t-body fb-workshop">{workshop}</p>
            {banner}
            {(!form.feedback).then(|| view! {
            <div class="qe-rule fb-none">
                <span class="qe-rule-text">
                    <span class="t-body qe-rule-label">{tr("fb-none")}</span>
                    <span class="t-caption qe-rule-caption">{tr("fb-none-caption")}</span>
                </span>
                <Switch on=form.no_questions label=tr("fb-none") disabled=disabled />
            </div>
            <p class="t-caption fb-fills">{tr("fb-fills")}</p>
            })}
            {move || {
                let n = form.questions.with(|q| q.iter().filter(|q| q.missing_language()).count());
                (n > 0 && !form.no_questions.get()).then(|| {
                    let mut a = FluentArgs::new();
                    a.set("count", n);
                    view! {
                        <p class="fb-languages t-label-regular" role="status">
                            <IconView icon=Icon::Alert size=18 />
                            <span>{t(ui.lang.get(), "fb-languages", Some(&a))}</span>
                        </p>
                    }
                })
            }}
            {list}
            {can_edit.then(|| view! {
                <div class="fb-add">
                    <Button label=tr("fb-add") kind=ButtonKind::Secondary on_click=Callback::new(move |_| {
                        form.no_questions.set(false);
                        edit(None);
                    }) />
                    <Button label=tr(if form.feedback { "fd-preview" } else { "fb-preview" }) kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                        form.chosen.set(None);
                        form.previewing.set(true);
                        if let Some(cb) = on_preview { cb.run(()) }
                    }) />
                </div>
            })}
        </div>
    };
    let delete_sheet = view! {
        <Sheet open=delete_open title=delete_title body=delete_body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| delete_open.set(false)) />
                <Button label=tr("fb-delete-question") kind=ButtonKind::Destructive on_click=delete_now />
            }.into_any()) />
    };
    if phone {
        return view! {
            <div class="fb fb-phone">
                {page}
                <Sheet open=form.menu_open title=menu_title form=true>
                    <div class="fb-menu">{actions}</div>
                </Sheet>
                {delete_sheet}
            </div>
        }
        .into_any();
    }
    // A click on empty space puts the actions away, as for every side panel.
    let close_on_empty = move |ev: leptos::ev::MouseEvent| {
        use wasm_bindgen::JsCast;
        let inside = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|el| {
                el.closest(".pq-row, .pq-slot, .fb-aside, .sheet")
                    .ok()
                    .flatten()
                    .is_some()
            });
        if !inside && crate::screens::shell::on_empty(&ev) {
            form.chosen.set(None);
        }
    };
    view! {
        <div class="fb" on:click=close_on_empty>
            {page}
            {move || form.chosen.get().is_some().then(|| view! {
                <aside class="fb-aside panel-closes">
                    <crate::screens::shell::PanelClose on_close=Callback::new(move |_| form.chosen.set(None)) />
                    <p class="t-label fb-aside-title">{place_label}</p>
                    {actions}
                </aside>
            })}
            {delete_sheet}
        </div>
    }
    .into_any()
}

/// Figma's Embedded Systems form, for the debug pages; `languages` leaves the last two in
/// English only (818:203).
#[cfg(debug_assertions)]
pub fn sample(form: &FormBuilder, state: &str) {
    use wameedh_supa::profile::{Choice, Words};
    use wameedh_supa::workshops::QuestionSettings;
    let w = |en: &str, fr: &str, ar: &str| Words {
        en: en.into(),
        fr: Some(fr.into()),
        ar: Some(ar.into()),
    };
    let c = |v: &str, words: Words| Choice {
        value: v.into(),
        for_answer: None,
        words,
    };
    let q = |kind: &str, label: Words, required: bool| FormQuestion {
        kind: kind.into(),
        label,
        required,
        ..Default::default()
    };
    let mut questions = vec![
        q(
            "paragraph",
            w(
                "Why do you want to join?",
                "Pourquoi veux-tu participer ?",
                "لماذا تريد الانضمام؟",
            ),
            true,
        ),
        FormQuestion {
            flag: Some(Flag {
                answer: "yes".into(),
            }),
            settings: QuestionSettings {
                choices: vec![
                    c("yes", w("Yes", "Oui", "نعم")),
                    c("no", w("No", "Non", "لا")),
                ],
                ..Default::default()
            },
            ..q(
                "choice",
                w(
                    "Have you programmed a microcontroller before?",
                    "As-tu déjà programmé un microcontrôleur ?",
                    "هل برمجت متحكمًا دقيقًا من قبل؟",
                ),
                true,
            )
        },
        FormQuestion {
            settings: QuestionSettings {
                choices: (1..=3)
                    .map(|n| {
                        c(
                            &format!("s{n}"),
                            w(
                                &format!("Session {n}"),
                                &format!("Séance {n}"),
                                &format!("الحصة {n}"),
                            ),
                        )
                    })
                    .collect(),
                ..Default::default()
            },
            ..q(
                "checkboxes",
                w(
                    "Which sessions can you attend?",
                    "À quelles séances peux-tu venir ?",
                    "ما الحصص التي يمكنك حضورها؟",
                ),
                true,
            )
        },
        FormQuestion {
            settings: QuestionSettings {
                formats: vec!["pdf".into(), "image".into()],
                size_mb: Some(10),
                files: Some(1),
                ..Default::default()
            },
            answered: 14,
            ..q(
                "file",
                w(
                    "Your CV or a project you made",
                    "Ton CV ou un projet que tu as réalisé",
                    "سيرتك الذاتية أو مشروع أنجزته",
                ),
                false,
            )
        },
    ];
    if let Some(which) = state.strip_prefix("preview") {
        if which == "all" {
            questions = crate::screens::apply_form::sample_all();
        } else {
            questions.truncate(2);
            questions[1].settings.choices = vec![
                c("never", w("Never", "Jamais", "أبدًا")),
                c("little", w("A little", "Un peu", "قليلًا")),
                c("yes", w("Yes", "Oui", "نعم")),
            ];
        }
        // "With a picture" (406:67443, 453:42234).
        if which == "pic" {
            questions.insert(
                1,
                FormQuestion {
                    settings: QuestionSettings {
                        picture: Some("3".into()),
                        caption: Some(w(
                            "The circuit for the next question",
                            "Le circuit pour la question suivante",
                            "الدارة الخاصة بالسؤال التالي",
                        )),
                        ..Default::default()
                    },
                    ..q("picture", Words::default(), false)
                },
            );
        }
        form.previewing.set(true);
    }
    if state == "languages" {
        for q in &mut questions[2..] {
            q.label.fr = None;
            q.label.ar = None;
        }
    }
    for (i, q) in questions.iter_mut().enumerate() {
        q.id = format!("q{i}");
    }
    form.questions.set(questions);
    match state {
        "none" => form.no_questions.set(true),
        "delete" => {
            form.chosen.set(Some(1));
            form.deleting.set(Some(3));
        }
        "notsaved" => {
            form.chosen.set(Some(1));
            form.failed.set(Some(ErrorCode::D500));
        }
        "menu" => {
            form.chosen.set(Some(1));
            form.menu_open.set(true);
        }
        _ => form.chosen.set(Some(1)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::profile::{Choice, Words};
    use wameedh_supa::workshops::QuestionSettings;

    #[test]
    fn a_file_question_says_its_limits() {
        let q = FormQuestion {
            kind: "file".into(),
            label: Words {
                en: "Your CV".into(),
                fr: Some("Ton CV".into()),
                ar: Some("سيرتك".into()),
            },
            settings: QuestionSettings {
                formats: vec!["pdf".into(), "image".into()],
                size_mb: Some(10),
                files: Some(1),
                ..Default::default()
            },
            ..Default::default()
        };
        let c = caption(Lang::En, &q).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(c, "File, optional, PDF or image, 10 MB, 1 file");
    }

    #[test]
    fn an_auto_flag_names_its_answer() {
        let q = FormQuestion {
            kind: "choice".into(),
            label: Words {
                en: "Programmed before?".into(),
                ..Default::default()
            },
            required: true,
            flag: Some(Flag {
                answer: "yes".into(),
            }),
            settings: QuestionSettings {
                choices: vec![Choice {
                    value: "yes".into(),
                    for_answer: None,
                    words: Words {
                        en: "Yes".into(),
                        ..Default::default()
                    },
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        let c = caption(Lang::En, &q).replace(['\u{2068}', '\u{2069}'], "");
        assert_eq!(c, "One choice, required, auto-flag “Yes”, English only");
    }

    #[test]
    fn an_english_only_question_reads_in_english_everywhere() {
        let q = FormQuestion {
            kind: "choice".into(),
            label: Words {
                en: "Programmed before?".into(),
                ..Default::default()
            },
            flag: Some(Flag {
                answer: "yes".into(),
            }),
            settings: QuestionSettings {
                choices: vec![Choice {
                    value: "yes".into(),
                    for_answer: None,
                    words: Words {
                        en: "Yes".into(),
                        ..Default::default()
                    },
                }],
                ..Default::default()
            },
            ..Default::default()
        };
        for lang in [Lang::Fr, Lang::Ar] {
            assert_eq!(label(lang, &q), "Programmed before?");
            assert!(caption(lang, &q).contains("Yes"));
        }
    }
}
