//! P2.02 on PC, every applicant in one table with their answers side by side (84:2753), and
//! the conditions on any answer that narrow it; on a phone the same conditions are in a
//! sheet (84:3015).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::applications::{Applicant, Applications as All, Standing};
use wameedh_supa::workshops::FormQuestion;

use crate::app::Ui;
use crate::controls::SelectOption;
use crate::controls::menu::{MANY_SEP, split_many};
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceMenu, IconButton, Select, Sheet, TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::pdf;
use crate::screens::applications::{
    Acts, Decisions, Look, STANDINGS, answer_text, before_lines, flags, in_order, is_machine,
    machine_hint, message_button, over, own, standing_name,
};
use crate::screens::contacts::comma;
use crate::shared::export::{Chosen, ExportForm, ExportRow, export_list};

/// One condition: what it is about (`standing`, `level`, `name` or a question's id), how it
/// compares, and the answer; several answers are joined by [`MANY_SEP`].
#[derive(Clone, Copy, PartialEq)]
pub struct Condition {
    id: u32,
    pub field: RwSignal<String>,
    pub op: RwSignal<String>,
    pub value: RwSignal<String>,
}

impl Condition {
    pub fn new(id: u32, field: &str, op: &str, value: &str) -> Self {
        Self {
            id,
            field: RwSignal::new(field.into()),
            op: RwSignal::new(op.into()),
            value: RwSignal::new(value.into()),
        }
    }
    fn said(&self) -> Said {
        Said {
            field: self.field.get(),
            op: self.op.get(),
            value: self.value.get(),
        }
    }
}

/// A condition as it stands now.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub field: String,
    pub op: String,
    pub value: String,
}

pub fn said(conditions: RwSignal<Vec<Condition>>) -> Vec<Said> {
    conditions.with(|c| c.iter().map(Condition::said).collect())
}

/// How answers of one kind compare.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// One of the choices offered, or several.
    Choice,
    Number,
    /// Written by hand, and everything shown as words.
    Words,
}

fn kind_of(field: &str, questions: &[FormQuestion]) -> Kind {
    if matches!(field, "standing" | "level") {
        return Kind::Choice;
    }
    match questions
        .iter()
        .find(|q| q.id == field)
        .map(|q| q.kind.as_str())
    {
        Some("choice" | "checkboxes" | "dropdown" | "yes_no") => Kind::Choice,
        Some("number" | "scale") => Kind::Number,
        _ => Kind::Words,
    }
}

fn ops(kind: Kind) -> &'static [(&'static str, &'static str)] {
    match kind {
        Kind::Choice => &[
            ("is", "aud-op-is"),
            ("is_not", "aud-op-is-not"),
            ("one_of", "aud-op-one-of"),
        ],
        Kind::Number => &[
            ("is", "aud-op-is"),
            ("at_least", "aud-op-at-least"),
            ("at_most", "aud-op-at-most"),
        ],
        Kind::Words => &[("has", "apl-op-has")],
    }
}

