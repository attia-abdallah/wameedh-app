//! P0.13 Complete your profile (Figma 30:2578 phone, 30:2857 PC; partly done 30:2645,
//! username taken 30:2711, needed to apply 30:2791, scrolled to the end 30:3101, saving
//! 132:56513, not saved 132:56573, offline 132:56637, photo added 241:112146, photo
//! uploading 241:112219, photo too big 241:112296, photo wrong type 241:112378; each in
//! Frostlight, Arabic and French, and on PC). Vision 4 and 7.6, decisions of 11 Dec in
//! docs/decisions/2026-12-11-profile-and-settings.md.
//!
//! The questions are the admin's (`public.profile_questions`), drawn in their order:
//! photo, username, phone, then the rest by kind. Answers that lock show a small lock
//! after their label; once saved they turn read-only. Later keeps the account usable:
//! a workshop that needs an answer asks for it at Apply, with this same screen titled
//! "A few answers before you apply".
//!
//! Saving sends every answer that passes its format here; the database checks again,
//! says when a username or phone is taken (with two free usernames), and refuses a
//! change to a locked answer. The photo is checked here (5 MB, JPG or PNG), then sent
//! to the club Drive as soon as it is picked (Figma "uploading": the button turns busy,
//! the circle stays empty) and shown once Drive has it; the server checks it again.

use leptos::prelude::*;
use serde_json::{Map, Value, json};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, DateField, Select, SelectOption,
    TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::Sent;
use crate::screens::ticket_files::{FileNote, FileRows, Files, SendFile};
use fluent_bundle::FluentArgs;
use wameedh_core::Lang;
use wameedh_supa::profile::{Answer, ProfileRow, Question, QuestionKind, Saved};
use wameedh_supa::tasks::TaskFile;

/// Figma's sample answer to "What did you know about Wameedh before?".
pub const SAMPLE_KNEW: &str =
    "Saw the Roboko 2026 robot at the open day and a friend did the KiCad workshop.";

/// A stand-in picture for the debug "photo added" state (Figma uses a generated portrait).
pub const SAMPLE_PHOTO: &str = "data:image/svg+xml;utf8,<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 64'><rect width='64' height='64' fill='%236b5a4a'/><circle cx='32' cy='26' r='11' fill='%23d9b99b'/><rect x='14' y='42' width='36' height='30' rx='14' fill='%232c4a6e'/></svg>";

/// The largest photo (P5.14 sets the real limits later; F-413).
pub const PHOTO_LIMIT: f64 = 5.0 * 1024.0 * 1024.0;

/// One question on the screen, with its answer as typed.
#[derive(Clone)]
pub struct Field {
    pub q: Question,
    /// Text as typed; for yes/no `true` or `false`; for a dropdown the option's value; for
    /// several choices their values as JSON; for a file its id.
    pub value: RwSignal<String>,
    /// Saved and locked: shown read-only.
    pub locked: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    /// Whether the question is asked now (Group: only IGEE students whose level has
    /// groups). Kept up to date by [`link`]; shared by every copy of the field.
    pub shown: RwSignal<bool>,
    /// The answer that picks this question's options (Group follows Level).
    pub parent: Option<RwSignal<String>>,
    /// The file on its way, or the one sent, of a question that takes one.
    pub files: Option<Files>,
}

/// How the pages send, open and clear the files of their questions; from the context, so a
/// preview without a server draws them all the same.
#[derive(Clone, Copy)]
pub struct AnswerFiles {
    pub send: SendFile,
    /// The file's id, and what is told the code when it doesn't open.
    pub open: Callback<(String, Callback<String>)>,
    /// Sent and then taken off.
    pub tidy: Callback<Vec<String>>,
}

impl Field {
    pub fn new(q: Question, value: &str, locked: bool) -> Self {
        let mut value = value.to_string();
        let files = (q.kind == QuestionKind::File).then(Files::new);
        if let Some(files) = files {
            let had = serde_json::from_str::<TaskFile>(&value).ok();
            value = had.as_ref().map(|f| f.id.clone()).unwrap_or_default();
            if let Some(f) = had {
                let sent = Sent {
                    id: Some(f.id),
                    size: f.size,
                    ..Sent::default()
                };
                files.push(&f.name, sent);
            }
        }
        Self {
            q,
            value: RwSignal::new(value),
            locked: RwSignal::new(locked),
            error: RwSignal::new(None),
            shown: RwSignal::new(true),
            parent: None,
            files,
        }
    }

    /// Required, asked now, and without an answer.
    pub fn lacks(&self, photo: &Photo) -> bool {
        self.q.required
            && self.shown.get()
            && if self.q.kind == QuestionKind::Photo {
                !matches!(photo, Photo::Picked(_))
            } else {
                !has_answer(self)
            }
    }

    /// Its file isn't there yet, so nothing is saved for now.
    pub fn waits(&self) -> bool {
        self.files.is_some_and(|f| f.going() || f.failed())
    }
}

