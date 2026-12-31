//! P4.12 Feedback answers (647:99824 by workshop, 647:100002 by person, phone 654:4224,
//! 654:4383, 654:4450), a tab of Certificates: how many chose each answer, and what was
//! written, with who wrote it.

use std::collections::HashMap;

use leptos::prelude::*;
use serde_json::Value;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::feedback::{AllFeedback, Answered, Answerer, Asking};
use wameedh_supa::workshops::FormQuestion;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceGroup, ChoiceOption, IconButton, ListCard, ListRow, RowEnd,
    SearchField, SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::Icon;
use crate::pdf;
use crate::screens::applications::answer_words;
use crate::screens::applications::own as own_words;
use crate::screens::apply_form::is_empty;
use crate::screens::certificates_confirm::{with, with_n};
use crate::screens::contacts::offline_line;
use crate::screens::search::plain;
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::{Load, load_error};
use crate::shared::names::PersonName;

#[derive(Clone, Copy)]
pub struct AnswersLook {
    /// "workshop" or "person".
    pub by: RwSignal<String>,
    pub workshop: RwSignal<Option<String>>,
    pub person: RwSignal<Option<String>>,
    pub search: RwSignal<String>,
}

impl AnswersLook {
    pub fn new() -> Self {
        Self {
            by: RwSignal::new("workshop".into()),
            workshop: RwSignal::new(None),
            person: RwSignal::new(None),
            search: RwSignal::new(String::new()),
        }
    }

    pub fn clear(&self) {
        self.by.set("workshop".into());
        self.close();
        self.search.set(String::new());
    }

    /// Back to the list, on a phone.
    pub fn close(&self) {
        self.workshop.set(None);
        self.person.set(None);
    }
}

impl Default for AnswersLook {
    fn default() -> Self {
        Self::new()
    }
}

/// One of them, as it is exported: who, where, what was asked and answered.
#[derive(Debug, Clone, PartialEq)]
struct Row {
    id: String,
    workshop: String,
    person: String,
    sent: String,
    question: FormQuestion,
    answer: Option<Value>,
}

/// "Dec 2026".
fn month(lang: Lang, ym: &str) -> String {
    Day::parse(&format!("{ym}-01")).map_or_else(String::new, |d| d.short_month_year(lang))
}

fn month_of(lang: Lang, day: &str) -> String {
    month(lang, day.get(..7).unwrap_or_default())
}

fn answered(lang: Lang, w: &Asking) -> String {
    with(
        lang,
        "fa-answered",
        &[
            ("n", w.answers.len().to_string()),
            ("all", w.asked.len().max(w.answers.len()).to_string()),
        ],
    )
}

/// What can be counted instead of listed.
fn counted(q: &FormQuestion) -> bool {
    matches!(
        q.kind.as_str(),
        "scale" | "yes_no" | "choice" | "dropdown" | "checkboxes"
    )
}

/// The answers there are to pick, each value with its words; a scale from its highest. None
/// when it isn't a question to pick from.
pub fn picks(lang: Lang, q: &FormQuestion) -> Option<Vec<(String, String)>> {
    counted(q).then(|| match q.kind.as_str() {
        "scale" => {
            let from = q.settings.from.unwrap_or(1);
            let to = q.settings.to.unwrap_or(5).max(from);
            (from..=to)
                .rev()
                .map(|n| (n.to_string(), n.to_string()))
                .collect()
        }
        "yes_no" => ["yes", "no"]
            .map(|v| (v.to_string(), t(lang, &format!("fq-{v}"), None)))
            .to_vec(),
        _ => q
            .settings
            .choices
            .iter()
            .map(|c| (c.value.clone(), own_words(lang, &c.words)))
            .collect(),
    })
}