/// Everything someone answered there, as kept.
fn answers(field: &str, p: &Applicant) -> Vec<String> {
    let one = |v: &serde_json::Value| match v {
        serde_json::Value::String(s) => Some(s.clone()),
        serde_json::Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    match field {
        "standing" => vec![p.status.key().to_string()],
        "level" => p.level.iter().cloned().collect(),
        _ => match p.answers.get(field) {
            Some(serde_json::Value::Array(a)) => a.iter().filter_map(one).collect(),
            Some(v) => one(v).into_iter().collect(),
            None => Vec::new(),
        },
    }
}

/// Whether someone meets every condition. One without an answer yet changes nothing.
pub fn meets(lang: Lang, questions: &[FormQuestion], all: &[Said], p: &Applicant) -> bool {
    all.iter().all(|c| {
        let value = c.value.trim();
        if value.is_empty() {
            return true;
        }
        match kind_of(&c.field, questions) {
            Kind::Choice => {
                let wanted = split_many(value);
                let has = answers(&c.field, p).iter().any(|a| wanted.contains(a));
                has != (c.op == "is_not")
            }
            Kind::Number => {
                let Ok(n) = value.replace(',', ".").parse::<f64>() else {
                    return true;
                };
                answers(&c.field, p)
                    .iter()
                    .filter_map(|a| a.replace(',', ".").parse::<f64>().ok())
                    .any(|a| match c.op.as_str() {
                        "at_least" => a >= n,
                        "at_most" => a <= n,
                        _ => a == n,
                    })
            }
            Kind::Words => {
                let words = if c.field == "name" {
                    Some(p.name.clone())
                } else {
                    questions
                        .iter()
                        .find(|q| q.id == c.field)
                        .and_then(|q| answer_text(lang, q, p))
                };
                words.is_some_and(|w| w.to_lowercase().contains(&value.to_lowercase()))
            }
        }
    })
}

/// "Embedded Systems. 14 of 61 match".
pub fn matching(lang: Lang, all: &All, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    a.set("all", all.people.len());
    format!(
        "\u{2068}{}\u{2069}. {}",
        all.name,
        t(lang, "apl-match", Some(&a))
    )
}

fn levels(all: &All) -> Vec<String> {
    let mut l: Vec<String> = all.people.iter().filter_map(|p| p.level.clone()).collect();
    l.sort();
    l.dedup();
    l
}

fn fields(lang: Lang, all: &All) -> Vec<SelectOption> {
    let option = |value: &str, label: String| SelectOption {
        value: value.into(),
        label,
    };
    let mut out = vec![option("standing", t(lang, "apl-standing", None))];
    if !levels(all).is_empty() {
        out.push(option("level", t(lang, "apl-level", None)));
    }
    out.extend(
        all.questions
            .iter()
            .map(|q| option(&q.id, own(lang, &q.label))),
    );
    out.push(option("name", t(lang, "apl-name", None)));
    out
}

fn choices(lang: Lang, all: &All, field: &str) -> Vec<SelectOption> {
    let option = |value: String, label: String| SelectOption { value, label };
    match field {
        "standing" => STANDINGS
            .into_iter()
            .map(|s| option(s.key().into(), standing_name(lang, s)))
            .collect(),
        "level" => levels(all)
            .into_iter()
            .map(|l| option(l.clone(), l))
            .collect(),
        _ => match all.questions.iter().find(|q| q.id == field) {
            Some(q) if q.kind == "yes_no" => ["yes", "no"]
                .map(|v| option(v.into(), t(lang, &format!("fq-{v}"), None)))
                .to_vec(),
            Some(q) => q
                .settings
                .choices
                .iter()
                .map(|c| option(c.value.clone(), own(lang, &c.words)))
                .collect(),
            None => Vec::new(),
        },
    }
}

/// The conditions, Add a condition, and Sort by.
#[component]
fn Conditions(all: Signal<All>, look: Look, phone: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let list = look.conditions;
    let remove = move |id: u32| Callback::new(move |_| list.update(|l| l.retain(|c| c.id != id)));
    let row = move |c: Condition| {
        let kind = Memo::new(move |_| all.with(|a| kind_of(&c.field.get(), &a.questions)));
        // Another question: its own comparisons, and no answer yet.
        Effect::new(move |was: Option<String>| {
            let now = c.field.get();
            if was.is_some_and(|w| w != now) {
                c.value.set(String::new());
                let first = if phone && kind.get_untracked() == Kind::Choice {
                    "one_of"
                } else {
                    ops(kind.get_untracked())[0].0
                };
                c.op.set(first.into());
            }
            now
        });
        // From several answers to one, the first stays.
        Effect::new(move |_| {
            if c.op.get() != "one_of"
                && let [first, _, ..] = c.value.with_untracked(|v| split_many(v)).as_slice()
            {
                c.value.set(first.clone());
            }
        });
        let whats = Signal::derive(move || all.with(|a| fields(ui.lang.get(), a)));
        let hows = Signal::derive(move || {
            ops(kind.get())
                .iter()
                .map(|(value, key)| SelectOption {
                    value: (*value).into(),
                    label: t(ui.lang.get(), key, None),
                })
                .collect::<Vec<_>>()
        });
        let options =
            Signal::derive(move || all.with(|a| choices(ui.lang.get(), a, &c.field.get())));
        let many = Memo::new(move |_| c.op.get() == "one_of");
        // "is Never", "is one of L1, L2": a phone has no room for how it compares.
        let spoken = Signal::derive(move || {
            let picked = c.value.with(|v| split_many(v));
            if !phone || picked.is_empty() {
                return None;
            }
            let lang = ui.lang.get();
            let words: Vec<_> = options
                .get()
                .into_iter()
                .filter(|o| picked.contains(&o.value))
                .map(|o| o.label)
                .collect();
            let key = if words.len() > 1 {
                "aud-op-one-of"
            } else {
                "aud-op-is"
            };
            let comma = if lang == Lang::Ar { "، " } else { ", " };
            Some(format!("{} {}", t(lang, key, None), words.join(comma)))
        });
        let answer = move || {
            match (kind.get(), many.get()) {
            (Kind::Choice, true) => view! {
                <Select label=tr("aud-answer") options=options value=c.value many=true shown=spoken />
            }
            .into_any(),
            (Kind::Choice, false) => view! {
                <Select label=tr("aud-answer") options=options value=c.value />
            }
            .into_any(),
            (Kind::Number, _) => view! {
                <TextField label=tr("aud-answer") value=c.value inputmode="decimal" />
            }
            .into_any(),
            (Kind::Words, _) => view! { <TextField label=tr("aud-answer") value=c.value /> }.into_any(),
        }
        };
        let lead = move || {
            let first = list.with(|l| l.first().is_some_and(|f| f.id == c.id));
            t(
                ui.lang.get(),
                if first { "apl-where" } else { "aud-and" },
                None,
            )
        };
        let close = view! {
            <IconButton icon=Icon::Close label=tr("aud-remove") on_click=remove(c.id) />
        };
        if phone {
            return view! {
                <div class="apl-cond apl-cond-phone">
                    <div class="apl-cond-what">
                        <Select label=tr("apl-question") options=whats value=c.field />
                        {close}
                    </div>
                    <Show when=move || kind.get() == Kind::Number>
                        <Select label=tr("aud-compare") options=hows value=c.op />
                    </Show>
                    {answer}
                </div>
            }
            .into_any();
        }
        view! {
            <div class="apl-cond">
                <span class="apl-lead t-body">{lead}</span>
                <Select label=tr("aud-about") options=whats value=c.field />
                <Select label=tr("aud-compare") options=hows value=c.op />
                <div class="apl-cond-answer">{answer}</div>
                {close}
            </div>
        }
        .into_any()
    };
    let add = Callback::new(move |()| {
        list.update(|l| {
            let id = l.iter().map(|c| c.id + 1).max().unwrap_or(0);
            // The first thing not asked about yet.
            let field = all.with_untracked(|a| {
                let taken: Vec<_> = l.iter().map(|c| c.field.get_untracked()).collect();
                fields(ui.lang.get_untracked(), a)
                    .into_iter()
                    .map(|f| f.value)
                    .filter(|f| f != "standing")
                    .find(|f| !taken.contains(f))
                    .unwrap_or_else(|| "standing".into())
            });
            let kind = all.with_untracked(|a| kind_of(&field, &a.questions));
            let op = if phone && kind == Kind::Choice {
                "one_of"
            } else {
                ops(kind)[0].0
            };
            l.push(Condition::new(id, &field, op, ""));
        })
    });
    let sorts = Signal::derive(move || {
        ["", "newest", "name"]
            .map(|s| SelectOption {
                value: s.into(),
                label: t(
                    ui.lang.get(),
                    &format!("apl-by-{}", if s.is_empty() { "oldest" } else { s }),
                    None,
                ),
            })
            .to_vec()
    });
    // The quick filters call the first order "oldest" once it was picked.
    let sort = RwSignal::new(String::new());
    Effect::new(move |_| {
        let s = look.sort.get();
        let s = if s == "oldest" { String::new() } else { s };
        if sort.get_untracked() != s {
            sort.set(s);
        }
    });
    Effect::new(move |was: Option<String>| {
        let s = sort.get();
        if was.is_some_and(|w| w != s) {
            look.sort.set(s.clone());
        }
        s
    });
    view! {
        <For each=move || list.get() key=|c| c.id children=row />
        <div class="apl-more" class:apl-more-phone=phone>
            <Button label=tr("apl-add-condition") kind=ButtonKind::Quiet on_click=add />
            <Select label=tr("apl-sort-by") options=sorts value=sort />
        </div>
    }
}

/// A phone's "Filter and sort"; closing it by its button shows what matches.
#[component]
pub fn FilterSheet(all: Signal<All>, look: Look, shown: Signal<usize>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let show = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", shown.get());
        a.set("all", all.with(|a| a.people.len()));
        t(ui.lang.get(), "apl-show", Some(&a))
    });
    let title = Signal::derive(move || t(ui.lang.get(), "apl-filter-sort", None));
    view! {
        <Sheet open=look.filter_open title=title form=true
            actions=Box::new(move || view! {
                <span class="ct-wide-action">
                    <Button label=show on_click=Callback::new(move |()| look.filter_open.set(false)) />
                </span>
            }.into_any())>
            <div class="ct-sheet apl-conds">
                <Conditions all=all look=look phone=true />
            </div>
        </Sheet>
    }
}

