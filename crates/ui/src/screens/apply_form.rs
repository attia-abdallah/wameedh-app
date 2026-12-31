//! The application form as the applicant sees it: P1.21 Form preview (PC 453:40340, phone
//! 59:4183, with a picture 453:42234), and the questions P1.04 Apply will reuse. Every type
//! was drawn from the applicant's side on 17 Dec (823:1082): short answer, paragraph,
//! number, phone and email are fields; one choice, yes or no and a scale are P1.04's
//! segments (a scale's end words under its first and last number); checkboxes are P1.04's
//! ticks; a dropdown is a select box; date and time open the P1.16 sheet; a grid is one row
//! of segments per row; a picture shows with its caption; a file is "Choose a file" with
//! its limits. Each question shows in the reader's language, English when one is missing.
//! The preview sends nothing.

use std::collections::HashMap;
use std::rc::Rc;

use fluent_bundle::FluentArgs;
use leptos::html;
use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::profile::Words;
use wameedh_supa::workshops::FormQuestion;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, Select, SelectOption,
    TextArea, TextField, UploadRow, UploadState,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::form_builder::FormBuilder;
use crate::screens::sessions::{DateTimeSheet, PickBox};

/// The words in the reader's language, English when it's missing, isolated so they lay
/// out in their own direction: an English question in the Arabic app keeps its "?" at its end.
fn words(lang: Lang, w: &Words) -> String {
    format!("\u{2068}{}\u{2069}", w.get(lang.tag()))
}

/// "Why do you want to join? *": required questions carry the star, as in P1.04.
fn heading(lang: Lang, q: &FormQuestion) -> String {
    let w = words(lang, &q.label);
    if q.required { format!("{w} *") } else { w }
}

/// "PDF or image, up to 10 MB".
fn file_limits(lang: Lang, q: &FormQuestion) -> String {
    let mut a = FluentArgs::new();
    a.set("kinds", kinds(lang, q));
    a.set("n", q.settings.size_mb.unwrap_or(10));
    t(lang, "af-limits", Some(&a))
}

/// Whether a picked file is one of the question's formats (none set: anything).
fn accepts(formats: &[String], name: &str, mime: &str) -> bool {
    let ext = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    let ext = ext.as_str();
    formats.is_empty()
        || formats.iter().any(|f| match f.as_str() {
            "pdf" => mime == "application/pdf" || ext == "pdf",
            "image" => mime.starts_with("image/"),
            "doc" => matches!(ext, "doc" | "docx" | "odt"),
            "sheet" => matches!(ext, "xls" | "xlsx" | "ods" | "csv"),
            "slides" => matches!(ext, "ppt" | "pptx" | "odp"),
            "zip" => ext == "zip",
            "video" => mime.starts_with("video/"),
            "audio" => mime.starts_with("audio/"),
            _ => false,
        })
}

/// "PDF or image": the question's formats in words.
fn kinds(lang: Lang, q: &FormQuestion) -> String {
    let s = &q.settings;
    let names: Vec<String> = s
        .formats
        .iter()
        .map(|f| t(lang, &format!("fb-format-{f}"), None))
        .collect();
    match names.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => {
            let mut a = FluentArgs::new();
            a.set("a", rest.join(if lang == Lang::Ar { "، " } else { ", " }));
            a.set("b", last.clone());
            t(lang, "fb-or", Some(&a))
        }
    }
}

/// Whether an answer says nothing (as the database's `app.answer_empty`).
pub fn is_empty(v: Option<&Value>) -> bool {
    match v {
        Some(Value::String(s)) => s.trim().is_empty(),
        Some(Value::Array(a)) => a
            .iter()
            .all(|x| matches!(x, Value::Array(i) if i.is_empty())),
        Some(Value::Number(_) | Value::Bool(_)) => false,
        _ => true,
    }
}