/// Each answer there was to pick, with how many did.
pub fn counts(lang: Lang, q: &FormQuestion, answers: &[Answered]) -> Vec<(String, usize)> {
    let mut n: HashMap<String, usize> = HashMap::new();
    let mut add = |v: &Value| {
        let v = match v {
            Value::String(s) => s.clone(),
            Value::Number(x) => x.to_string(),
            _ => return,
        };
        *n.entry(v).or_default() += 1;
    };
    for a in answers {
        match a.answers.get(&q.id) {
            Some(Value::Array(l)) => l.iter().for_each(&mut add),
            Some(v) if !is_empty(Some(v)) => add(v),
            _ => {}
        }
    }
    picks(lang, q)
        .unwrap_or_default()
        .into_iter()
        .map(|(v, w)| (w, n.get(&v).copied().unwrap_or(0)))
        .collect()
}

fn table(c: &Chosen, rows: &[&Row], files: &HashMap<String, String>) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let lang = c.lang;
    let columns: [Column<Row>; 5] = [
        ("fa-person", 130.0, Name, &|r| r.person.clone()),
        ("fa-workshop", 130.0, Plain, &|r| r.workshop.clone()),
        ("fa-question", 190.0, Plain, &|r| {
            own_words(lang, &r.question.label)
        }),
        ("fa-answer", 280.0, Plain, &|r| {
            answer_words(lang, &r.question, r.answer.as_ref(), files).unwrap_or_default()
        }),
        ("fa-sent", 80.0, Plain, &|r| {
            if c.pdf {
                Day::parse(&r.sent).map_or_else(String::new, |d| d.format(lang))
            } else {
                r.sent.clone()
            }
        }),
    ];
    list_table(
        c,
        "fa-export-title",
        String::new(),
        "fa-person",
        rows,
        &columns,
    )
}

const PARTS: [&str; 4] = ["fa-workshop", "fa-question", "fa-answer", "fa-sent"];