/// Each column's heading and how wide it is, in the order the cells come.
fn columns(lang: Lang, all: &All) -> Vec<(String, f64)> {
    let mut out = vec![(t(lang, "apl-name", None), 150.0)];
    if !levels(all).is_empty() {
        out.push((t(lang, "apl-level", None), 90.0));
    }
    out.extend(all.questions.iter().map(|q| {
        let star = if q.required { " *" } else { "" };
        let wide = match q.kind.as_str() {
            "paragraph" | "choice_grid" | "checkbox_grid" => 216.0,
            _ => 140.0,
        };
        (format!("{}{star}", own(lang, &q.label)), wide)
    }));
    if all
        .people
        .iter()
        .any(|p| !p.before.is_empty() || !p.past.is_empty())
    {
        out.push((t(lang, "apl-before", None), 150.0));
    }
    out.push((t(lang, "apl-applied-on", None), 110.0));
    out
}

fn applied_on(lang: Lang, p: &Applicant) -> String {
    let day = p.sent_at.split('T').next().unwrap_or_default();
    Day::parse(day)
        .map(|d| d.short_with_weekday(lang))
        .unwrap_or_default()
}

/// What each column says about someone, in [`columns`]' order.
fn cells(lang: Lang, all: &All, p: &Applicant) -> Vec<String> {
    let mut out = vec![p.name.clone()];
    if !levels(all).is_empty() {
        out.push(p.level.clone().unwrap_or_default());
    }
    out.extend(
        all.questions
            .iter()
            .map(|q| answer_text(lang, q, p).unwrap_or_default()),
    );
    if all
        .people
        .iter()
        .any(|p| !p.before.is_empty() || !p.past.is_empty())
    {
        out.push(before_lines(lang, p).join("\n"));
    }
    out.push(applied_on(lang, p));
    out
}