/// The answer as it is kept on the screen, for comparing with `shown_when`.
fn as_typed(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Ties the questions that depend on others (vision 6.1, abdallah 12 and 14 Dec): a
/// question with `shown_when` is asked only when those answers match, and one that
/// `follows` another offers only the options for that answer, and is hidden when there
/// are none (Level Other). Changing the followed answer clears this one.
pub fn link(fields: Vec<Field>) -> Vec<Field> {
    let by_key: Vec<(String, RwSignal<String>)> =
        fields.iter().map(|f| (f.q.key.clone(), f.value)).collect();
    let find = move |k: &str| by_key.iter().find(|(key, _)| key == k).map(|(_, v)| *v);
    fields
        .into_iter()
        .map(|mut f| {
            let conditions: Vec<(RwSignal<String>, String)> =
                f.q.shown_when
                    .iter()
                    .flatten()
                    .filter_map(|(k, v)| find(k).map(|s| (s, as_typed(v))))
                    .collect();
            let parent = f.q.follows.as_deref().and_then(&find);
            if conditions.is_empty() && parent.is_none() && f.q.follows.is_none() {
                return f;
            }
            let options = f.q.options.clone().unwrap_or_default();
            let follows = f.q.follows.is_some();
            let compute = move || {
                conditions.iter().all(|(s, want)| s.with(|v| v == want))
                    && (!follows
                        || parent.is_some_and(|p| {
                            p.with(|pv| {
                                options
                                    .iter()
                                    .any(|o| o.for_answer.as_deref() == Some(pv.as_str()))
                            })
                        }))
            };
            let shown = f.shown;
            shown.set(untrack(&compute));
            Effect::new(move |_| shown.set(compute()));
            if let Some(p) = parent {
                let value = f.value;
                Effect::new(move |prev: Option<String>| {
                    let now = p.get();
                    if prev.is_some_and(|was| was != now) {
                        value.set(String::new());
                    }
                    now
                });
            }
            f.parent = parent;
            f
        })
        .collect()
}

/// The required questions somebody hasn't answered, among those asked of them (as [`link`]
/// shows them): what keeps them from applying.
pub fn unanswered(questions: &[Question], answers: &[Answer], row: &ProfileRow) -> Vec<String> {
    let typed = |q: &Question| -> String {
        match q.kind {
            QuestionKind::Username => row.username.clone().unwrap_or_default(),
            QuestionKind::Phone => row.phone.clone().unwrap_or_default(),
            QuestionKind::Photo => row.photo.clone().unwrap_or_default(),
            _ => answers
                .iter()
                .find(|a| a.question == q.id && !a.value.is_null())
                .map(|a| as_typed(&a.value))
                .unwrap_or_default(),
        }
    };
    let said = |key: &str| questions.iter().find(|q| q.key == key).map(typed);
    questions
        .iter()
        .filter(|q| {
            let fits = q
                .shown_when
                .iter()
                .flatten()
                .all(|(k, want)| said(k).is_none_or(|v| v == as_typed(want)));
            let offered = q.follows.as_deref().is_none_or(|p| {
                let on = said(p);
                q.options
                    .iter()
                    .flatten()
                    .any(|o| o.for_answer.is_some() && o.for_answer == on)
            });
            q.required && fits && offered && typed(q).trim().is_empty()
        })
        .map(|q| q.key.clone())
        .collect()
}

/// What Apply asks for: the required questions, and those they depend on.
pub fn needed(fields: Vec<Field>) -> Vec<Field> {
    let mut keys: Vec<String> = Vec::new();
    for f in fields.iter().filter(|f| f.q.required) {
        keys.push(f.q.key.clone());
        keys.extend(f.q.follows.clone());
        keys.extend(f.q.shown_when.iter().flatten().map(|(k, _)| k.clone()));
    }
    fields
        .into_iter()
        .filter(|f| keys.contains(&f.q.key))
        .collect()
}

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub enum Photo {
    #[default]
    None,
    /// Picked: a local address of the picture, shown in the circle.
    Picked(String),
    Uploading,
    /// Name and size in MB (F-413).
    TooBig(String, u32),
    /// Name (F-415).
    WrongType(String),
    /// Name and code: the upload stopped (F-500) or Drive refused it (F-502).
    Failed(String, String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SaveState {
    #[default]
    Idle,
    Busy,
    /// D-500: the answers stay, the message says so.
    NotSaved,
}

/// What the screen is for: the profile after sign-up (P0.13), or the answers a workshop
/// needs before applying (Apply, P1).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Purpose {
    Profile,
    Apply(String),
}

fn has_answer(f: &Field) -> bool {
    f.value.with(|v| !v.trim().is_empty())
}

#[component]
pub fn CompleteProfile(
    fields: Vec<Field>,
    photo: RwSignal<Photo>,
    state: RwSignal<SaveState>,
    purpose: Purpose,
    #[prop(into)] offline: Signal<bool>,
    on_save: Callback<()>,
    /// Later, or Cancel when applying.
    on_later: Callback<()>,
    /// Sends a picked photo to Drive; without it (the debug screens) the photo is only
    /// shown.
    #[prop(optional)]
    on_photo: Option<Callback<web_sys::File>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let apply = match &purpose {
        Purpose::Apply(w) => Some(w.clone()),
        Purpose::Profile => None,
    };
    let fields = link(fields);
    let all = fields.clone();
    let total = Signal::derive(move || all.iter().filter(|f| f.shown.get()).count());
    let counted = fields.clone();
    let answered = Signal::derive(move || {
        counted
            .iter()
            .filter(|f| f.shown.get())
            .filter(|f| {
                if f.q.kind == QuestionKind::Photo {
                    matches!(photo.get(), Photo::Picked(_))
                } else {
                    has_answer(f)
                }
            })
            .count()
    });
    let progress = move || {
        let mut a = FluentArgs::new();
        a.set("done", answered.get());
        a.set("total", total.get());
        t(ui.lang.get(), "profile-progress", Some(&a))
    };
    let fill = move || {
        format!(
            "inline-size: {}%",
            match total.get() {
                0 => 0.0,
                n => answered.get() as f64 * 100.0 / n as f64,
            }
        )
    };
    let errors = fields.clone();
    let need_look = Signal::derive(move || {
        errors
            .iter()
            .filter(|f| f.error.with(Option::is_some))
            .count()
    });
    let busy = Signal::derive(move || state.get() == SaveState::Busy);
    let sending = fields.clone();
    let blocked = Signal::derive(move || offline.get() || sending.iter().any(Field::waits));

    let title = if apply.is_some() {
        tr("profile-apply-title")
    } else {
        tr("profile-title")
    };
    let sub = {
        let apply = apply.clone();
        Signal::derive(move || match &apply {
            Some(w) => {
                let mut a = FluentArgs::new();
                a.set("workshop", w.clone());
                t(ui.lang.get(), "profile-apply-sub", Some(&a))
            }
            None => t(ui.lang.get(), "profile-sub", None),
        })
    };
    let later = if apply.is_some() {
        tr("profile-cancel")
    } else {
        tr("profile-later")
    };
    let save_label = if apply.is_some() {
        tr("profile-apply-save")
    } else {
        tr("profile-save")
    };

    // The message above the progress: not saved, offline, or the photo's.
    let top_message = move || -> Option<(bool, String)> {
        let lang = ui.lang.get();
        if state.get() == SaveState::NotSaved {
            return Some((true, t(lang, "profile-not-saved", None)));
        }
        match photo.get() {
            Photo::TooBig(name, size) => {
                let mut a = FluentArgs::new();
                a.set("name", name);
                a.set("size", size);
                return Some((true, t(lang, "profile-photo-big", Some(&a))));
            }
            Photo::WrongType(name) => {
                let mut a = FluentArgs::new();
                a.set("name", name);
                return Some((true, t(lang, "profile-photo-type", Some(&a))));
            }
            Photo::Failed(name, code) => {
                let mut a = FluentArgs::new();
                a.set("name", name);
                a.set("code", code);
                return Some((true, t(lang, "profile-photo-failed", Some(&a))));
            }
            _ => {}
        }
        offline
            .get()
            .then(|| (false, t(lang, "profile-offline", None)))
    };

    let rows = fields
        .into_iter()
        .map(|f| {
            question_view(
                f,
                photo,
                on_photo,
                ui.lang,
                true,
                Signal::stored(String::new()),
            )
        })
        .collect_view();

    let save = move || {
        if !busy.get_untracked() && !blocked.get_untracked() {
            on_save.run(());
        }
    };

    view! {
        <div class="profile">
            <nav class="profile-nav">
                <a href="#" class="profile-later t-label"
                    on:click=move |ev| { ev.prevent_default(); on_later.run(()) }>{later}</a>
            </nav>
            <form class="profile-body" novalidate on:submit=move |ev| { ev.prevent_default(); save() }>
                <h1 class="profile-title t-large-title">{title}</h1>
                <p class="profile-sub t-body">{sub}</p>
                {move || top_message().map(|(error, text)| view! {
                    <p class="form-message t-label-regular" class:form-message-error=error
                        role=if error { "alert" } else { "status" }>
                        <IconView icon=if error { Icon::Alert } else { Icon::Offline } size=18 />
                        <span>{text}</span>
                    </p>
                })}
                <div class="profile-progress">
                    <span class="t-caption">{progress}</span>
                    <div class="profile-bar"><div style=fill></div></div>
                </div>
                <Show when=move || { need_look.get() > 0 }>
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{move || {
                            let mut a = FluentArgs::new();
                            a.set("n", need_look.get());
                            t(ui.lang.get(), "profile-needs-look", Some(&a))
                        }}</span>
                    </p>
                </Show>
                <div class="profile-fields">{rows}</div>
                <p class="profile-mistake t-body profile-mistake-phone">{tr("profile-mistake")}</p>
                <div class="profile-footer">
                    <span class="profile-later-pc">
                        <Button label=later kind=ButtonKind::Quiet on_click=on_later />
                    </span>
                    <Button label=save_label busy=busy disabled=blocked submit=true />
                </div>
                <p class="profile-mistake t-body profile-mistake-pc">{tr("profile-mistake")}</p>
            </form>
        </div>
    }
}

/// One question, drawn by its kind. P0.13 marks required ones with a star and shows a
/// saved locked answer with only its lock; Edit profile (P0.19) shows no stars and puts
/// `locked_note` under a locked answer.
pub(crate) fn question_view(
    f: Field,
    photo: RwSignal<Photo>,
    on_photo: Option<Callback<web_sys::File>>,
    lang: RwSignal<Lang>,
    stars: bool,
    locked_note: Signal<String>,
) -> AnyView {
    let q = f.q.clone();
    let required = q.required && stars;
    let label = {
        let words = q.label.clone();
        Signal::derive(move || {
            let l = words.get(lang.get().tag()).to_string();
            if required { format!("{l} *") } else { l }
        })
    };
    let hint = q
        .hint
        .clone()
        .map(|h| Signal::derive(move || h.get(lang.get().tag()).to_string()));
    let error: Signal<Option<String>> = f.error.into();
    let value = f.value;
    let locks = q.locks;
    // Typing again clears the answer's error.
    Effect::new(move |prev: Option<String>| {
        let now = value.get();
        if prev.is_some_and(|p| p != now) {
            f.error.set(None);
        }
        now
    });
    let wide = matches!(
        q.kind,
        QuestionKind::Photo
            | QuestionKind::LongText
            | QuestionKind::YesNo
            | QuestionKind::Choice
            | QuestionKind::MultiChoice
            | QuestionKind::File
    );
    let class = if wide {
        "profile-q profile-q-wide"
    } else {
        "profile-q"
    };
    let locked = f.locked;
    let shown = f.shown;
    let parent = f.parent;
    let inner = match q.kind {
        QuestionKind::Photo => view! {
            {photo_row(label, photo, on_photo, lang)}
            {wrong(error)}
        }
        .into_any(),
        QuestionKind::YesNo | QuestionKind::Choice => {
            let opts = q.options.clone();
            let kind = q.kind;
            let options = Signal::derive(move || {
                let l = lang.get();
                if kind == QuestionKind::YesNo {
                    vec![
                        ChoiceOption {
                            value: "true".into(),
                            label: t(l, "profile-yes", None),
                        },
                        ChoiceOption {
                            value: "false".into(),
                            label: t(l, "profile-no", None),
                        },
                    ]
                } else {
                    opts.iter()
                        .flatten()
                        .map(|o| ChoiceOption {
                            value: o.value.clone(),
                            label: o.words.get(l.tag()).to_string(),
                        })
                        .collect()
                }
            });
            (move || {
                view! {
                    <ChoiceGroup label=label options=options value=value error=error
                        locked=locked.get() locks=locks />
                }
            })
            .into_any()
        }
        QuestionKind::Dropdown => {
            let opts = q.options.clone().unwrap_or_default();
            let shown = opts.clone();
            let options = Signal::derive(move || {
                let l = lang.get();
                let pick = parent.map(|p| p.get());
                opts.iter()
                    .filter(|o| pick.is_none() || o.for_answer == pick)
                    .map(|o| SelectOption {
                        value: o.value.clone(),
                        label: o.words.get(l.tag()).to_string(),
                    })
                    .collect::<Vec<_>>()
            });
            let shown_value = Signal::derive(move || {
                let v = value.get();
                shown
                    .iter()
                    .find(|o| o.value == v)
                    .map(|o| o.words.get(lang.get().tag()).to_string())
                    .unwrap_or(v)
            });
            (move || if locked.get() {
                view! { <TextField label=label value=RwSignal::new(shown_value.get()) locked=locked_note locks=locks /> }.into_any()
            } else {
                view! { <Select label=label options=options value=value error=error locks=locks /> }.into_any()
            })
            .into_any()
        }
        QuestionKind::LongText => (move || {
            view! {
                <TextArea label=label value=value error=error locked=locked.get() locks=locks
                    helper=if locked.get() { locked_note } else { hint.unwrap_or_else(|| Signal::stored(String::new())) } />
            }
        })
        .into_any(),
        QuestionKind::MultiChoice => {
            let options = StoredValue::new(q.options.clone().unwrap_or_default());
            (move || {
                several(label, hint, options, value, error, locked, locked_note, locks, lang)
            })
                .into_any()
        }
        QuestionKind::File => match f.files {
            Some(files) => {
                file_answer(label, hint, files, value, f.error, locked, locked_note, locks, lang)
                    .into_any()
            }
            None => ().into_any(),
        },
        kind => {
            let helper = if kind == QuestionKind::Username {
                Some(Signal::derive(move || {
                    let name = value.get().trim().trim_start_matches('@').to_string();
                    if name.is_empty() {
                        return String::new();
                    }
                    let mut a = FluentArgs::new();
                    // The @ goes inside the isolated name, so Arabic keeps it in front.
                    a.set("name", format!("@{name}"));
                    t(lang.get(), "profile-username-hint", Some(&a))
                }))
            } else {
                hint
            };
            (move || {
                let helper = helper.unwrap_or_else(|| Signal::stored(String::new()));
                if locked.get() {
                    return view! { <TextField label=label value=value locked=locked_note locks=locks /> }.into_any();
                }
                match kind {
                    QuestionKind::Phone => view! {
                        <TextField label=label value=value helper=helper error=error locks=locks
                            kind="tel" inputmode="tel" autocomplete="tel" />
                    }.into_any(),
                    QuestionKind::Email => view! {
                        <TextField label=label value=value helper=helper error=error locks=locks
                            kind="email" inputmode="email" autocomplete="email" />
                    }.into_any(),
                    QuestionKind::Number => view! {
                        <TextField label=label value=value helper=helper error=error locks=locks inputmode="numeric" />
                    }.into_any(),
                    QuestionKind::Date => view! {
                        <DateField label=label value=value helper=helper error=error locks=locks required=required />
                    }.into_any(),
                    QuestionKind::Username => view! {
                        <TextField label=label value=value helper=helper error=error locks=locks autocomplete="username" />
                    }.into_any(),
                    _ => view! {
                        <TextField label=label value=value helper=helper error=error locks=locks />
                    }.into_any(),
                }
            })
            .into_any()
        }
    };
    view! {
        <div class=class style:display=move || if shown.get() { "" } else { "none" }>{inner}</div>
    }
    .into_any()
}

/// What is ticked, from the answer as it is kept on the screen.
fn ticked(value: &str) -> Vec<String> {
    serde_json::from_str(value).unwrap_or_default()
}

/// Several choices: a box for each, as in the application form (P1.05).
#[allow(clippy::too_many_arguments)]
fn several(
    label: Signal<String>,
    hint: Option<Signal<String>>,
    options: StoredValue<Vec<wameedh_supa::profile::Choice>>,
    value: RwSignal<String>,
    error: Signal<Option<String>>,
    locked: RwSignal<bool>,
    locked_note: Signal<String>,
    locks: bool,
    lang: RwSignal<Lang>,
) -> AnyView {
    if locked.get() {
        let said = Signal::derive(move || {
            let has = value.with(|v| ticked(v));
            let words: Vec<String> = options.with_value(|o| {
                o.iter()
                    .filter(|o| has.contains(&o.value))
                    .map(|o| o.words.get(lang.get().tag()).to_string())
                    .collect()
            });
            words.join(if lang.get() == Lang::Ar { "، " } else { ", " })
        });
        return view! { <TextField label=label value=RwSignal::new(said.get()) locked=locked_note locks=locks /> }.into_any();
    }
    let had = value.with_untracked(|v| ticked(v));
    let boxes: Vec<(String, RwSignal<bool>)> = options.with_value(|o| {
        o.iter()
            .map(|o| (o.value.clone(), RwSignal::new(had.contains(&o.value))))
            .collect()
    });
    let on = boxes.clone();
    Effect::new(move |_| {
        let now: Vec<&String> = on.iter().filter(|(_, c)| c.get()).map(|(v, _)| v).collect();
        let now = if now.is_empty() {
            String::new()
        } else {
            json!(now).to_string()
        };
        if value.with_untracked(|v| *v != now) {
            value.set(now);
        }
    });
    let rows = boxes
        .into_iter()
        .enumerate()
        .map(|(i, (_, checked))| {
            let word = Signal::derive(move || {
                options.with_value(|o| o[i].words.get(lang.get().tag()).to_string())
            });
            view! {
                <div class="af-pick">
                    <Checkbox checked=checked label=word />
                    <span class="t-body">{word}</span>
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="af-picks" role="group" aria-label=label>
            {asked(label, locks)}
            {hint.map(|h| view! { <p class="t-caption af-help">{h}</p> })}
            {rows}
            {wrong(error)}
        </div>
    }
    .into_any()
}

/// What is wrong with an answer, under it.
fn wrong(error: Signal<Option<String>>) -> impl IntoView {
    move || {
        error.get().map(
            |e| view! { <p class="field-note t-caption field-note-error" role="alert">{e}</p> },
        )
    }
}

/// A question's words over its answer, with the small lock of one that locks.
fn asked(label: Signal<String>, locks: bool) -> impl IntoView {
    view! {
        <span class="t-label field-label af-label">
            {label}
            {locks.then(|| view! { <IconView icon=Icon::LockOpen size=16 /> })}
        </span>
    }
}

/// A file, sent to the club's Drive as soon as it is picked; one at a time.
#[allow(clippy::too_many_arguments)]
fn file_answer(
    label: Signal<String>,
    hint: Option<Signal<String>>,
    files: Files,
    value: RwSignal<String>,
    error: RwSignal<Option<String>>,
    locked: RwSignal<bool>,
    locked_note: Signal<String>,
    locks: bool,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let acts = use_context::<AnswerFiles>();
    let tr = move |k: &'static str| Signal::derive(move || t(lang.get(), k, None));
    let first = move || files.list.with(|l| l.first().copied());
    let sent = move || first().and_then(|o| o.sent.with(|s| s.id.clone()));
    Effect::new(move |_| {
        let now = sent().unwrap_or_default();
        if value.with_untracked(|v| *v != now) {
            value.set(now);
        }
    });
    if let Some(a) = acts {
        Effect::new(move |_| {
            let ids = files.loose.get();
            if !ids.is_empty() {
                files.loose.set(Vec::new());
                a.tidy.run(ids);
            }
        });
    }
    let send: SendFile = acts.map_or_else(|| Callback::new(|_| ()), |a| a.send);
    let input = NodeRef::<leptos::html::Input>::new();
    let take = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        if let Some(f) = i.files().and_then(|l| l.get(0)) {
            files.only(f, send);
        }
        i.set_value("");
    };
    let open = move |id: String| {
        error.set(None);
        if let Some(a) = acts {
            let failed = Callback::new(move |code: String| {
                let mut x = FluentArgs::new();
                x.set("code", code);
                error.set(Some(t(
                    lang.get_untracked(),
                    "ct-file-not-opened",
                    Some(&x),
                )));
            });
            a.open.run((id, failed));
        }
    };
    let open_button = move || {
        sent().map(|id| {
            view! {
                <Button label=tr("fill-open-file") kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| open(id.clone())) />
            }
        })
    };
    let answer = move || {
        if locked.get() {
            let name = first().map(|o| o.name.get()).unwrap_or_default();
            view! {
                <TextField label=label value=RwSignal::new(name) locked=locked_note locks=locks />
                <div class="fill-file">{open_button}</div>
            }
            .into_any()
        } else {
            view! {
                {asked(label, locks)}
                {hint.map(|h| view! { <p class="t-caption af-help">{h}</p> })}
                <FileRows files=files />
                <FileNote files=files on_send=send />
                <div class="fill-file">
                    <Button label=Signal::derive(move || t(lang.get(), if first().is_some() { "fill-other-file" } else { "tkt-add-file" }, None))
                        kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| { if let Some(i) = input.get_untracked() { i.click() } }) />
                    {open_button}
                </div>
                <input type="file" hidden node_ref=input on:change=take />
            }
            .into_any()
        }
    };
    view! {
        <div class="af-picks" role="group" aria-label=label>
            {answer}
            {wrong(error.into())}
        </div>
    }
}

/// The photo: a 64 circle (the picture, or the Me icon on Surface), its label, and
/// "Add a photo" or "Change" (Figma 241:112056).
pub(crate) fn photo_row(
    label: Signal<String>,
    photo: RwSignal<Photo>,
    on_photo: Option<Callback<web_sys::File>>,
    lang: RwSignal<Lang>,
) -> impl IntoView {
    let input = NodeRef::<leptos::html::Input>::new();
    let picked = move || match photo.get() {
        Photo::Picked(url) => Some(url),
        _ => None,
    };
    let button = Signal::derive(move || {
        t(
            lang.get(),
            if picked().is_some() {
                "profile-photo-change"
            } else {
                "profile-photo-add"
            },
            None,
        )
    });
    let uploading = Signal::derive(move || photo.get() == Photo::Uploading);
    let on_pick = move |_| {
        let Some(el) = input.get_untracked() else {
            return;
        };
        let Some(file) = el.files().and_then(|l| l.get(0)) else {
            return;
        };
        el.set_value("");
        let name = file.name();
        let ok_type = matches!(file.type_().as_str(), "image/jpeg" | "image/png");
        if !ok_type {
            photo.set(Photo::WrongType(name));
        } else if file.size() > PHOTO_LIMIT {
            photo.set(Photo::TooBig(
                name,
                (file.size() / (1024.0 * 1024.0)).round() as u32,
            ));
        } else if let Some(send) = on_photo {
            photo.set(Photo::Uploading);
            send.run(file);
        } else {
            show_picked(photo, &file);
        }
    };
    view! {
        <div class="profile-photo">
            <span class="profile-photo-circle">
                {move || match picked() {
                    Some(url) => view! { <img src=url alt="" /> }.into_any(),
                    None => view! { <IconView icon=Icon::Me size=24 /> }.into_any(),
                }}
            </span>
            <div class="profile-photo-text">
                <span class="t-label">{label}</span>
                <input type="file" accept="image/jpeg,image/png" hidden node_ref=input on:change=on_pick />
                <Button label=button kind=ButtonKind::Secondary busy=uploading
                    on_click=Callback::new(move |_| { if let Some(el) = input.get_untracked() { el.click() } }) />
            </div>
        </div>
    }
}

/// Shows a picture from the device in the circle, letting go of the previous one.
pub fn show_picked(photo: RwSignal<Photo>, blob: &web_sys::Blob) {
    if let Ok(url) = web_sys::Url::create_object_url_with_blob(blob) {
        if let Photo::Picked(old) = photo.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&old);
        }
        photo.set(Photo::Picked(url));
    }
}