/// A file to send to the club's Drive for a question. Its functions outlive the page: going
/// back while it uploads must not lose the file, or call into a page that's gone.
pub struct Upload {
    pub question: String,
    pub file: web_sys::File,
    /// Sent so far, 0 to 100.
    pub progress: Rc<dyn Fn(u8)>,
    /// Its id once Drive has it, or the error's code.
    pub done: Rc<dyn Fn(Result<String, String>)>,
}

/// P1.04: what the applicant answered, by question id, in the shapes the database keeps
/// (20261221120000_applications.sql). The preview has none: its answers only stay on screen.
#[derive(Clone, Copy)]
pub struct Answers {
    pub values: RwSignal<HashMap<String, Value>>,
    /// The questions marked "Required" after Send.
    pub missing: RwSignal<Vec<String>>,
    /// The file questions showing a refused or stopped file.
    pub refused: RwSignal<Vec<String>>,
    /// The names of the files already on the Drive, by id, to show them again.
    pub files: RwSignal<HashMap<String, String>>,
    pub uploading: RwSignal<u32>,
    /// Goes up each time the answers are cleared.
    pub round: RwSignal<u32>,
    pub upload: Callback<Upload>,
}

impl Answers {
    pub fn new(upload: Callback<Upload>) -> Self {
        Self {
            values: RwSignal::new(HashMap::new()),
            missing: RwSignal::new(Vec::new()),
            refused: RwSignal::new(Vec::new()),
            files: RwSignal::new(HashMap::new()),
            uploading: RwSignal::new(0),
            round: RwSignal::new(0),
            upload,
        }
    }
    pub fn clear(&self) {
        self.values.update(HashMap::clear);
        self.missing.update(Vec::clear);
        self.refused.update(Vec::clear);
        self.files.update(HashMap::clear);
        self.uploading.set(0);
        self.round.update(|r| *r += 1);
    }
    fn get(&self, id: &str) -> Option<Value> {
        self.values.with_untracked(|v| v.get(id).cloned())
    }
    fn put(&self, id: &str, v: Value) {
        if self.get(id).as_ref() == Some(&v) {
            return;
        }
        if !is_empty(Some(&v)) && self.missing.with_untracked(|m| m.iter().any(|x| x == id)) {
            self.missing.update(|m| m.retain(|x| x != id));
        }
        self.values.update(|m| {
            m.insert(id.to_string(), v);
        });
    }
    /// The required questions without an answer.
    pub fn unanswered(&self, questions: &[FormQuestion]) -> Vec<String> {
        self.values.with_untracked(|v| {
            questions
                .iter()
                .filter(|q| q.required && q.kind != "picture" && is_empty(v.get(&q.id)))
                .map(|q| q.id.clone())
                .collect()
        })
    }
}

/// One file of a file question.
#[derive(Debug, Clone, PartialEq)]
struct Picked {
    key: u32,
    /// "line-follower-report.pdf, 2.4 MB".
    name: String,
    id: Option<String>,
    state: UploadState,
}