/// What can be ticked in the export; the name is always there.
const PARTS: [&str; 5] = [
    "of-status",
    "apl-level",
    "xp-answers",
    "apl-before",
    "apl-applied-on",
];

/// The applicants with what was ticked: [`columns`], and where each one stands.
fn table(c: &Chosen, all: &All, rows: &[&Applicant]) -> pdf::Table {
    let lang = c.lang;
    // Which part each of the columns belongs to, in their order.
    let mut parts = vec![None];
    if !levels(all).is_empty() {
        parts.push(Some("apl-level"));
    }
    parts.extend(all.questions.iter().map(|_| Some("xp-answers")));
    if all.people.iter().any(|p| !p.before.is_empty()) {
        parts.push(Some("apl-before"));
    }
    parts.push(Some("apl-applied-on"));
    let mut shown: Vec<bool> = parts.iter().map(|p| p.is_none_or(|p| c.has(p))).collect();
    shown.insert(1, c.has("of-status"));
    fn keep<T>(shown: &[bool], l: Vec<T>) -> Vec<T> {
        let l = l.into_iter().zip(shown);
        l.filter(|(_, on)| **on).map(|(x, _)| x).collect()
    }
    let mut heads = columns(lang, all);
    heads.insert(1, (t(lang, "of-status", None), 90.0));
    for (h, _) in &mut heads {
        *h = h.replace(['\u{2068}', '\u{2069}'], "");
    }
    let rows = rows.iter().map(|p| {
        let mut said = cells(lang, all, p);
        said.insert(1, standing_name(lang, p.status));
        if !c.pdf
            && let Some(at) = said.last_mut()
        {
            *at = p.sent_at.split('T').next().unwrap_or_default().into();
        }
        keep(&shown, said)
    });
    let mut looks = vec![pdf::Look::Plain; heads.len()];
    looks[0] = pdf::Look::Name;
    pdf::Table {
        title: t(lang, "apl-title", None),
        line: all.name.clone(),
        rows: rows.collect(),
        looks: keep(&shown, looks),
        heads: keep(&shown, heads),
        rtl: lang == Lang::Ar,
        ..Default::default()
    }
}