/// Shows a picture held in memory (the saved photo, read through the server).
pub fn show_bytes(photo: RwSignal<Photo>, bytes: &[u8], mime: &str) {
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(mime);
    if let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts) {
        show_picked(photo, &blob);
    }
}

/// Sends a picked photo to the club Drive and shows it once Drive has it (P0.13).
pub fn upload_photo(
    supa: wameedh_supa::Supa,
    session: wameedh_supa::auth::Session,
    photo: RwSignal<Photo>,
    file: web_sys::File,
) {
    leptos::task::spawn_local(async move {
        let name = file.name();
        let mime = file.type_();
        let bytes = match wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
            Ok(buf) => js_sys::Uint8Array::new(&buf).to_vec(),
            Err(_) => {
                photo.set(Photo::Failed(name, "F-500".into()));
                return;
            }
        };
        match supa
            .upload_profile_photo(&session, &name, &mime, bytes)
            .await
        {
            Ok(()) => show_picked(photo, &file),
            Err(code) => photo.set(Photo::Failed(name, code.as_str().into())),
        }
    });
}

/// Checks the formats here, marks the answers that need a look, and returns the
/// answers to send (keyed by question key), or none when there is nothing valid.
pub fn collect(lang: Lang, fields: &[Field]) -> Value {
    let mut out = Map::new();
    for f in fields {
        if f.locked.get_untracked() || f.q.kind == QuestionKind::Photo {
            continue;
        }
        if !f.shown.get_untracked() {
            // Not asked now (Group for someone not at IGEE): any old answer goes.
            out.insert(f.q.key.clone(), Value::Null);
            f.error.set(None);
            continue;
        }
        let raw = f.value.get_untracked();
        let text = raw.trim().to_string();
        let bad = match f.q.kind {
            QuestionKind::Username => {
                let u = text.trim_start_matches('@');
                (!u.is_empty() && !valid_username(u))
                    .then(|| t(lang, "profile-username-format", None))
            }
            _ => f.q.pattern.as_deref().and_then(|p| {
                let re = js_sys::RegExp::new(p, "");
                (!text.is_empty() && !re.test(&text)).then(|| {
                    f.q.hint
                        .as_ref()
                        .map(|h| h.get(lang.tag()).to_string())
                        .unwrap_or_else(|| t(lang, "profile-phone-format", None))
                })
            }),
        };
        f.error.set(bad.clone());
        if bad.is_some() {
            continue;
        }
        let v = match f.q.kind {
            QuestionKind::YesNo if text.is_empty() => Value::Null,
            QuestionKind::YesNo => json!(text == "true"),
            QuestionKind::Number => text.parse::<f64>().map(|n| json!(n)).unwrap_or(json!(text)),
            QuestionKind::LongText => json!(raw.trim_end()),
            QuestionKind::MultiChoice => json!(ticked(&text)),
            _ => json!(text),
        };
        out.insert(f.q.key.clone(), v);
    }
    Value::Object(out)
}