#[component]
pub fn FeedbackAnswers(
    #[prop(into)] state: Signal<Load<AllFeedback>>,
    look: AnswersLook,
    offline: Signal<bool>,
    loaded_at: Signal<Option<String>>,
    /// Certificates, Designs, Feedback; none for whoever has this alone.
    #[prop(into)]
    tabs: ViewFn,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let all = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(a) => a.clone(),
            _ => AllFeedback::default(),
        })
    });
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let any = Memo::new(move |_| all.with(|a| !a.workshops.is_empty()));
    let people = Memo::new(move |_| all.with(AllFeedback::answerers));
    let by_person = Memo::new(move |_| look.by.with(|b| b == "person"));
    // PC shows the first beside the list.
    let workshop = Memo::new(move |_| {
        let id = look.workshop.get();
        all.with(|a| {
            a.workshops
                .iter()
                .find(|w| Some(&w.id) == id.as_ref())
                .or_else(|| a.workshops.first().filter(|_| !phone))
                .cloned()
        })
    });
    let found = Memo::new(move |_| {
        let words = look.search.with(|s| plain(s));
        people.with(|l| {
            l.iter()
                .filter(|p| {
                    let name = plain(&p.name);
                    words.split_whitespace().all(|w| name.contains(w))
                })
                .cloned()
                .collect::<Vec<_>>()
        })
    });
    let person = Memo::new(move |_| {
        let id = look.person.get();
        people
            .with(|l| l.iter().find(|p| Some(&p.id) == id.as_ref()).cloned())
            .or_else(|| found.with(|l| l.first().filter(|_| !phone).cloned()))
    });

    let rows = Memo::new(move |_| {
        all.with(|a| {
            let mut rows = Vec::new();
            for w in &a.workshops {
                for x in &w.answers {
                    for q in &w.questions {
                        let v = x.answers.get(&q.id);
                        if !is_empty(v) {
                            rows.push(Row {
                                id: format!("{} {} {}", w.id, x.person, q.id),
                                workshop: w.name.clone(),
                                person: a.name(&x.person).to_string(),
                                sent: x.sent.clone(),
                                question: q.clone(),
                                answer: v.cloned(),
                            });
                        }
                    }
                }
            }
            rows
        })
    });
    let export = ExportForm::new("feedback", &PARTS);

    let ways = Signal::derive(move || {
        [("workshop", "fa-by-workshop"), ("person", "fa-by-person")]
            .map(|(v, k)| ChoiceOption {
                value: v.into(),
                label: t(ui.lang.get(), k, None),
            })
            .to_vec()
    });
    let switch = move || {
        view! {
            <div class="cd-no-label ca-tabs">
                <ChoiceGroup label=tr("fa-by") options=ways value=look.by />
            </div>
        }
    };
    let workshops = move || {
        let lang = ui.lang.get();
        let rows = all.with(|a| {
            a.workshops
                .iter()
                .map(|w| {
                    let id = StoredValue::new(w.id.clone());
                    let on = Signal::derive(move || {
                        !phone
                            && workshop.with(|o| {
                                o.as_ref().is_some_and(|o| id.with_value(|id| *id == o.id))
                            })
                    });
                    let line = [month(lang, &w.month), answered(lang, w)].to_vec().sentences();
                    view! {
                        <ListRow title=w.name.clone() caption=line strong=true selected=on end=RowEnd::Nothing
                            on_click=Callback::new(move |()| look.workshop.set(Some(id.get_value()))) />
                    }
                })
                .collect_view()
        });
        view! { <ListCard>{rows}</ListCard> }
    };
    let person_row = move |lang: Lang, p: Answerer| {
        let id = StoredValue::new(p.id.clone());
        let on = Signal::derive(move || {
            !phone && person.with(|o| o.as_ref().is_some_and(|o| id.with_value(|id| *id == o.id)))
        });
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("n", p.answered);
        a.set("month", month_of(lang, &p.last));
        view! {
            <ListRow title=p.name caption=t(lang, "fa-last", Some(&a)) strong=true selected=on end=RowEnd::Nothing
                on_click=Callback::new(move |()| look.person.set(Some(id.get_value()))) />
        }
    };
    let people_list = move || {
        let rows = move || {
            let lang = ui.lang.get();
            let l = found.get();
            if l.is_empty() {
                let key = if people.with(Vec::is_empty) {
                    "fa-nobody"
                } else {
                    "fd-no-match"
                };
                return view! { <p class="t-label-regular fbk-nobody">{t(lang, key, None)}</p> }
                    .into_any();
            }
            l.into_iter()
                .map(|p| person_row(lang, p))
                .collect_view()
                .into_any()
        };
        view! {
            <ListCard>
                <div class="fbk-search">
                    <SearchField hint=tr("fd-search") value=look.search clear_label=tr("search-clear") />
                </div>
                {rows}
            </ListCard>
        }
    };
    let list = move || {
        if by_person.get() {
            people_list().into_any()
        } else {
            workshops().into_any()
        }
    };

    let question = move |lang: Lang, a: &AllFeedback, w: &Asking, q: &FormQuestion| {
        let title = own_words(lang, &q.label);
        if counted(q) {
            let all = counts(lang, q, &w.answers);
            let most = all.iter().map(|x| x.1).max().unwrap_or(0).max(1);
            let rows = all
                .into_iter()
                .map(|(word, n)| {
                    let share = format!("--share: {}", n as f64 / most as f64);
                    view! {
                        <div class="fa-count">
                            <dt class="t-body" dir="auto">{word}</dt>
                            <dd><span class="fa-bar" style=share aria-hidden="true"></span><span class="t-label-regular">{n}</span></dd>
                        </div>
                    }
                })
                .collect_view();
            let class = if q.kind == "scale" {
                "fa-counts fa-scale"
            } else {
                "fa-counts"
            };
            return Some(
                view! {
                    <section class="fa-card fa-counted">
                        <h3 class="t-body-strong" dir="auto">{title}</h3>
                        <dl class=class>{rows}</dl>
                    </section>
                }
                .into_any(),
            );
        }
        let said: Vec<_> = w
            .answers
            .iter()
            .filter_map(|x| {
                let words = answer_words(lang, q, x.answers.get(&q.id), &a.files)?;
                let name = a.name(&x.person).to_string();
                Some(view! {
                    <div class="fa-said">
                        <p class="t-body" dir="auto">{words}</p>
                        <p class="t-label-regular fbk-line" dir="auto">{name}</p>
                    </div>
                })
            })
            .collect();
        let none = said.is_empty().then(|| {
            view! { <div class="fa-said"><p class="t-label-regular fbk-line">{t(lang, "fa-none-said", None)}</p></div> }
        });
        Some(
            view! {
                <section class="fa-card">
                    <h3 class="t-body-strong" dir="auto">{title}</h3>
                    {said}
                    {none}
                </section>
            }
            .into_any(),
        )
    };
    let one_workshop = move || {
        let w = workshop.get()?;
        let lang = ui.lang.get();
        let asked = t(
            lang,
            if w.everyone {
                "fa-asked-everyone"
            } else {
                "fa-asked-chosen"
            },
            None,
        );
        let line = [answered(lang, &w), asked].to_vec().sentences();
        let cards = (!w.answers.is_empty()).then(|| {
            all.with(|a| {
                w.questions
                    .iter()
                    .map(|q| question(lang, a, &w, q))
                    .collect_view()
            })
        });
        Some(
            view! {
                <div class="fa-head">
                    {if phone {
                        view! { <h1 class="t-large-title" dir="auto">{w.name.clone()}</h1> }.into_any()
                    } else {
                        view! { <h2 class="t-title" dir="auto">{w.name.clone()}</h2> }.into_any()
                    }}
                    <p class="t-label-regular">{line}</p>
                </div>
                {cards}
            }
            .into_any(),
        )
    };
    let one_person = move || {
        let p = person.get()?;
        let lang = ui.lang.get();
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("n", p.answered);
        args.set("month", month_of(lang, &p.first));
        let since = t(lang, "fa-since", Some(&args));
        let line = [since, with_n(lang, "fa-asked-times", p.asked)]
            .to_vec()
            .sentences();
        let cards = all.with(|a| {
            a.workshops
                .iter()
                .filter_map(|w| {
                    let x = w.answers.iter().find(|x| x.person == p.id)?;
                    let day =
                        Day::parse(&x.sent).map_or_else(String::new, |d| d.short_with_weekday(lang));
                    let said = w
                        .questions
                        .iter()
                        .filter_map(|q| {
                            let words = answer_words(lang, q, x.answers.get(&q.id), &a.files)?;
                            Some(view! {
                                <div class="fa-said">
                                    <p class="t-label-regular fbk-line" dir="auto">{own_words(lang, &q.label)}</p>
                                    <p class="t-body" dir="auto">{words}</p>
                                </div>
                            })
                        })
                        .collect_view();
                    Some(view! {
                        <section class="fa-card fa-of">
                            <div class="fa-top">
                                <h3 class="t-body-strong" dir="auto">{w.name.clone()}</h3>
                                <span class="t-label-regular">{day}</span>
                            </div>
                            {said}
                        </section>
                    })
                })
                .collect_view()
        });
        Some(
            view! {
                <div class="fa-head">
                    {if phone {
                        view! { <h1 class="t-large-title" dir="auto"><PersonName id=p.id.clone() name=p.name.clone() /></h1> }.into_any()
                    } else {
                        view! { <h2 class="t-title" dir="auto"><PersonName id=p.id.clone() name=p.name.clone() /></h2> }.into_any()
                    }}
                    <p class="t-label-regular">{line}</p>
                </div>
                {cards}
            }
            .into_any(),
        )
    };
    let one = move || {
        if by_person.get() {
            one_person()
        } else {
            one_workshop()
        }
    };

    let body = move || {
        let lang = ui.lang.get();
        if let Load::Error(code) = state.get() {
            return load_error(lang, "fa-error", code, on_retry);
        }
        if !ready.get() {
            return view! {
                <div class="fa-split" aria-busy="true">
                    <ListCard>{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
                    {(!phone).then(|| view! { <SkeletonCard /> })}
                </div>
            }
            .into_any();
        }
        if !any.get() {
            return view! {
                <StateBlock icon=Icon::Workshop title=tr("fa-none") body=tr("fa-none-body") />
            }
            .into_any();
        }
        if phone {
            return view! { {switch()}{list} }.into_any();
        }
        view! {
            <div class="fa-split">
                <div class="fa-left">{switch()}{list}</div>
                <div class="fa-one">{one}</div>
            </div>
        }
        .into_any()
    };
    let window = export_list(
        export,
        rows.into(),
        "fa-n-answers",
        move |lang, r: &Row| ExportRow {
            id: r.id.clone(),
            title: r.person.clone(),
            line: [r.workshop.clone(), own_words(lang, &r.question.label)]
                .to_vec()
                .sentences(),
        },
        move |c: &Chosen, l: &[&Row]| all.with_untracked(|a| table(c, l, &a.files)),
    );
    let no_rows = Memo::new(move |_| rows.with(Vec::is_empty));
    let export_button = move || {
        view! {
            <Button label=tr("cc-export") kind=if phone { ButtonKind::Secondary } else { ButtonKind::Quiet } disabled=no_rows
                on_click=Callback::new(move |()| export.start(String::new())) />
        }
    };
    let offline_note = move || {
        (offline.get() && ready.get()).then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    if phone {
        let opened = Memo::new(move |_| {
            look.workshop.with(Option::is_some) || look.person.with(Option::is_some)
        });
        return view! {
            <div class="ct apl ct-phone cc fa">
                <div class="auth-nav give-nav ct-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| {
                        if opened.get_untracked() { look.close() } else { on_back.run(()) }
                    }) />
                </div>
                {move || if opened.get() {
                    view! {
                        <div class="ct-page fa-one">
                            {offline_note}
                            {one}
                            <div class="ct-form-bar">{export_button()}</div>
                        </div>
                    }.into_any()
                } else {
                    view! {
                        <div class="ct-page ca-page">
                            <h1 class="t-large-title">{tr("we-part-feedback")}</h1>
                            {tabs.run()}
                            {offline_note}
                            {body}
                        </div>
                    }.into_any()
                }}
            </div>
            {window}
        }
        .into_any();
    }
    view! {
        <div class="ct apl cc ca fa pc-main">
            <section class="ca-main">
                <div class="cs-head">
                    <h1 class="t-large-title">{tr("we-part-feedback")}</h1>
                    <div class="ca-acts">{export_button()}</div>
                </div>
                {tabs.run()}
                {offline_note}
                {body}
            </section>
        </div>
        {window}
    }
    .into_any()
}