/// The other way to see the same people, as one word (design rules 9.3, abdallah 23 Dec).
#[component]
pub fn OtherView(look: Look) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let word = move || {
        let key = if look.table.get() {
            "apl-one-by-one"
        } else {
            "apl-table"
        };
        t(ui.lang.get(), key, None)
    };
    view! {
        <button type="button" class="view apl-view t-label"
            on:click=move |_| look.show_table(!look.table.get_untracked())>{word}</button>
    }
}

/// What is needed less often, behind one ⋯ on PC: Select several (`several` says when it can
/// be used; the table has its own ticks) and Export.
#[component]
pub fn Options(
    all: Signal<All>,
    look: Look,
    rows: Signal<Vec<Applicant>>,
    several: Signal<bool>,
    acts: Acts,
    offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(false);
    let choices = Signal::derive(move || {
        if rows.with(Vec::is_empty) {
            return Vec::new();
        }
        let choice = |v: &str, key: &str| (v.to_string(), t(ui.lang.get(), key, None));
        several
            .get()
            .then(|| choice("several", "apl-several"))
            .into_iter()
            .chain((all.with(|a| a.may_decide) && !offline.get()).then(|| {
                let mut a = FluentArgs::new();
                a.set("n", rows.with(Vec::len));
                ("email".to_string(), t(ui.lang.get(), "em-these", Some(&a)))
            }))
            .chain([choice("export", "xp-export")])
            .collect()
    });
    let any = Memo::new(move |_| !choices.with(Vec::is_empty));
    let form = ExportForm::new("applications", &PARTS);
    let choose = Callback::new(move |v: String| {
        if v == "several" {
            look.done.set(None);
            look.failed.set(None);
            look.several.set(Some(Vec::new()));
            return;
        }
        let lang = ui.lang.get_untracked();
        if v == "email" {
            let ids = rows.with_untracked(|r| r.iter().map(|p| p.id.clone()).collect());
            acts.on_email.run((ids, filtered_by(lang, look)));
            return;
        }
        form.start(String::new());
    });
    let row = |lang: Lang, p: &Applicant| ExportRow {
        id: p.id.clone(),
        title: p.name.clone(),
        line: match &p.level {
            Some(l) => format!("{}{}{l}", standing_name(lang, p.status), comma(lang)),
            None => standing_name(lang, p.status),
        },
    };
    let made = move |c: &Chosen, rows: &[&Applicant]| all.with_untracked(|a| table(c, a, rows));
    let title = Signal::derive(move || t(ui.lang.get(), "tt-options", None));
    view! {
        <Show when=move || any.get()>
            <span class="menu-anchor apl-more">
                <IconButton icon=Icon::More label=title on_click=Callback::new(move |_| open.update(|o| *o = !*o)) />
                <ChoiceMenu title=title value=RwSignal::new(String::new()) open=open
                    phone=Signal::stored(false) options=choices on_pick=choose />
            </span>
        </Show>
        {export_list(form, rows, "apl-count", row, made)}
    }
}