fn valid_username(u: &str) -> bool {
    (3..=30).contains(&u.chars().count())
        && u.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_')
}

/// Puts the database's answer on the screen. True when everything sent was saved.
pub fn apply_saved(lang: Lang, fields: &[Field], sent: &Value, saved: &Saved) -> bool {
    match saved {
        Saved::Ok => {
            // Saved answers that lock are now read-only.
            for f in fields {
                if f.q.locks && sent.get(&f.q.key).is_some_and(|v| !v.is_null()) && has_answer(f) {
                    f.locked.set(true);
                }
            }
            fields
                .iter()
                .all(|f| f.error.with_untracked(Option::is_none))
        }
        Saved::Taken { key, suggestions } => {
            let msg = match (key.as_str(), suggestions.as_slice()) {
                ("phone", _) | (_, []) => t(lang, "profile-taken-phone", None),
                (_, [a]) => {
                    let mut x = FluentArgs::new();
                    x.set("a", a.clone());
                    t(lang, "profile-taken-one", Some(&x))
                }
                (_, [a, b, ..]) => {
                    let mut x = FluentArgs::new();
                    x.set("a", a.clone());
                    x.set("b", b.clone());
                    t(lang, "profile-taken", Some(&x))
                }
            };
            mark(fields, key, msg);
            false
        }
        Saved::Invalid { key } => {
            let msg = fields
                .iter()
                .find(|f| &f.q.key == key)
                .and_then(|f| f.q.hint.as_ref().map(|h| h.get(lang.tag()).to_string()))
                .unwrap_or_else(|| {
                    t(
                        lang,
                        if key == "username" {
                            "profile-username-format"
                        } else {
                            "profile-phone-format"
                        },
                        None,
                    )
                });
            mark(fields, key, msg);
            false
        }
        // Another device saved a locked answer meanwhile: the screen reloads it.
        Saved::Locked => false,
    }
}