/// One question, as the applicant answers it. The answers stay on screen, and go to the
/// application when there is one.
#[component]
fn Question(q: FormQuestion, #[prop(optional_no_strip)] answers: Option<Answers>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let id = StoredValue::new(q.id.clone());
    let saved = answers.and_then(|a| a.get(&q.id));
    let saved_text = saved
        .as_ref()
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string();
    let put = move |v: Value| {
        if let Some(a) = answers {
            id.with_value(|i| a.put(i, v));
        }
    };
    // Under a question Send found without an answer: a long one asks for a sentence or two.
    let empty = if q.kind == "paragraph" {
        "ap-write"
    } else {
        "ap-required"
    };
    let error = Signal::derive(move || {
        let a = answers?;
        id.with_value(|i| a.missing.with(|m| m.contains(i)))
            .then(|| t(ui.lang.get(), empty, None))
    });
    let error_line = move || {
        error
            .get()
            .map(|e| view! { <p class="field-note t-caption field-note-error">{e}</p> })
    };
    let q = StoredValue::new(q);
    let lang = move || ui.lang.get();
    let label = Signal::derive(move || q.with_value(|q| heading(lang(), q)));
    let help = q
        .with_value(|q| q.help.clone())
        .map(|h| Signal::derive(move || words(lang(), &h)));
    let help_line = move || help.map(|h| view! { <p class="t-caption af-help">{h}</p> });
    let kind = q.with_value(|q| q.kind.clone());
    let text = RwSignal::new(saved_text.clone());
    if matches!(
        kind.as_str(),
        "short"
            | "number"
            | "phone"
            | "email"
            | "paragraph"
            | "choice"
            | "yes_no"
            | "scale"
            | "dropdown"
    ) {
        Effect::new(move |_| put(json!(text.get())));
    }
    match kind.as_str() {
        "short" | "number" | "phone" | "email" => {
            let (kind, mode): (Option<&'static str>, Option<&'static str>) = match kind.as_str() {
                "number" => (None, Some("numeric")),
                "phone" => (Some("tel"), Some("tel")),
                "email" => (Some("email"), Some("email")),
                _ => (None, None),
            };
            match (kind, mode, help) {
                (Some(k), Some(m), Some(h)) => {
                    view! { <TextField label=label value=text error=error helper=h kind=k inputmode=m /> }
                        .into_any()
                }
                (Some(k), Some(m), None) => {
                    view! { <TextField label=label value=text error=error kind=k inputmode=m /> }.into_any()
                }
                (None, Some(m), Some(h)) => {
                    view! { <TextField label=label value=text error=error helper=h inputmode=m /> }.into_any()
                }
                (None, Some(m), None) => {
                    view! { <TextField label=label value=text error=error inputmode=m /> }.into_any()
                }
                (_, _, Some(h)) => {
                    view! { <TextField label=label value=text error=error helper=h /> }.into_any()
                }
                _ => view! { <TextField label=label value=text error=error /> }.into_any(),
            }
        }
        "paragraph" => match help {
            Some(h) => {
                view! { <TextArea label=label value=text error=error helper=h /> }.into_any()
            }
            None => view! { <TextArea label=label value=text error=error /> }.into_any(),
        },
        "choice" | "yes_no" | "scale" => {
            let options = Signal::derive(move || {
                let l = lang();
                q.with_value(|q| match q.kind.as_str() {
                    "yes_no" => vec![
                        ChoiceOption {
                            value: "yes".into(),
                            label: t(l, "fq-yes", None),
                        },
                        ChoiceOption {
                            value: "no".into(),
                            label: t(l, "fq-no", None),
                        },
                    ],
                    "scale" => {
                        let from = q.settings.from.unwrap_or(1);
                        let to = q.settings.to.unwrap_or(5).max(from);
                        (from..=to)
                            .map(|n| ChoiceOption {
                                value: n.to_string(),
                                label: n.to_string(),
                            })
                            .collect()
                    }
                    _ => q
                        .settings
                        .choices
                        .iter()
                        .map(|c| ChoiceOption {
                            value: c.value.clone(),
                            label: words(l, &c.words),
                        })
                        .collect(),
                })
            });
            // The scale's end words: under its first and last number.
            let ends = move || {
                q.with_value(|q| {
                    let s = &q.settings;
                    if q.kind != "scale" || (s.low.is_none() && s.high.is_none()) {
                        return None;
                    }
                    let l = lang();
                    let end = |n: Option<u32>, w: &Option<Words>| {
                        w.as_ref()
                            .map(|w| format!("{}: {}", n.unwrap_or_default(), words(l, w)))
                            .unwrap_or_default()
                    };
                    let low = end(s.from.or(Some(1)), &s.low);
                    let high = end(s.to.or(Some(5)), &s.high);
                    Some(view! {
                        <p class="t-caption af-ends"><span>{low}</span><span>{high}</span></p>
                    })
                })
            };
            view! {
                <div class="af-segments">
                    <ChoiceGroup label=label options=options value=text error=error />
                    {help_line}
                    {ends}
                </div>
            }
            .into_any()
        }
        "checkboxes" => {
            let ticked: Vec<(String, RwSignal<bool>)> = q.with_value(|q| {
                q.settings
                    .choices
                    .iter()
                    .map(|c| {
                        let on = saved
                            .as_ref()
                            .and_then(Value::as_array)
                            .is_some_and(|a| a.iter().any(|x| x.as_str() == Some(&c.value)));
                        (c.value.clone(), RwSignal::new(on))
                    })
                    .collect()
            });
            let ticked = StoredValue::new(ticked);
            Effect::new(move |_| {
                put(json!(ticked.with_value(|t| {
                    t.iter()
                        .filter(|(_, on)| on.get())
                        .map(|(v, _)| v.clone())
                        .collect::<Vec<_>>()
                })))
            });
            let boxes = move || {
                let l = lang();
                q.with_value(|q| {
                    q.settings
                        .choices
                        .iter()
                        .zip(ticked.get_value())
                        .map(|(c, (_, on))| {
                            let word = words(l, &c.words);
                            view! {
                                <div class="af-pick">
                                    <Checkbox checked=on label=Signal::stored(word.clone()) />
                                    <span class="t-body">{word}</span>
                                </div>
                            }
                        })
                        .collect_view()
                })
            };
            view! {
                <div class="af-picks" role="group" aria-label=label>
                    <span class="t-label af-label">{label}</span>
                    {help_line}
                    {boxes}
                    {error_line}
                </div>
            }
            .into_any()
        }
        "dropdown" => {
            let options = Signal::derive(move || {
                let l = lang();
                q.with_value(|q| {
                    q.settings
                        .choices
                        .iter()
                        .map(|c| SelectOption {
                            value: c.value.clone(),
                            label: words(l, &c.words),
                        })
                        .collect::<Vec<_>>()
                })
            });
            view! { <div class="af-one"><Select label=label options=options value=text error=error />{help_line}</div> }
                .into_any()
        }
        "choice_grid" | "checkbox_grid" => {
            let many = kind == "checkbox_grid";
            let picks: Vec<RwSignal<Vec<String>>> = q.with_value(|q| {
                (0..q.settings.rows.len())
                    .map(|i| {
                        let row = saved
                            .as_ref()
                            .and_then(|v| v.get(i))
                            .and_then(|r| serde_json::from_value(r.clone()).ok())
                            .unwrap_or_default();
                        RwSignal::new(row)
                    })
                    .collect()
            });
            let picks = StoredValue::new(picks);
            Effect::new(move |_| {
                put(json!(picks.with_value(|p| {
                    p.iter().map(|r| r.get()).collect::<Vec<_>>()
                })))
            });
            let rows = move || {
                let l = lang();
                q.with_value(|q| {
                    let columns: Vec<(String, String)> = q
                        .settings
                        .columns
                        .iter()
                        .enumerate()
                        .map(|(i, w)| (i.to_string(), words(l, w)))
                        .collect();
                    q.settings
                        .rows
                        .iter()
                        .zip(picks.get_value())
                        .map(|(r, picked)| {
                            let row = words(l, r);
                            let cells = columns
                                .iter()
                                .map(|(v, w)| {
                                    let v = v.clone();
                                    let v2 = v.clone();
                                    let on = move || picked.with(|p| p.contains(&v));
                                    view! {
                                        <button type="button" class="choice-option t-label"
                                            class:choice-chosen=on.clone()
                                            role=if many { "checkbox" } else { "radio" }
                                            aria-checked=move || if on() { "true" } else { "false" }
                                            on:click=move |_| picked.update(|p| {
                                                if let Some(i) = p.iter().position(|x| *x == v2) {
                                                    p.remove(i);
                                                } else {
                                                    if !many { p.clear(); }
                                                    p.push(v2.clone());
                                                }
                                            })>
                                            {w.clone()}
                                        </button>
                                    }
                                })
                                .collect_view();
                            view! {
                                <div class="af-grid-row">
                                    <span class="t-label af-grid-label" dir="auto">{row.clone()}</span>
                                    <div class="choice" role=if many { "group" } else { "radiogroup" } aria-label=row>
                                        {cells}
                                    </div>
                                </div>
                            }
                        })
                        .collect_view()
                })
            };
            view! {
                <div class="af-grid" role="group" aria-label=label>
                    <span class="t-label af-label">{label}</span>
                    {help_line}
                    {rows}
                    {error_line}
                </div>
            }
            .into_any()
        }
        "date" | "time" => {
            let open = RwSignal::new(false);
            let is_time = kind == "time";
            let first = |mine: bool| {
                if mine {
                    saved_text.clone()
                } else {
                    String::new()
                }
            };
            let day = RwSignal::new(first(!is_time));
            let time = RwSignal::new(first(is_time));
            Effect::new(move |_| put(json!(if is_time { time.get() } else { day.get() })));
            let unused = RwSignal::new(String::new());
            let focus = RwSignal::new(if kind == "time" { "start" } else { "date" });
            let shown = Signal::derive(move || {
                if is_time {
                    time.get()
                } else {
                    Day::parse(&day.get())
                        .map(|d| d.short_with_weekday(lang()))
                        .unwrap_or_default()
                }
            });
            view! {
                <div class="af-one">
                    <PickBox label=label shown=shown on_click=Callback::new(move |_| open.set(true)) />
                    {help_line}
                    {error_line}
                    <DateTimeSheet open=open day=day starts=time ends=unused
                        marked=Signal::stored(Vec::new()) focus=focus single=true />
                </div>
            }
            .into_any()
        }
        "picture" => {
            let (picture, caption) =
                q.with_value(|q| (q.settings.picture.clone(), q.settings.caption.clone()));
            // The caption says what it is; without one, the kind does.
            let bare = caption.is_none();
            let alt = Signal::derive(move || {
                if bare {
                    t(lang(), "fb-kind-picture", None)
                } else {
                    String::new()
                }
            });
            view! {
                <figure class="af-picture">
                    {picture.map(|p| view! {
                        <crate::screens::question_picture::QuestionPicture picture=p class="af-shown" alt=alt />
                    })}
                    {caption.map(|c| view! {
                        <figcaption class="t-caption af-caption" dir="auto">{move || words(lang(), &c)}</figcaption>
                    })}
                </figure>
            }
            .into_any()
        }
        "file" => {
            let input = NodeRef::<html::Input>::new();
            let most = q.with_value(|q| q.settings.files.unwrap_or(1).max(1)) as usize;
            // The files already on the Drive show again when the form is opened again.
            let names = answers.map(|a| a.files.get_untracked()).unwrap_or_default();
            let kept: Vec<Picked> = saved
                .as_ref()
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .enumerate()
                .map(|(i, f)| Picked {
                    key: i as u32,
                    name: names.get(f).cloned().unwrap_or_default(),
                    id: Some(f.to_string()),
                    state: UploadState::Saved,
                })
                .collect();
            let next = StoredValue::new(kept.len() as u32);
            let list = RwSignal::new(kept);
            Effect::new(move |_| {
                let l = list.get();
                put(json!(
                    l.iter().filter_map(|p| p.id.clone()).collect::<Vec<_>>()
                ));
                if let Some(a) = answers {
                    let bad = l
                        .iter()
                        .any(|p| matches!(p.state, UploadState::Failed { .. }));
                    id.with_value(|i| {
                        if a.refused.with_untracked(|r| r.contains(i)) != bad {
                            a.refused.update(|r| {
                                r.retain(|x| x != i);
                                if bad {
                                    r.push(i.clone());
                                }
                            });
                        }
                    });
                }
            });
            let set = move |key: u32, state: UploadState, file: Option<String>| {
                // Nothing when the page is gone.
                list.try_update(|l| {
                    if let Some(p) = l.iter_mut().find(|p| p.key == key) {
                        p.state = state;
                        p.id = file;
                    }
                })
                .is_some()
            };
            // Send it: with a real application only; the preview just shows it picked.
            let send = move |key: u32, name: String, file: web_sys::File| {
                let Some(a) = answers else {
                    set(key, UploadState::Saved, None);
                    return;
                };
                a.uploading.update(|n| *n += 1);
                let question = id.get_value();
                let from = a.round.get_untracked();
                a.upload.run(Upload {
                    question: question.clone(),
                    file,
                    progress: Rc::new(move |p| {
                        set(key, UploadState::Uploading(p), None);
                    }),
                    done: Rc::new(move |got: Result<String, String>| {
                        // Cleared meanwhile: sent, another workshop or another person.
                        if a.round.get_untracked() != from {
                            return;
                        }
                        a.uploading.update(|n| *n = n.saturating_sub(1));
                        match got {
                            Ok(file) => {
                                a.files.update(|f| {
                                    f.insert(file.clone(), name.clone());
                                });
                                if !set(key, UploadState::Saved, Some(file.clone())) {
                                    let mut ids = match a.get(&question) {
                                        Some(Value::Array(ids)) => ids,
                                        _ => Vec::new(),
                                    };
                                    ids.push(json!(file));
                                    a.put(&question, Value::Array(ids));
                                }
                            }
                            Err(code) => {
                                let l = ui.lang.get_untracked();
                                let caption = if code == "F-500" {
                                    crate::controls::stopped(l)
                                } else {
                                    let mut x = FluentArgs::new();
                                    x.set("code", code);
                                    t(l, "ap-file-failed", Some(&x))
                                };
                                set(
                                    key,
                                    UploadState::Failed {
                                        caption,
                                        retry: false,
                                    },
                                    None,
                                );
                            }
                        }
                    }),
                });
            };
            let accept = q.with_value(|q| {
                q.settings
                    .formats
                    .iter()
                    .map(|f| match f.as_str() {
                        "pdf" => ".pdf",
                        "image" => "image/*",
                        "doc" => ".doc,.docx,.odt",
                        "sheet" => ".xls,.xlsx,.ods,.csv",
                        "slides" => ".ppt,.pptx,.odp",
                        "zip" => ".zip",
                        "video" => "video/*",
                        "audio" => "audio/*",
                        _ => "",
                    })
                    .collect::<Vec<_>>()
                    .join(",")
            });
            let on_pick = move |_| {
                let file = input
                    .get_untracked()
                    .and_then(|i| i.files())
                    .and_then(|f| f.get(0));
                let Some(f) = file else { return };
                let mb = f.size() / 1_000_000.0;
                let lang = ui.lang.get_untracked();
                // P1.24: a file over the limit or of another type is refused before sending.
                let why = q.with_value(|q| {
                    let s = &q.settings;
                    let limit = s.size_mb.unwrap_or(10);
                    if !accepts(&s.formats, &f.name(), &f.type_()) {
                        Some(crate::controls::wrong_type(
                            lang,
                            &kinds(lang, q),
                            s.formats.iter().any(|f| f == "pdf"),
                        ))
                    } else if mb > f64::from(limit) {
                        Some(crate::controls::too_large(
                            lang,
                            limit,
                            Some("up-instead-link"),
                        ))
                    } else {
                        None
                    }
                });
                // Picking the same file again must count as a change.
                if let Some(i) = input.get_untracked() {
                    i.set_value("");
                }
                let key = next.get_value();
                next.set_value(key + 1);
                let name = if why.is_some() {
                    f.name()
                } else {
                    format!("{}, {:.1} MB", f.name(), mb.max(0.1))
                };
                let state = match &why {
                    Some(caption) => UploadState::Failed {
                        caption: caption.clone(),
                        retry: false,
                    },
                    None => UploadState::Uploading(0),
                };
                list.update(|l| {
                    // A new pick takes the place of a refused one.
                    l.retain(|p| !matches!(p.state, UploadState::Failed { .. }));
                    l.push(Picked {
                        key,
                        name: name.clone(),
                        id: None,
                        state,
                    });
                });
                if why.is_none() {
                    send(key, name, f);
                }
            };
            let limits = Signal::derive(move || q.with_value(|q| file_limits(lang(), q)));
            view! {
                <div class="af-file">
                    <span class="t-label af-label">{label}</span>
                    {help_line}
                    <input type="file" accept=accept hidden node_ref=input on:change=on_pick />
                    {move || list.get().into_iter().map(|p| {
                        let key = p.key;
                        view! {
                            <UploadRow name=p.name state=p.state
                                on_remove=Callback::new(move |_| list.update(|l| l.retain(|x| x.key != key))) />
                        }
                    }).collect_view()}
                    <Show when=move || list.with(|l| {
                        l.iter().filter(|p| !matches!(p.state, UploadState::Failed { .. })).count() < most
                    })>
                        <div class="af-file-pick">
                            <Button label=Signal::derive(move || t(lang(), "af-choose", None)) kind=ButtonKind::Secondary
                                on_click=Callback::new(move |_| {
                                    if let Some(i) = input.get_untracked() { i.click(); }
                                }) />
                            <span class="t-caption af-help">{limits}</span>
                        </div>
                    </Show>
                    {error_line}
                </div>
            }
            .into_any()
        }
        _ => ().into_any(),
    }
}