/// The conditions, the table, and what to do with the ones ticked.
#[component]
pub fn TableView(
    all: Signal<All>,
    rows: Signal<Vec<Applicant>>,
    look: Look,
    acts: Acts,
    offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let ticked = move || look.several.get().unwrap_or_default();
    let row = move |p: Applicant| {
        let lang = ui.lang.get();
        let id = StoredValue::new(p.id.clone());
        let is_on = move || {
            look.several.with(|s| {
                s.as_ref()
                    .is_some_and(|s| id.with_value(|id| s.contains(id)))
            })
        };
        let on = RwSignal::new(untrack(is_on));
        Effect::new(move |_| {
            let now = is_on();
            if on.get_untracked() != now {
                on.set(now);
            }
        });
        Effect::new(move |_| {
            let now = on.get();
            if now == untrack(is_on) {
                return;
            }
            look.done.set(None);
            look.failed.set(None);
            look.several.update(|s| {
                let mut ids = s.take().unwrap_or_default();
                ids.retain(|x| *x != id.get_value());
                if now {
                    ids.push(id.get_value());
                }
                *s = (!ids.is_empty()).then_some(ids);
            });
        });
        let (may, mut said) = all.with(|a| (a.may_decide, cells(lang, a, &p)));
        // The columns, after the name, whose answer reads like generated text.
        let machine: Vec<usize> = all.with(|a| {
            let first = usize::from(!levels(a).is_empty());
            let looks = a.questions.iter().enumerate();
            looks
                .filter(|(_, q)| is_machine(q, &p))
                .map(|(i, _)| first + i)
                .collect()
        });
        let rest = said.split_off(1);
        let last = rest.len().saturating_sub(1);
        view! {
            <div class="apl-tr" role="row" class:apl-tr-on=on>
                <span role="cell" class="apl-pick">
                    {may.then(|| view! { <Checkbox checked=on label=Signal::stored(p.name.clone()) disabled=offline /> })}
                </span>
                <span role="cell" class="apl-td-name">
                    <button type="button" class="apl-name t-body-strong" on:click=move |_| {
                        look.show_table(false);
                        look.standing.set(String::new());
                        look.level.set(String::new());
                        look.picked.set(Some(id.get_value()));
                    }>{p.name.clone()}</button>
                    {(p.status != Standing::Sent).then(|| view! {
                        <span class="t-caption apl-td-note">{standing_name(lang, p.status)}</span>
                    })}
                    {flags(lang, &p)}
                </span>
                {rest.into_iter().enumerate().map(|(i, c)| {
                    let long = c.chars().count() > 40;
                    let hint = machine.contains(&i).then(|| machine_hint(lang));
                    view! {
                        <span role="cell" class="apl-td" class:apl-td-last=i == last class:t-body=!long class:t-label-regular=long
                            dir="auto"><span class="apl-clamp">{c}</span>{hint}</span>
                    }
                }).collect_view()}
            </div>
        }
    };
    // As wide as the columns ask, more when there is room.
    let columns_ = Memo::new(move |_| all.with(|a| columns(ui.lang.get(), a)));
    let shape = move || {
        let c = columns_.get();
        let min: f64 = c.iter().map(|c| c.1 + 12.0).sum::<f64>() + 80.0;
        let tracks: Vec<_> = c
            .iter()
            .map(|(_, w)| format!("minmax({w}px, {w}fr)"))
            .collect();
        format!(
            "--apl-cols: 48px {}; min-inline-size: {min}px",
            tracks.join(" ")
        )
    };
    let table = move || {
        let lang = ui.lang.get();
        let list = rows.get();
        if list.is_empty() {
            return view! { <p class="apl-none t-body">{t(lang, "apl-none-match", None)}</p> }
                .into_any();
        }
        view! {
            <div class="apl-table-box">
                <div class="apl-table" role="table" aria-label=t(lang, "apl-title", None) style=shape>
                    <div class="apl-tr apl-th" role="row">
                        <span role="columnheader" aria-label=t(lang, "apl-pick", None)></span>
                        {columns_.get().into_iter().map(|(h, _)| view! {
                            <span role="columnheader" class="t-label">{h}</span>
                        }).collect_view()}
                    </div>
                    {list.into_iter().map(row).collect_view()}
                </div>
            </div>
        }
        .into_any()
    };
    let bar = move || {
        let ids = ticked();
        (!ids.is_empty()).then(|| {
            let lang = ui.lang.get();
            let mut a = FluentArgs::new();
            a.set("n", ids.len());
            view! {
                <div class="apl-picked">
                    <div class="apl-picked-row">
                        <span class="t-body-strong">{t(lang, "apl-selected", Some(&a))}</span>
                        <span class="apl-actions">
                            {all.with(|a| a.may_message).then(|| message_button(look, acts, offline))}
                            <Button label=t(lang, "em-title", None) kind=ButtonKind::Quiet disabled=offline
                                on_click=Callback::new(move |()| {
                                    acts.on_email.run((look.several.get_untracked().unwrap_or_default(), String::new()));
                                }) />
                            <Decisions ids=ids.clone() now=None look=look acts=acts offline=offline.get() />
                        </span>
                    </div>
                    {all.with(|a| over(lang, a, &ids))}
                </div>
            }
        })
    };
    view! {
        <div class="apl-conds apl-conds-box">
            <Conditions all=all look=look phone=false />
        </div>
        {table}
        {bar}
    }
}