/// Marks the required answers still missing; false when there are none.
pub fn mark_missing(lang: Lang, fields: &[Field], photo: &Photo) -> bool {
    let left: Vec<&Field> = fields
        .iter()
        .filter(|f| untrack(|| f.lacks(photo)))
        .collect();
    for f in &left {
        f.error.set(Some(t(lang, "ap-required", None)));
    }
    !left.is_empty()
}

fn mark(fields: &[Field], key: &str, msg: String) {
    if let Some(f) = fields.iter().find(|f| f.q.key == key) {
        f.error.set(Some(msg));
    }
}

/// The questions, the answers and the profile's own part. Without a connection, as this
/// device last read them.
pub async fn read(
    supa: &wameedh_supa::Supa,
    session: &wameedh_supa::auth::Session,
) -> Option<(Vec<Question>, Vec<Answer>, ProfileRow)> {
    kept_unless(session, PROFILE_KEY, async {
        Some((
            supa.profile_questions(session).await.ok()?,
            supa.my_answers(session).await.ok()?,
            supa.my_profile_row(session).await.ok()?,
        ))
    })
    .await
}

/// The questions and the person's answers, ready for the screen; Edit profile opens offline
/// too (P0.19).
pub async fn load(
    supa: &wameedh_supa::Supa,
    session: &wameedh_supa::auth::Session,
    photo: RwSignal<Photo>,
) -> Option<Vec<Field>> {
    let (questions, answers, row) = read(supa, session).await?;
    if row.photo.is_some() {
        let (supa, session) = (supa.clone(), session.clone());
        leptos::task::spawn_local(async move {
            if let Ok(Some(bytes)) = supa.photo(&session, &session.user.id).await {
                show_bytes(photo, &bytes, "image/jpeg");
            }
        });
    }
    Some(
        questions
            .into_iter()
            .map(|q| {
                let a = answers.iter().find(|a| a.question == q.id);
                let value = match q.kind {
                    QuestionKind::Username => row.username.clone().unwrap_or_default(),
                    QuestionKind::Phone => row
                        .phone
                        .clone()
                        .map(|p| local_phone(&p))
                        .unwrap_or_default(),
                    _ => a
                        .map(|a| match &a.value {
                            Value::String(s) => s.clone(),
                            Value::Null => String::new(),
                            other => other.to_string(),
                        })
                        .unwrap_or_default(),
                };
                let locked = q.locks && a.is_some_and(|a| !a.unlocked);
                Field::new(q, &value, locked)
            })
            .collect(),
    )
}