/// The questions in order, as the applicant answers them.
#[component]
pub fn ApplyQuestions(
    #[prop(into)] questions: Signal<Vec<FormQuestion>>,
    #[prop(optional)] answers: Option<Answers>,
) -> impl IntoView {
    view! {
        <div class="af-questions">
            {move || questions.get().into_iter().map(|q| view! { <Question q=q answers=answers /> }).collect_view()}
        </div>
    }
}

/// P1.21: the form as applicants see it, nothing sent; back to the builder.
#[component]
pub fn FormPreview(
    form: FormBuilder,
    #[prop(into)] workshop: Signal<String>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let back = Callback::new(move |_| form.previewing.set(false));
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("name", workshop.get());
        let key = if form.feedback {
            "ff-title"
        } else {
            "af-title"
        };
        t(ui.lang.get(), key, Some(&a))
    });
    let intro = move || {
        form.feedback.then(|| {
            let n = form.questions.with(Vec::len);
            let line = crate::screens::feedback_form::intro(ui.lang.get(), &workshop.get(), n);
            view! { <p class="t-body ff-intro">{line}</p> }
        })
    };
    let note = view! {
        <p class="fb-languages t-label-regular" role="status">
            <IconView icon=Icon::Alert size=18 />
            <span>{tr(if form.feedback { "fd-preview-note" } else { "af-preview" })}</span>
        </p>
    };
    let body = move || {
        if form.no_questions.get() {
            view! { <p class="t-body af-one-tap">{tr("fb-empty-body")}</p> }.into_any()
        } else {
            view! { <ApplyQuestions questions=form.questions /> }.into_any()
        }
    };
    let back_button = move || {
        view! {
            <Button label=tr("af-back") kind=ButtonKind::Secondary on_click=back />
        }
    };
    if phone {
        return view! {
            <div class="af af-phone">
                <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
                {note}
                <h1 class="t-large-title af-title">{title}</h1>
                {intro}
                {body}
                <div class="pq-bar af-bar">{back_button}</div>
            </div>
        }
        .into_any();
    }
    view! {
        <div class="af">
            {note}
            <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=back /></nav>
            <h1 class="t-large-title af-title">{title}</h1>
                {intro}
            {body}
            <div class="af-actions">{back_button}</div>
        </div>
    }
    .into_any()
}

