//! The application form as the applicant sees it: P1.21 Form preview (PC 453:40340, phone
//! 59:4183, with a picture 453:42234), and the questions P1.04 Apply will reuse. Every type
//! was drawn from the applicant's side on 17 Dec (823:1082): short answer, paragraph,
//! number, phone and email are fields; one choice, yes or no and a scale are P1.04's
//! segments (a scale's end words under its first and last number); checkboxes are P1.04's
//! ticks; a dropdown is a select box; date and time open the P1.16 sheet; a grid is one row
//! of segments per row; a picture shows with its caption; a file is "Choose a file" with
//! its limits. Each question shows in the reader's language, English when one is missing.
//! The preview sends nothing.

use fluent_bundle::FluentArgs;
use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::profile::Words;
use wameedh_supa::workshops::FormQuestion;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, IconButton, Select, SelectOption,
    TextArea, TextField,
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

/// One question, as the applicant answers it. The answers stay on screen.
#[component]
fn Question(q: FormQuestion) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let q = StoredValue::new(q);
    let lang = move || ui.lang.get();
    let label = Signal::derive(move || q.with_value(|q| heading(lang(), q)));
    let help = q
        .with_value(|q| q.help.clone())
        .map(|h| Signal::derive(move || words(lang(), &h)));
    let help_line = move || help.map(|h| view! { <p class="t-caption af-help">{h}</p> });
    let kind = q.with_value(|q| q.kind.clone());
    let text = RwSignal::new(String::new());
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
                    view! { <TextField label=label value=text helper=h kind=k inputmode=m /> }
                        .into_any()
                }
                (Some(k), Some(m), None) => {
                    view! { <TextField label=label value=text kind=k inputmode=m /> }.into_any()
                }
                (None, Some(m), Some(h)) => {
                    view! { <TextField label=label value=text helper=h inputmode=m /> }.into_any()
                }
                (None, Some(m), None) => {
                    view! { <TextField label=label value=text inputmode=m /> }.into_any()
                }
                (_, _, Some(h)) => {
                    view! { <TextField label=label value=text helper=h /> }.into_any()
                }
                _ => view! { <TextField label=label value=text /> }.into_any(),
            }
        }
        "paragraph" => match help {
            Some(h) => view! { <TextArea label=label value=text helper=h /> }.into_any(),
            None => view! { <TextArea label=label value=text /> }.into_any(),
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
                    <ChoiceGroup label=label options=options value=text />
                    {help_line}
                    {ends}
                </div>
            }
            .into_any()
        }
        "checkboxes" => {
            let boxes = move || {
                let l = lang();
                q.with_value(|q| {
                    q.settings
                        .choices
                        .iter()
                        .map(|c| {
                            let word = words(l, &c.words);
                            let on = RwSignal::new(false);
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
            view! { <div class="af-one"><Select label=label options=options value=text />{help_line}</div> }
                .into_any()
        }
        "choice_grid" | "checkbox_grid" => {
            let many = kind == "checkbox_grid";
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
                        .map(|r| {
                            let row = words(l, r);
                            let picked = RwSignal::new(Vec::<String>::new());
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
                </div>
            }
            .into_any()
        }
        "date" | "time" => {
            let open = RwSignal::new(false);
            let day = RwSignal::new(String::new());
            let time = RwSignal::new(String::new());
            let unused = RwSignal::new(String::new());
            let focus = RwSignal::new(if kind == "time" { "start" } else { "date" });
            let is_time = kind == "time";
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
                    <DateTimeSheet open=open day=day starts=time ends=unused
                        marked=Signal::stored(Vec::new()) focus=focus single=true />
                </div>
            }
            .into_any()
        }
        "picture" => {
            let caption = q.with_value(|q| q.settings.caption.clone());
            view! {
                <figure class="af-picture">
                    {caption.map(|c| view! {
                        <figcaption class="t-caption af-caption" dir="auto">{move || words(lang(), &c)}</figcaption>
                    })}
                </figure>
            }
            .into_any()
        }
        "file" => {
            let input = NodeRef::<html::Input>::new();
            let chosen = RwSignal::new(None::<String>);
            // P1.24: a file over the limit or of another type is refused before sending.
            let refused = RwSignal::new(None::<(String, String)>);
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
                if let Some(f) = file {
                    let mb = f.size() / 1_000_000.0;
                    let name = format!("{}, {:.1} MB", f.name(), mb);
                    let lang = lang();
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
                    match why {
                        Some(why) => {
                            if let Some(i) = input.get_untracked() {
                                i.set_value("");
                            }
                            chosen.set(None);
                            refused.set(Some((f.name(), why)));
                        }
                        None => {
                            refused.set(None);
                            chosen.set(Some(name));
                        }
                    }
                }
            };
            let limits = Signal::derive(move || q.with_value(|q| file_limits(lang(), q)));
            view! {
                <div class="af-file">
                    <span class="t-label af-label">{label}</span>
                    {help_line}
                    <input type="file" accept=accept hidden node_ref=input on:change=on_pick />
                    {move || match chosen.get() {
                        Some(name) => view! {
                            <div class="af-file-row">
                                <IconView icon=Icon::Check size=20 />
                                <span class="t-body af-file-name">{name}</span>
                                <Button label=Signal::derive(move || t(lang(), "af-remove", None)) kind=ButtonKind::Quiet
                                    on_click=Callback::new(move |_| {
                                        if let Some(i) = input.get_untracked() { i.set_value(""); }
                                        chosen.set(None);
                                    }) />
                            </div>
                        }.into_any(),
                        None => view! {
                            {move || refused.get().map(|(name, why)| view! {
                                <crate::controls::UploadRow name=name
                                    state=crate::controls::UploadState::Failed { caption: why, retry: false } />
                            })}
                            <div class="af-file-pick">
                                <Button label=Signal::derive(move || t(lang(), "af-choose", None)) kind=ButtonKind::Secondary
                                    on_click=Callback::new(move |_| {
                                        if let Some(i) = input.get_untracked() { i.click(); }
                                    }) />
                                <span class="t-caption af-help">{limits}</span>
                            </div>
                        }.into_any(),
                    }}
                </div>
            }
            .into_any()
        }
        _ => ().into_any(),
    }
}

/// The questions in order, as the applicant answers them.
#[component]
pub fn ApplyQuestions(#[prop(into)] questions: Signal<Vec<FormQuestion>>) -> impl IntoView {
    view! {
        <div class="af-questions">
            {move || questions.get().into_iter().map(|q| view! { <Question q=q /> }).collect_view()}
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
        t(ui.lang.get(), "af-title", Some(&a))
    });
    let note = view! {
        <p class="fb-languages t-label-regular" role="status">
            <IconView icon=Icon::Alert size=18 />
            <span>{tr("af-preview")}</span>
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
    use crate::controls::{UploadRow, UploadState, stopped, too_large, wrong_type};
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