/// Forgotten at log out (`Account::forget`).
pub const PROFILE_KEY: &str = "wameedh.profile";
pub const CONTACTS_KEY: &str = "wameedh.contacts";
pub const CLUB_KEY: &str = "wameedh.club-fields";

/// What was read, kept on this device; what it kept when nothing can be read and the device
/// has no connection.
pub async fn kept_unless<T: serde::Serialize + serde::de::DeserializeOwned>(
    session: &wameedh_supa::auth::Session,
    key: &str,
    read: impl Future<Output = Option<T>>,
) -> Option<T> {
    use crate::shared::kept::{keep, kept};
    let who = &session.user.id;
    match read.await {
        Some(got) => {
            keep(key, &(who, &got));
            Some(got)
        }
        None if !window().navigator().on_line() => kept::<(String, T)>(key)
            .filter(|((whose, _), _)| whose == who)
            .map(|((_, got), _)| got),
        None => None,
    }
}

/// +213550412793 → 0550 41 27 93, the way Algerians write it (Figma).
pub fn local_phone(p: &str) -> String {
    match p.strip_prefix("+213") {
        Some(rest) if rest.len() == 9 => {
            format!(
                "0{} {} {} {}",
                &rest[0..3],
                &rest[3..5],
                &rest[5..7],
                &rest[7..9]
            )
        }
        _ => p.to_string(),
    }
}