/// Every type, as drawn in 823:1082, for `#wf-previewall`.
#[cfg(debug_assertions)]
pub fn sample_all() -> Vec<FormQuestion> {
    use wameedh_supa::profile::Choice;
    use wameedh_supa::workshops::QuestionSettings;
    let w = |en: &str| Words {
        en: en.into(),
        ..Default::default()
    };
    let q = |kind: &str, label: &str, required: bool| FormQuestion {
        kind: kind.into(),
        label: w(label),
        required,
        ..Default::default()
    };
    let choices = |list: &[&str]| QuestionSettings {
        choices: list
            .iter()
            .enumerate()
            .map(|(i, c)| Choice {
                value: format!("c{i}"),
                for_answer: None,
                words: w(c),
            })
            .collect(),
        ..Default::default()
    };
    vec![
        q("short", "Your name on the certificate", true),
        q("paragraph", "Why do you want to join?", true),
        q(
            "number",
            "How many years have you studied electronics?",
            false,
        ),
        FormQuestion {
            settings: choices(&["Never", "A little", "Yes"]),
            ..q(
                "choice",
                "Have you programmed a microcontroller before?",
                true,
            )
        },
        FormQuestion {
            settings: choices(&["Session 1", "Session 2", "Session 3"]),
            ..q("checkboxes", "Which sessions can you attend?", true)
        },
        FormQuestion {
            settings: choices(&["L1", "L2", "L3", "M1", "M2"]),
            ..q("dropdown", "Your level", true)
        },
        q("yes_no", "Do you have your own laptop?", false),
        FormQuestion {
            settings: QuestionSettings {
                from: Some(1),
                to: Some(5),
                low: Some(w("Not at all")),
                high: Some(w("Very sure")),
                ..Default::default()
            },
            ..q("scale", "How sure are you about C?", true)
        },
        FormQuestion {
            settings: QuestionSettings {
                rows: vec![w("Session 1"), w("Session 2"), w("Session 3")],
                columns: vec![w("Morning"), w("Afternoon")],
                ..Default::default()
            },
            ..q("choice_grid", "When can you come to each session?", true)
        },
        q("date", "Which day suits you for a make-up session?", false),
        q("time", "What time can you arrive?", false),
        FormQuestion {
            settings: QuestionSettings {
                picture: Some("3".into()),
                caption: Some(w("The circuit for the next question")),
                ..Default::default()
            },
            ..q("picture", "", false)
        },
        FormQuestion {
            settings: QuestionSettings {
                formats: vec!["pdf".into(), "image".into()],
                size_mb: Some(10),
                files: Some(1),
                ..Default::default()
            },
            ..q("file", "Your CV or a project you made", false)
        },
    ]
}