/// "accepted, L3": what the list one by one is filtered by. The table's conditions are too
/// many to say in a line: its people are counted instead.
fn filtered_by(lang: Lang, look: Look) -> String {
    if look.table.get_untracked() {
        return String::new();
    }
    let standing = look.standing.get_untracked();
    let standing = STANDINGS
        .into_iter()
        .find(|s| s.key() == standing)
        .map(|s| standing_name(lang, s).to_lowercase());
    let level = Some(look.level.get_untracked()).filter(|l| !l.is_empty());
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    let said: Vec<String> = [standing, level].into_iter().flatten().collect();
    said.join(sep)
}

/// Who the table lists: everyone meeting the conditions, in the order chosen.
pub fn table_rows(lang: Lang, all: &All, conditions: &[Said], sort: &str) -> Vec<Applicant> {
    let kept = all
        .people
        .iter()
        .filter(|p| meets(lang, &all.questions, conditions, p))
        .cloned()
        .collect();
    in_order(kept, sort)
}

/// Joined as the menus keep several answers.
pub fn joined(values: &[&str]) -> String {
    values.join(MANY_SEP)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn said(field: &str, op: &str, value: &str) -> Said {
        Said {
            field: field.into(),
            op: op.into(),
            value: value.into(),
        }
    }

    #[test]
    fn conditions_on_any_answer() {
        let q = |id: &str, kind: &str| FormQuestion {
            id: id.into(),
            kind: kind.into(),
            ..Default::default()
        };
        let questions = [
            q("before", "choice"),
            q("days", "checkboxes"),
            q("year", "number"),
            q("why", "paragraph"),
        ];
        let mut p = Applicant {
            name: "Amina Belkacem".into(),
            level: Some("L3".into()),
            ..Default::default()
        };
        for (k, v) in [
            ("before", json!("never")),
            ("days", json!(["tue", "thu"])),
            ("year", json!(3)),
            ("why", json!("A weather station")),
        ] {
            p.answers.insert(k.into(), v);
        }
        let ok = |c: &[Said]| meets(Lang::En, &questions, c, &p);
        assert!(ok(&[]));
        assert!(ok(&[
            said("before", "is", "never"),
            said("level", "one_of", &joined(&["L1", "L3"]))
        ]));
        assert!(!ok(&[said("level", "one_of", &joined(&["L1", "L2"]))]));
        assert!(ok(&[said("days", "is", "thu")]));
        assert!(!ok(&[said("days", "is_not", "thu")]));
        assert!(ok(&[said("year", "at_least", "3")]));
        assert!(!ok(&[said("year", "at_least", "3,5")]));
        assert!(ok(&[said("why", "has", "WEATHER")]));
        assert!(ok(&[said("name", "has", "amina")]));
        assert!(ok(&[said("standing", "is", "sent")]));
        // Not answered yet, it narrows nothing.
        assert!(ok(&[said("before", "is", "")]));
        p.answers.clear();
        assert!(!meets(
            Lang::En,
            &questions,
            &[said("before", "is", "never")],
            &p
        ));
    }
}