/// The default questions as seeded (for the debug addresses and the gallery).
pub fn sample_questions() -> Vec<Question> {
    serde_json::from_str(include_str!("sample_profile_questions.json"))
        .expect("sample questions parse")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_asks_only_what_is_required_and_asked() {
        let q = sample_questions();
        let a = |id: &str, v: Value| Answer {
            question: q.iter().find(|q| q.key == id).unwrap().id.clone(),
            value: v,
            unlocked: false,
        };
        let row = ProfileRow {
            username: Some("amina.bk".into()),
            phone: Some("+213550412793".into()),
            photo: None,
        };
        // Not from IGEE: no group. The photo is optional.
        let mut had = vec![
            a("student_id", json!("202431211504")),
            a("igee_student", json!(false)),
            a("level", json!("L3")),
            a("heard_from", json!("A friend")),
        ];
        assert_eq!(unanswered(&q, &had, &row), ["knew_wameedh"]);
        had.push(a("knew_wameedh", json!("A lot")));
        assert!(unanswered(&q, &had, &row).is_empty());
        had[1].value = json!(true);
        assert_eq!(unanswered(&q, &had, &row), ["group"]);
        let nobody = unanswered(&q, &[], &ProfileRow::default());
        assert!(nobody.contains(&"phone".to_string()) && !nobody.contains(&"photo".to_string()));
    }

    #[test]
    fn what_is_ticked_is_read_back() {
        assert_eq!(ticked(r#"["pcb","print"]"#), ["pcb", "print"]);
        assert!(ticked("").is_empty());
    }

    #[test]
    fn a_file_answered_before_is_there_again() {
        let q: Question = serde_json::from_value(json!({ "id": "q", "key": "cv", "kind": "file",
            "label": { "en": "Your CV" }, "required": false, "locks": false }))
        .unwrap();
        let had = r#"{"id":"f1","name":"cv.pdf","mime":"application/pdf","size":180000}"#;
        let f = Field::new(q.clone(), had, false);
        assert_eq!(f.value.get_untracked(), "f1");
        assert_eq!(f.files.unwrap().ids(), ["f1"]);
        assert!(!f.waits());
        assert_eq!(Field::new(q, "", false).value.get_untracked(), "");
    }

    #[test]
    fn phones_read_the_local_way() {
        assert_eq!(local_phone("+213550412793"), "0550 41 27 93");
        assert_eq!(local_phone("+33612345678"), "+33612345678");
    }

    #[test]
    fn usernames_follow_the_database_rule() {
        assert!(valid_username("amina.bk"));
        assert!(!valid_username("am"));
        assert!(!valid_username("amina bk"));
    }

    #[test]
    fn the_sample_questions_are_the_nine_defaults() {
        let q = sample_questions();
        assert_eq!(q.len(), 9);
        assert_eq!(q.iter().filter(|q| q.locks).count(), 4);
        let group = q.iter().find(|q| q.key == "group").unwrap();
        assert_eq!(group.follows.as_deref(), Some("level"));
        assert_eq!(
            group.options.as_ref().unwrap()[0].for_answer.as_deref(),
            Some("L1")
        );
    }
}