/// Debug page: `#up-all`, P1.24's five rows as Figma draws them (453:47038, 59:4444).
#[cfg(debug_assertions)]
#[component]
pub fn UploadStatesPreview() -> impl IntoView {
    use crate::controls::{stopped, too_large, wrong_type};
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = move || ui.lang.get();
    let rows = move || {
        let lang = lang();
        view! {
            <UploadRow name="line-follower-report.pdf, 2.4 MB" state=UploadState::Uploading(62) />
            <UploadRow name="line-follower-report.pdf, 2.4 MB" state=UploadState::Saved
                on_remove=Callback::new(|_| ()) />
            <UploadRow name="robot-video.mp4, 84 MB"
                state=UploadState::Failed { caption: too_large(lang, 10, Some("up-instead-link")), retry: false } />
            <UploadRow name="report.docx"
                state=UploadState::Failed {
                    caption: wrong_type(lang, &t(lang, "fb-or", Some(&{
                        let mut a = FluentArgs::new();
                        a.set("a", t(lang, "fb-format-pdf", None));
                        a.set("b", t(lang, "fb-format-image", None));
                        a
                    })), true),
                    retry: false,
                } />
            <UploadRow name="line-follower-report.pdf"
                state=UploadState::Failed { caption: stopped(lang), retry: true }
                on_retry=Callback::new(|_| ()) />
        }
    };
    let page = move |phone: bool| {
        view! {
            <div class="af up-page" class:af-phone=phone>
                {phone.then(|| view! {
                    <nav class="auth-nav give-nav">
                        <crate::controls::IconButton icon=Icon::Back
                            label=Signal::derive(move || t(lang(), "go-back", None)) />
                    </nav>
                })}
                <h1 class="t-large-title af-title">{move || t(lang(), "up-title", None)}</h1>
                <div class="up-rows">{rows}</div>
            </div>
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || page(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("workshop-management")>
                {page(false)}
            </PcShell>
        </Show>
    }
}