/// `#fdan-*`: Figma's four workshops.
#[cfg(debug_assertions)]
#[component]
pub fn Preview(state: String) -> impl IntoView {
    use serde_json::json;
    let q = |id: &str, kind: &str, en: &str, fr: &str, ar: &str| json!({ "id": id, "kind": kind, "label": { "en": en, "fr": fr, "ar": ar } });
    let how = q(
        "how",
        "scale",
        "How was it?",
        "C’était comment ?",
        "كيف كانت؟",
    );
    let change = q(
        "change",
        "paragraph",
        "What should we change?",
        "Que faut-il changer ?",
        "ماذا نغيّر؟",
    );
    let add = q(
        "add",
        "paragraph",
        "Anything to add?",
        "Quelque chose à ajouter ?",
        "شيء تضيفه؟",
    );
    let again = q(
        "again",
        "yes_no",
        "Would you come again?",
        "Tu reviendrais ?",
        "هل تأتي مجددًا؟",
    );
    let many = |from: usize, to: usize| (from..to).map(|i| format!("p{i}")).collect::<Vec<_>>();
    let first = [
        json!({ "person": "p0", "sent": "2026-12-13", "answers": { "how": "4", "change": "More time on the lab boards, less on slides. The STM32 session was the best." } }),
        json!({ "person": "p1", "sent": "2026-12-13", "answers": { "how": "5", "change": "The I2C part went too fast for people new to it. A small sheet to keep would help." } }),
        json!({ "person": "p2", "sent": "2026-12-12", "answers": { "how": "5", "change": "Keep the small groups." } }),
    ];
    let marks = [5, 5, 5, 5, 5, 5, 5, 4, 4, 4, 4, 4, 3, 3, 2];
    let rest = marks
        .iter()
        .enumerate()
        .map(|(i, m)| json!({ "person": format!("p{}", i + 3), "sent": "2026-12-12", "answers": { "how": m.to_string() } }));
    let all: AllFeedback = serde_json::from_value(json!({
        "people": (0..120).map(|i| (format!("p{i}"), match i {
            0 => "Amina Belkacem", 1 => "Sara Meziane", 2 => "Imane Cherif", 3 => "Karim Ait Ali", 4 => "Yacine Haddad", _ => "Lina Saadi",
        }.to_string())).collect::<HashMap<_, _>>(),
        "workshops": [
            { "id": "a", "name": "Embedded Systems", "everyone": true, "month": "2026-12", "questions": [how, change],
              "asked": many(0, 24), "answers": first.into_iter().chain(rest).collect::<Vec<_>>() },
            { "id": "b", "name": "Intro to PCB design", "everyone": false, "month": "2026-11", "questions": [how, again, add], "asked": many(0, 15),
              "answers": (0..11).map(|i| json!({ "person": format!("p{i}"), "sent": "2026-11-21", "answers": {
                  "how": "5", "again": if i == 7 { "no" } else { "yes" }, "add": if i == 0 { "The KiCad files on the drive were very useful." } else { "" } } })).collect::<Vec<_>>() },
            { "id": "c", "name": "Open day 2026", "everyone": true, "month": "2026-10", "questions": [how], "asked": many(0, 112),
              "answers": (0..40).map(|i| json!({ "person": format!("p{i}"), "sent": "2026-10-17", "answers": { "how": "4" } })).collect::<Vec<_>>() },
            { "id": "d", "name": "Python for robotics", "everyone": true, "month": "2026-10", "questions": [how], "asked": many(0, 20),
              "answers": (0..9).map(|i| json!({ "person": format!("p{i}"), "sent": "2026-10-03", "answers": { "how": "4" } })).collect::<Vec<_>>() }
        ]
    }))
    .unwrap();
    let look = AnswersLook::new();
    match state.as_str() {
        "person" => look.by.set("person".into()),
        "one" => look.workshop.set(Some("a".into())),
        "second" => look.workshop.set(Some("b".into())),
        "onep" => {
            look.by.set("person".into());
            look.person.set(Some("p0".into()));
        }
        "nomatch" => {
            look.by.set("person".into());
            look.search.set("Zohra".into());
        }
        _ => {}
    }
    let now = Signal::stored(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        "empty" => Load::Ready(AllFeedback::default()),
        _ => Load::Ready(all),
    });
    let offline = Signal::stored(state == "offline");
    let tabs = crate::screens::certificates_all::Tabs {
        view: RwSignal::new("feedback".to_string()),
        opens: Signal::stored([true; 3]),
    };
    let nothing = Callback::new(|_: ()| ());
    crate::screens::door::sample::framed("certificates", move |phone| {
        view! {
            <FeedbackAnswers state=now look=look offline=offline loaded_at=Signal::stored(Some("14:05".into()))
                tabs=move || tabs.row() on_retry=nothing on_back=nothing phone=phone />
        }
        .into_any()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_scale_counts_from_its_highest() {
        let q: FormQuestion = serde_json::from_value(
            json!({ "id": "q", "kind": "scale", "settings": { "from": 1, "to": 3 } }),
        )
        .unwrap();
        let a = |v: Value| Answered {
            answers: HashMap::from([("q".to_string(), v)]),
            ..Default::default()
        };
        let all = [a(json!("3")), a(json!("3")), a(json!(1)), a(json!(""))];
        assert_eq!(
            counts(Lang::En, &q, &all),
            [("3".into(), 2), ("2".into(), 0), ("1".into(), 1)]
        );
    }

    #[test]
    fn several_choices_each_count() {
        let q: FormQuestion = serde_json::from_value(json!({ "id": "q", "kind": "checkboxes",
            "settings": { "choices": [{ "value": "a", "en": "Labs" }, { "value": "b", "en": "Slides" }] } }))
        .unwrap();
        let all = [
            Answered {
                answers: HashMap::from([("q".to_string(), json!(["a", "b"]))]),
                ..Default::default()
            },
            Answered {
                answers: HashMap::from([("q".to_string(), json!(["a"]))]),
                ..Default::default()
            },
        ];
        let n: Vec<_> = counts(Lang::En, &q, &all)
            .into_iter()
            .map(|x| x.1)
            .collect();
        assert_eq!(n, [2, 1]);
    }
}
