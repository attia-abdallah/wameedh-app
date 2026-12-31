//! P2.02 Applications, P2.03 An applicant, P2.04 Accept, waiting list, decline (Figma
//! 78:320 phone, 78:508 PC; 78:736; 78:874, 85:2929, 85:2966). PC: the list with the
//! applicant beside it; phone: the list, and the applicant as a page. Nobody hears of a
//! decision before the results are sent (P2.19), and the notes here say so.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::Value;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::applications::{Applicant, Applications as All, FreeAt, Past, Standing};
use wameedh_supa::profile::Words;
use wameedh_supa::workshops::FormQuestion;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, Sheet, SkeletonCard, SkeletonRow,
    StateBlock, Switch, TextArea,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::application_add::{AddForm, AddSheet, Added};
use crate::screens::application_status::moment;
use crate::screens::applications_table::{
    Condition, FilterSheet, Options, OtherView, TableView, matching, meets, said, table_rows,
};
use crate::screens::people::Filter;
use crate::screens::shell::{Inspector, PanelClose, on_empty};
use crate::shared::load::{Load, load_error};
use crate::shared::names::PersonName;

pub type ApplicationsState = Load<All>;

/// One decision, for one person or several.
#[derive(Clone, Debug, PartialEq)]
pub struct Decide {
    /// The applications' ids.
    pub who: Vec<String>,
    pub to: Standing,
    /// For the log, never shown to the applicant.
    pub note: String,
    /// What a declined person sees; empty without one.
    pub message: String,
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub on_decide: Callback<Decide>,
    /// The application, and the reader's own note.
    pub on_note: Callback<(String, String)>,
    /// Saves a file sent with an application.
    pub on_file: Callback<String>,
    pub on_add: Callback<Added>,
    pub on_retry: Callback<()>,
    /// Write to these applications, and what the list was filtered by (P2.18).
    pub on_email: Callback<(Vec<String>, String)>,
    /// A message into the Inbox of these applications' people (P2.09).
    pub on_message: Callback<Vec<String>>,
    /// Results to send (P2.19); Back there comes back here.
    pub on_results: Callback<()>,
    pub on_back: Callback<()>,
}

/// What is open, picked and filtered. It outlives the page, so turning the phone or
/// making the window narrower loses nothing.
#[derive(Clone, Copy)]
pub struct Look {
    pub picked: RwSignal<Option<String>>,
    /// Select several: the ones ticked.
    pub several: RwSignal<Option<Vec<String>>>,
    pub standing: RwSignal<String>,
    pub level: RwSignal<String>,
    pub sort: RwSignal<String>,
    /// On PC, the table of every answer instead of one applicant at a time.
    pub table: RwSignal<bool>,
    /// The table's conditions; a phone's list uses them too.
    pub conditions: RwSignal<Vec<Condition>>,
    pub filter_open: RwSignal<bool>,
    /// The decline sheet, and who it is for.
    pub decline_open: RwSignal<bool>,
    pub declining: RwSignal<Vec<String>>,
    pub busy: RwSignal<Option<Standing>>,
    /// What didn't save, and the error's code.
    pub failed: RwSignal<Option<(Standing, String)>>,
    pub note_busy: RwSignal<bool>,
    pub note_failed: RwSignal<Option<String>>,
    /// The file being asked for; and the one that didn't open, with the error's code.
    pub opening: RwSignal<Option<String>>,
    pub unopened: RwSignal<Option<(String, String)>>,
    /// "6 people accepted": how many, and to what.
    pub done: RwSignal<Option<(usize, Standing)>>,
    /// Add someone, and who was just added.
    pub add: AddForm,
    pub added: RwSignal<Option<String>>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            picked: RwSignal::new(None),
            several: RwSignal::new(None),
            standing: RwSignal::new(Standing::Sent.key().into()),
            level: RwSignal::new(String::new()),
            sort: RwSignal::new(String::new()),
            table: RwSignal::new(false),
            conditions: RwSignal::new(Vec::new()),
            filter_open: RwSignal::new(false),
            decline_open: RwSignal::new(false),
            declining: RwSignal::new(Vec::new()),
            busy: RwSignal::new(None),
            failed: RwSignal::new(None),
            note_busy: RwSignal::new(false),
            note_failed: RwSignal::new(None),
            opening: RwSignal::new(None),
            unopened: RwSignal::new(None),
            done: RwSignal::new(None),
            add: AddForm::new(),
            added: RwSignal::new(None),
        }
    }
    pub fn clear(&self) {
        self.picked.set(None);
        self.several.set(None);
        self.standing.set(Standing::Sent.key().into());
        self.level.set(String::new());
        self.sort.set(String::new());
        self.table.set(false);
        self.conditions.set(Vec::new());
        self.filter_open.set(false);
        self.decline_open.set(false);
        self.declining.set(Vec::new());
        self.busy.set(None);
        self.failed.set(None);
        self.note_busy.set(false);
        self.note_failed.set(None);
        self.unopened.set(None);
        self.done.set(None);
        self.add.clear();
        self.added.set(None);
    }
    /// Between the table and one by one: what was ticked or said in the other one goes.
    pub fn show_table(&self, on: bool) {
        self.several.set(None);
        self.pick(None);
        self.table.set(on);
    }
    /// The database took the decision: the sheet and the ticks go, and the note says it.
    pub fn decided(&self, d: &Decide) {
        self.decline_open.set(false);
        self.several.set(None);
        self.added.set(None);
        self.done.set(Some((d.who.len(), d.to)));
    }
    /// Another applicant: what was said about the last one goes.
    fn pick(&self, id: Option<String>) {
        self.failed.set(None);
        self.note_failed.set(None);
        self.done.set(None);
        self.added.set(None);
        self.picked.set(id);
    }
}

/// The rows as listed: the filters, then oldest first or as sorted, the flagged ones last.
fn listed(all: &[Applicant], standing: &str, level: &str, sort: &str) -> Vec<Applicant> {
    let rows = all
        .iter()
        .filter(|p| standing.is_empty() || p.status.key() == standing)
        .filter(|p| level.is_empty() || p.level.as_deref() == Some(level))
        .cloned()
        .collect();
    in_order(rows, sort)
}

pub(super) fn in_order(mut rows: Vec<Applicant>, sort: &str) -> Vec<Applicant> {
    match sort {
        "newest" => rows.sort_by(|a, b| b.sent_at.cmp(&a.sent_at)),
        "name" => rows.sort_by_key(|p| p.name.to_lowercase()),
        _ => rows.sort_by(|a, b| a.sent_at.cmp(&b.sent_at)),
    }
    // A stable sort: each half keeps its order.
    rows.sort_by_key(|p| p.flagged);
    rows
}

/// In the reader's language, isolated so an English answer keeps its order in Arabic.
pub(crate) fn own(lang: Lang, w: &Words) -> String {
    format!("\u{2068}{}\u{2069}", w.get(lang.tag()))
}

/// An answer in the reader's language: a choice by its words, several joined, a day written
/// out, a grid one line per row. None for an empty one, which shows no row.
pub(super) fn answer_text(lang: Lang, q: &FormQuestion, p: &Applicant) -> Option<String> {
    answer_words(lang, q, p.answers.get(&q.id), &p.files)
}

pub(super) fn answer_words(
    lang: Lang,
    q: &FormQuestion,
    v: Option<&Value>,
    files: &std::collections::HashMap<String, String>,
) -> Option<String> {
    if crate::screens::apply_form::is_empty(v) {
        return None;
    }
    let s = &q.settings;
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let one = |v: &Value| match v {
        Value::String(a) => Some(match q.kind.as_str() {
            "date" => Day::parse(a).map_or_else(|| a.clone(), |d| d.format_with_weekday(lang)),
            "yes_no" => t(lang, if a == "yes" { "fq-yes" } else { "fq-no" }, None),
            "file" => files.get(a).cloned()?,
            _ => s
                .choices
                .iter()
                .find(|c| c.value == *a)
                .map_or_else(|| a.clone(), |c| own(lang, &c.words)),
        }),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    };
    let joined = |list: Vec<String>, with: &str| (!list.is_empty()).then(|| list.join(with));
    match v? {
        Value::Array(rows) if matches!(q.kind.as_str(), "choice_grid" | "checkbox_grid") => {
            let column = |c: &Value| {
                let i: usize = c.as_str()?.parse().ok()?;
                Some(own(lang, s.columns.get(i)?))
            };
            let lines = rows.iter().zip(&s.rows).filter_map(|(row, name)| {
                let picked = row.as_array()?.iter().filter_map(column).collect();
                Some(format!("{}: {}", own(lang, name), joined(picked, comma)?))
            });
            joined(lines.collect(), "\n")
        }
        Value::Array(a) => joined(a.iter().filter_map(one).collect(), comma),
        v => one(v),
    }
}

/// "L3, group 2. Applied Fri 4 Dec, 21:14", the username first on the applicant's own page.
fn line(lang: Lang, p: &Applicant, username: bool) -> String {
    let mut parts = Vec::new();
    if let Some(u) = p.username.as_ref().filter(|_| username) {
        parts.push(format!("\u{2068}@{u}\u{2069}"));
    }
    match (&p.level, &p.group) {
        (Some(l), Some(g)) => {
            let mut a = FluentArgs::new();
            a.set("level", l.clone());
            a.set("group", g.clone());
            parts.push(t(lang, "people-level-group", Some(&a)));
        }
        (Some(l), None) => parts.push(l.clone()),
        _ => {}
    }
    let mut a = FluentArgs::new();
    a.set("at", moment(lang, &p.sent_at));
    parts.push(t(lang, "apl-applied", Some(&a)));
    parts.join(". ")
}

/// "Embedded Systems. 61 applied, 24 seats, 24 accepted".
fn summary(lang: Lang, all: &All) -> String {
    let comma = if lang == Lang::Ar { "، " } else { ", " };
    let said = |key: &str, n: usize| {
        let mut a = FluentArgs::new();
        a.set("n", n);
        t(lang, key, Some(&a))
    };
    let mut parts = vec![said("apl-count", all.people.len())];
    parts.extend(all.seats.map(|n| said("apl-seats", n as usize)));
    let accepted = all.count(Standing::Accepted);
    parts.extend((accepted > 0).then(|| said("apl-accepted", accepted)));
    format!("\u{2068}{}\u{2069}. {}", all.name, parts.join(comma))
}

pub(super) fn standing_name(lang: Lang, s: Standing) -> String {
    let key = match s {
        Standing::Sent => "apl-is-sent",
        Standing::Waiting => "apl-is-waiting",
        Standing::Accepted => "apl-is-accepted",
        Standing::Declined => "apl-is-declined",
    };
    t(lang, key, None)
}

pub(super) const STANDINGS: [Standing; 4] = [
    Standing::Sent,
    Standing::Accepted,
    Standing::Waiting,
    Standing::Declined,
];

pub(super) fn message(kind: &'static str, icon: Icon, said: String) -> AnyView {
    let role = if kind == "form-message-error" {
        "alert"
    } else {
        "status"
    };
    view! {
        <p class=format!("form-message t-label-regular {kind}") role=role>
            <IconView icon=icon size=18 />
            <span>{said}</span>
        </p>
    }
    .into_any()
}

/// "Nobody was accepted. Nothing changed. Try again. Error D-500".
fn failure(lang: Lang, look: Look) -> Option<AnyView> {
    let (to, code) = look.failed.get()?;
    let mut a = FluentArgs::new();
    a.set("code", code);
    let key = if to == Standing::Accepted {
        "apl-nobody-accepted"
    } else {
        "apl-not-saved"
    };
    Some(message(
        "form-message-error",
        Icon::Alert,
        t(lang, key, Some(&a)),
    ))
}

fn done(lang: Lang, look: Look, hold: bool, acts: Acts) -> Option<AnyView> {
    if let Some(name) = look.added.get() {
        let mut a = FluentArgs::new();
        a.set("name", name);
        return Some(message(
            "form-message-success",
            Icon::Check,
            t(lang, "apl-added", Some(&a)),
        ));
    }
    let (n, to) = look.done.get()?;
    let mut a = FluentArgs::new();
    a.set("n", n);
    let key = match to {
        // Not held: they were told as it was decided.
        _ if !hold => "apl-done-told",
        Standing::Accepted => "apl-done-accepted",
        Standing::Waiting => "apl-done-waiting",
        _ => "apl-done-declined",
    };
    // What waits is one press away, from here too (abdallah, 29 Dec).
    if hold {
        return Some(
            view! {
                <div role="status">
                    <button type="button" class="form-message form-message-success apl-done t-label-regular"
                        on:click=move |_| acts.on_results.run(())>
                        <IconView icon=Icon::Check size=18 />
                        <span>{t(lang, key, Some(&a))}</span>
                        <IconView icon=Icon::Chevron size=18 />
                    </button>
                </div>
            }
            .into_any(),
        );
    }
    Some(message(
        "form-message-success",
        Icon::Check,
        t(lang, key, Some(&a)),
    ))
}

/// "Accepting 6 makes 30 for 24 seats."
pub(super) fn over(lang: Lang, all: &All, ids: &[String]) -> Option<AnyView> {
    let (total, seats) = all.over_seats(ids)?;
    let mut a = FluentArgs::new();
    a.set("n", ids.len());
    a.set("total", total);
    a.set("seats", seats);
    Some(message("", Icon::Alert, t(lang, "apl-over", Some(&a))))
}

/// Decline, Waiting list, Accept: what they already are isn't offered again.
#[component]
pub(super) fn Decisions(
    ids: Vec<String>,
    /// What they are now, when it is one person.
    now: Option<Standing>,
    look: Look,
    acts: Acts,
    offline: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let several = now.is_none();
    let n = ids.len();
    let ids = StoredValue::new(ids);
    let off = Signal::derive(move || offline || n == 0 || look.busy.get().is_some());
    let decide = move |to: Standing| {
        Callback::new(move |()| {
            acts.on_decide.run(Decide {
                who: ids.get_value(),
                to,
                note: String::new(),
                message: String::new(),
            })
        })
    };
    let busy = move |to: Standing| Signal::derive(move || look.busy.get() == Some(to));
    let accept = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", n);
        let key = if several {
            "apl-accept-n"
        } else {
            "apl-accept"
        };
        t(ui.lang.get(), key, Some(&a))
    });
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    view! {
        {(now != Some(Standing::Declined)).then(|| view! {
            <Button label=tr("apl-decline") kind=ButtonKind::Quiet disabled=off
                on_click=Callback::new(move |()| {
                    look.failed.set(None);
                    look.declining.set(ids.get_value());
                    look.decline_open.set(true);
                }) />
        })}
        {(now != Some(Standing::Waiting)).then(|| view! {
            <Button label=tr("apl-waiting") kind=ButtonKind::Secondary disabled=off
                busy=busy(Standing::Waiting) on_click=decide(Standing::Waiting) />
        })}
        {(now != Some(Standing::Accepted)).then(|| view! {
            <Button label=accept disabled=off busy=busy(Standing::Accepted)
                on_click=decide(Standing::Accepted) />
        })}
    }
}

/// The sheet a decline opens: a note for the log, and a message for the person if wanted.
#[component]
fn DeclineSheet(state: Signal<ApplicationsState>, look: Look, acts: Acts) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let note = RwSignal::new(String::new());
    let with_message = RwSignal::new(false);
    let words = RwSignal::new(String::new());
    // Each time it opens it is for someone else.
    Effect::new(move |_| {
        if look.decline_open.get() {
            note.set(String::new());
            with_message.set(false);
            words.set(String::new());
        }
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let who = look.declining.get();
        let mut a = FluentArgs::new();
        let name = state.with(|s| match (s, who.as_slice()) {
            (Load::Ready(all), [id]) => all
                .people
                .iter()
                .find(|p| p.id == *id)
                .map(|p| p.name.clone()),
            _ => None,
        });
        match name {
            Some(name) => {
                a.set("name", name);
                t(lang, "apl-decline-one", Some(&a))
            }
            None => {
                a.set("n", who.len());
                t(lang, "apl-decline-many", Some(&a))
            }
        }
    });
    let busy = Signal::derive(move || look.busy.get() == Some(Standing::Declined));
    let send = Callback::new(move |()| {
        acts.on_decide.run(Decide {
            who: look.declining.get_untracked(),
            to: Standing::Declined,
            note: note.get_untracked().trim().to_string(),
            message: if with_message.get_untracked() {
                words.get_untracked().trim().to_string()
            } else {
                String::new()
            },
        })
    });
    view! {
        <Sheet open=look.decline_open title=title form=true
            actions=Box::new(move || view! {
                <span class="ct-wide-action"><Button label=tr("apl-decline") busy=busy on_click=send /></span>
            }.into_any())>
            <div class="ct-sheet">
                {move || failure(ui.lang.get(), look)}
                <TextArea label=tr("apl-log-note") value=note />
                <div class="apl-switch">
                    <span class="t-body">{tr("apl-add-message")}</span>
                    <Switch on=with_message label=tr("apl-add-message") />
                </div>
                <Show when=move || with_message.get()>
                    <TextArea label=tr("apl-message") value=words />
                </Show>
            </div>
        </Sheet>
    }
}

/// "Arduino first steps: came to 2 of 2", one for each workshop they were accepted to.
pub(crate) fn before_lines(lang: Lang, p: &Applicant) -> Vec<String> {
    if p.past.is_empty() {
        return p
            .before
            .iter()
            .map(|n| format!("\u{2068}{n}\u{2069}"))
            .collect();
    }
    p.past
        .iter()
        .map(|w| {
            let mut a = FluentArgs::new();
            a.set("name", w.name.clone());
            a.set("came", w.came);
            a.set("held", w.held);
            let key = match w {
                Past { held: 0, .. } => return format!("\u{2068}{}\u{2069}", w.name),
                Past { came: 1.., .. } => "apl-past-came",
                Past {
                    held, justified, ..
                } if held == justified => "apl-past-justified",
                _ => "apl-past-absent",
            };
            t(lang, key, Some(&a))
        })
        .collect()
}

/// "Free on Tue 8 Dec, 14:00" with "Yes, no class then"; with several sessions, only those
/// they can't come to. Nothing when no timetable says.
pub(crate) fn free_row(lang: Lang, p: &Applicant) -> Option<(String, String)> {
    let at = |f: &FreeAt| moment(lang, &format!("{}T{}", f.day, f.starts));
    let busy = |f: &FreeAt, alone: bool| {
        let mut a = FluentArgs::new();
        a.set("day", at(f));
        a.set("until", f.until.clone().unwrap_or_default());
        a.set("alone", if alone { "yes" } else { "no" });
        let class = f.busy.as_deref() == Some("class");
        t(
            lang,
            if class {
                "apl-class-until"
            } else {
                "apl-away-until"
            },
            Some(&a),
        )
    };
    let yes = || t(lang, "apl-free-yes", None);
    if let [f] = p.free.as_slice() {
        let mut a = FluentArgs::new();
        a.set("day", at(f));
        let said = if f.busy.is_some() {
            busy(f, true)
        } else {
            yes()
        };
        return Some((t(lang, "apl-free-on", Some(&a)), said));
    }
    let taken: Vec<_> = p.free.iter().filter(|f| f.busy.is_some()).collect();
    let said = if taken.is_empty() {
        yes()
    } else {
        let lines: Vec<_> = taken.into_iter().map(|f| busy(f, false)).collect();
        lines.join("\n")
    };
    let mut a = FluentArgs::new();
    a.set("n", p.free.len());
    (!p.free.is_empty()).then(|| (t(lang, "apl-free-all", Some(&a)), said))
}

/// "Accepted twice in 2026, came to neither": the year they applied in, workshops whose
/// attendance was taken, and none of them attended nor excused.
pub(crate) fn never_came(lang: Lang, p: &Applicant) -> Option<String> {
    let year: i32 = p.sent_at.get(..4)?.parse().ok()?;
    let counted: Vec<_> = p
        .past
        .iter()
        .filter(|w| w.year == Some(year) && w.held > w.justified)
        .collect();
    if counted.is_empty() || counted.iter().any(|w| w.came > 0) {
        return None;
    }
    let mut a = FluentArgs::new();
    a.set("n", counted.len());
    a.set("year", year.to_string());
    Some(t(lang, "apl-never-came", Some(&a)))
}

/// Why the row carries the quiet marker: the form's rule, or workshops they didn't come to.
pub(crate) fn flags(lang: Lang, p: &Applicant) -> impl IntoView + use<> {
    [
        p.flagged.then(|| t(lang, "apl-flagged", None)),
        never_came(lang, p),
    ]
    .into_iter()
    .flatten()
    .map(|words| {
        view! {
            <span class="apl-row-flag t-caption"><IconView icon=Icon::Alert size=14 /><span>{words}</span></span>
        }
    })
    .collect_view()
}

/// A long answer that reads like generated text, on a question that asks for the hint (R25).
pub(super) fn is_machine(q: &FormQuestion, p: &Applicant) -> bool {
    q.kind == "paragraph"
        && q.settings.machine
        && p.answers
            .get(&q.id)
            .and_then(Value::as_str)
            .is_some_and(wameedh_core::machine::looks_machine_written)
}

/// "Looks machine-written", under the answer.
pub(super) fn machine_hint(lang: Lang) -> impl IntoView {
    view! {
        <span class="apl-row-flag t-caption"><IconView icon=Icon::Alert size=14 /><span>{t(lang, "apl-machine", None)}</span></span>
    }
}

/// Message, beside Email, for the ones ticked.
pub(crate) fn message_button(look: Look, acts: Acts, offline: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <Button label=Signal::derive(move || t(ui.lang.get(), "wms-title", None)) kind=ButtonKind::Quiet disabled=offline
            on_click=Callback::new(move |()| {
                acts.on_message.run(look.several.get_untracked().unwrap_or_default());
            }) />
    }
}

/// The files answered to a question: each one's id and name.
fn files_of(q: &FormQuestion, p: &Applicant) -> Vec<(String, String)> {
    let sent = p.answers.get(&q.id).and_then(Value::as_array);
    let sent = sent.filter(|_| q.kind == "file").into_iter().flatten();
    sent.filter_map(|v| {
        let id = v.as_str()?;
        Some((id.to_string(), p.files.get(id)?.clone()))
    })
    .collect()
}

/// A file sent with the application: pressed, it is saved to the device.
fn file_line(
    look: Look,
    on_file: Callback<String>,
    offline: bool,
    (id, name): (String, String),
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let (one, not) = (id.clone(), id.clone());
    let failed = move || {
        let (of, code) = look.unopened.get()?;
        let mut a = FluentArgs::new();
        a.set("code", code);
        (of == not).then(|| {
            view! {
                <span class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "ct-file-not-opened", Some(&a))}</span>
                </span>
            }
        })
    };
    view! {
        <button type="button" class="apl-file" disabled=offline
            aria-busy=move || look.opening.with(|o| o.as_ref() == Some(&one)).to_string()
            on:click=move |_| on_file.run(id.clone())>
            <IconView icon=Icon::Export size=18 />
            <span dir="auto">{name}</span>
        </button>
        {failed}
    }
}

/// The answers, what they came to before, and the reviewers' notes.
#[component]
fn ApplicantBody(
    person: Applicant,
    questions: Vec<FormQuestion>,
    look: Look,
    acts: Acts,
    offline: bool,
    may_decide: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let never = never_came(lang, &person);
    let mut rows: Vec<(String, AnyView, bool)> = questions
        .iter()
        .filter_map(|q| {
            let files = files_of(q, &person);
            let said = if files.is_empty() {
                answer_text(lang, q, &person)?.into_any()
            } else {
                let line = |f| file_line(look, acts.on_file, offline, f);
                files.into_iter().map(line).collect_view().into_any()
            };
            Some((own(lang, &q.label), said, is_machine(q, &person)))
        })
        .collect();
    let before = before_lines(lang, &person);
    if !before.is_empty() {
        rows.push((
            t(lang, "apl-before", None),
            before.join("\n").into_any(),
            false,
        ));
    }
    if let Some((asked, said)) = free_row(lang, &person) {
        rows.push((asked, said.into_any(), false));
    }
    let others: Vec<_> = person.notes.iter().filter(|n| !n.mine).cloned().collect();
    let mine = person
        .notes
        .iter()
        .find(|n| n.mine)
        .map(|n| n.body.clone())
        .unwrap_or_default();
    let saved = StoredValue::new(mine.clone());
    let note = RwSignal::new(mine);
    let id = StoredValue::new(person.id.clone());
    let changed = move || note.with(|n| n.trim() != saved.get_value());
    let note_failed = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("code", look.note_failed.get()?);
        Some(t(ui.lang.get(), "apl-note-failed", Some(&a)))
    });
    view! {
        {person.added_by.clone().map(|by| {
            let mut a = FluentArgs::new();
            a.set("name", by);
            let key = if person.without_form { "apl-by-without" } else { "apl-by" };
            view! { <p class="apl-sub t-body">{t(lang, key, Some(&a))}</p> }
        })}
        {person.flagged.then(|| view! {
            <p class="apl-flag t-body"><IconView icon=Icon::Alert size=18 /><span>{t(lang, "apl-flagged", None)}</span></p>
        })}
        {never.map(|words| view! {
            <p class="apl-flag t-body"><IconView icon=Icon::Alert size=18 /><span>{words}</span></p>
        })}
        {(!rows.is_empty()).then(|| view! {
            <dl class="apl-answers list-card">
                {rows.into_iter().map(|(q, a, machine)| view! {
                    <div class="apl-answer">
                        <dt class="t-label-regular">{q}</dt>
                        <dd class="t-body" dir="auto">{a}</dd>
                        {machine.then(|| view! { <dd>{machine_hint(lang)}</dd> })}
                    </div>
                }).collect_view()}
            </dl>
        })}
        {(!others.is_empty()).then(|| view! {
            <dl class="apl-answers list-card">
                {others.into_iter().map(|n| view! {
                    <div class="apl-answer">
                        <dt class="t-label-regular">{n.by}</dt>
                        <dd class="t-body" dir="auto">{n.body}</dd>
                    </div>
                }).collect_view()}
            </dl>
        })}
        {may_decide.then(|| view! {
            <div class="apl-note">
                <TextArea label=tr("apl-note") value=note error=note_failed disabled=offline />
                <Show when=changed>
                    <Button label=tr("apl-note-save") kind=ButtonKind::Secondary busy=look.note_busy disabled=offline
                        on_click=Callback::new(move |()| {
                            acts.on_note.run((id.get_value(), note.get_untracked().trim().to_string()))
                        }) />
                </Show>
            </div>
        })}
    }
}

#[component]
pub fn Applications(
    state: Signal<ApplicationsState>,
    look: Look,
    acts: Acts,
    offline: Signal<bool>,
    /// When the device's copy was read, "09:40".
    loaded_at: Signal<Option<String>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let ready = move || {
        state.with(|s| match s {
            Load::Ready(a) => Some(a.clone()),
            _ => None,
        })
    };
    let may_decide =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.may_decide)));
    let may_message =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if a.may_message)));
    let held = Memo::new(move |_| state.with(|s| !matches!(s, Load::Ready(a) if !a.hold)));
    let rows = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(a) if !phone && look.table.get() => {
                let asked = said(look.conditions);
                look.sort.with(|o| table_rows(ui.lang.get(), a, &asked, o))
            }
            Load::Ready(a) => {
                let rows = look.standing.with(|st| {
                    look.level
                        .with(|l| look.sort.with(|o| listed(&a.people, st, l, o)))
                });
                let asked = if phone {
                    said(look.conditions)
                } else {
                    Vec::new()
                };
                rows.into_iter()
                    .filter(|p| meets(ui.lang.get(), &a.questions, &asked, p))
                    .collect()
            }
            _ => Vec::new(),
        })
    });
    let open_one = Memo::new(move |_| {
        let id = look.picked.get()?;
        ready()?.people.into_iter().find(|p| p.id == id)
    });

    let sub = move || {
        let narrowed = look.conditions.with(|c| !c.is_empty());
        ready().map(|a| {
            let line = if narrowed && (phone || look.table.get()) {
                matching(ui.lang.get(), &a, rows.with(Vec::len))
            } else {
                summary(ui.lang.get(), &a)
            };
            view! { <p class="apl-sub t-body">{line}</p> }
        })
    };
    // "3 results to send": who was decided and doesn't know yet.
    let to_send = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(a) if a.may_decide => a.to_send(),
            _ => 0,
        })
    });
    let results_line = move || {
        let n = to_send.get();
        (n > 0).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", n);
            view! {
                <button type="button" class="apl-results t-label" on:click=move |_| acts.on_results.run(())>
                    <span>{t(ui.lang.get(), "apl-to-send", Some(&a))}</span>
                    <IconView icon=Icon::Chevron size=20 />
                </button>
            }
        })
    };
    let offline_note = move || {
        offline.get().then(|| {
            let lang = ui.lang.get();
            let said = match loaded_at.get() {
                Some(at) => {
                    let mut a = FluentArgs::new();
                    a.set("time", at);
                    t(lang, "apl-offline", Some(&a))
                }
                None => t(lang, "apl-offline-now", None),
            };
            message("", Icon::Offline, said)
        })
    };

    let standings = Signal::derive(move || {
        let lang = ui.lang.get();
        let all = ready().unwrap_or_default();
        STANDINGS
            .into_iter()
            .map(|s| {
                let name = standing_name(lang, s);
                (s.key().to_string(), format!("{name} ({})", all.count(s)))
            })
            .collect::<Vec<_>>()
    });
    let levels = Signal::derive(move || {
        let mut l: Vec<String> = ready()
            .unwrap_or_default()
            .people
            .into_iter()
            .filter_map(|p| p.level)
            .collect();
        l.sort();
        l.dedup();
        l.into_iter().map(|l| (l.clone(), l)).collect::<Vec<_>>()
    });
    let sorts = Signal::derive(move || {
        ["oldest", "newest", "name"]
            .map(|s| {
                (
                    s.to_string(),
                    t(ui.lang.get(), &format!("apl-sort-{s}"), None),
                )
            })
            .to_vec()
    });
    // "By answers", with how many conditions narrow the list.
    let by_answers = move || {
        let mut a = FluentArgs::new();
        a.set("n", look.conditions.with(Vec::len));
        t(ui.lang.get(), "apl-by-answers", Some(&a))
    };
    let filters = move || {
        view! {
            <div class="people-filters">
                <Filter label=tr("apl-standing") options=standings value=look.standing phone=phone />
                <Show when=move || levels.with(|l| l.len() > 1)>
                    <Filter label=tr("apl-level") options=levels value=look.level phone=phone />
                </Show>
                <Filter label=tr("apl-sort") options=sorts value=look.sort phone=phone />
                {phone.then(|| view! {
                    <button type="button" class="people-filter t-label"
                        class:people-filter-on=move || look.conditions.with(|c| !c.is_empty())
                        aria-haspopup="dialog" on:click=move |_| look.filter_open.set(true)>
                        <span>{by_answers}</span>
                    </button>
                })}
            </div>
        }
    };

    let row = move |p: Applicant| {
        let lang = ui.lang.get();
        let id = StoredValue::new(p.id.clone());
        let selected = move || {
            !phone
                && look
                    .picked
                    .with(|x| x.as_deref() == Some(id.get_value().as_str()))
        };
        let name = p.name.clone();
        let tick = look.several.with_untracked(|s| s.as_ref().map(|s| s.contains(&p.id))).map(|on| {
            let on = RwSignal::new(on);
            Effect::new(move |_| {
                let on = on.get();
                look.several.update(|s| if let Some(s) = s {
                    s.retain(|x| *x != id.get_value());
                    if on { s.push(id.get_value()); }
                });
            });
            view! { <Checkbox checked=on label=Signal::stored(name.clone()) disabled=offline /> }
        });
        view! {
            <div class="row apl-row" class:row-selected=selected>
                {tick}
                <button type="button" class="apl-open" aria-current=move || selected().then_some("true")
                    on:click=move |_| look.pick(Some(id.get_value()))>
                    <span class="row-text">
                        <span class="row-title t-body">{p.name.clone()}</span>
                        <span class="row-caption t-label-regular">{line(lang, &p, false)}</span>
                        {flags(lang, &p)}
                    </span>
                    <IconView icon=Icon::Chevron size=20 />
                </button>
            </div>
        }
    };
    let nothing = move || {
        let lang = ui.lang.get();
        let all = ready().unwrap_or_default();
        if !all.people.is_empty() {
            return view! { <p class="apl-none t-body">{t(lang, "apl-none-here", None)}</p> }
                .into_any();
        }
        let body = match all.closes_at.filter(|_| all.open) {
            Some(at) => {
                let (day, time) = at.split_once('T').unwrap_or((&at, ""));
                let mut a = FluentArgs::new();
                a.set(
                    "day",
                    Day::parse(day)
                        .map(|d| d.short_with_weekday(lang))
                        .unwrap_or_default(),
                );
                a.set("time", time.to_string());
                t(lang, "apl-closes", Some(&a))
            }
            None => t(
                lang,
                if all.open {
                    "apl-come-here"
                } else {
                    "apl-closed"
                },
                None,
            ),
        };
        view! { <StateBlock icon=Icon::People title=t(lang, "apl-none", None) body=body /> }
            .into_any()
    };
    // Ticking redraws no row: only starting or stopping to select does.
    let selecting = Memo::new(move |_| look.several.with(Option::is_some));
    let list = move || match state.get() {
        Load::Loading => view! {
            <ListCard>{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</ListCard>
        }
        .into_any(),
        Load::Error(code) => load_error(ui.lang.get(), "apl-error", code, acts.on_retry),
        Load::Ready(_) => {
            selecting.track();
            let rows = rows.get();
            if rows.is_empty() {
                nothing()
            } else {
                view! { <ListCard>{rows.into_iter().map(row).collect_view()}</ListCard> }.into_any()
            }
        }
    };
    let several_button = move || {
        (may_decide.get() && !rows.with(Vec::is_empty)).then(|| {
            view! {
                <Button label=tr("apl-several") kind=ButtonKind::Secondary disabled=offline
                    on_click=Callback::new(move |()| {
                        look.done.set(None);
                        look.failed.set(None);
                        look.several.set(Some(Vec::new()));
                    }) />
            }
        })
    };
    let ticked = move || look.several.get().unwrap_or_default();
    let several_title = move || {
        let mut a = FluentArgs::new();
        a.set("n", ticked().len());
        t(ui.lang.get(), "apl-selected", Some(&a))
    };
    let several_over = move || {
        ready().and_then(|all| {
            let ids = ticked();
            (!ids.is_empty())
                .then(|| over(ui.lang.get(), &all, &ids))
                .flatten()
        })
    };
    // One email each, to the ones ticked.
    let email_ticked = move || {
        (!ticked().is_empty()).then(|| {
            view! {
                {may_message.get().then(|| message_button(look, acts, offline))}
                <Button label=tr("em-title") kind=ButtonKind::Quiet disabled=offline
                    on_click=Callback::new(move |()| {
                        acts.on_email.run((look.several.get_untracked().unwrap_or_default(), String::new()));
                    }) />
            }
        })
    };
    let several_buttons = move || {
        view! {
            <Decisions ids=ticked() now=None look=look acts=acts offline=offline.get() />
        }
    };
    let body = move |p: Applicant| {
        let questions = ready().map(|a| a.questions).unwrap_or_default();
        view! {
            <ApplicantBody person=p questions=questions look=look acts=acts offline=offline.get()
                may_decide=may_decide.get() />
        }
    };
    let standing_line = move |p: &Applicant| {
        let lang = ui.lang.get();
        (p.status != Standing::Sent).then(|| {
            let now = standing_name(lang, p.status);
            let key = if p.told { "apl-told" } else { "apl-not-told" };
            view! { <p class="apl-sub t-body">{[now, t(lang, key, None)].sentences()}</p> }
        })
    };
    let one_over = move |p: &Applicant| {
        (p.status != Standing::Accepted && may_decide.get())
            .then(|| over(ui.lang.get(), &ready()?, std::slice::from_ref(&p.id)))
            .flatten()
    };
    let questions = Signal::derive(move || ready().map(|a| a.questions).unwrap_or_default());
    let everyone = Signal::derive(move || ready().unwrap_or_default());
    let sheet = move || {
        view! {
            <DeclineSheet state=state look=look acts=acts />
            <AddSheet form=look.add questions=questions on_add=acts.on_add />
            {phone.then(|| view! { <FilterSheet all=everyone look=look shown=Signal::derive(move || rows.with(Vec::len)) /> })}
        }
    };
    let add = Callback::new(move |()| {
        look.done.set(None);
        look.added.set(None);
        look.add.show();
    });
    let add_button = move |kind: ButtonKind| {
        may_decide.get().then(
            || view! { <Button label=tr("apl-add") kind=kind disabled=offline on_click=add /> },
        )
    };
    // Beside the title of the narrow list there is only room for its sign.
    let add_sign = move || {
        (may_decide.get() && !offline.get()).then(|| {
            view! { <IconButton icon=Icon::Plus label=tr("apl-add") on_click=Callback::new(move |_| add.run(())) /> }
        })
    };

    if phone {
        return view! {
            <div class="ct apl ct-phone">
                {move || {
                    if let Some(p) = open_one.get() {
                        let buttons = {
                            let (id, now) = (p.id.clone(), p.status);
                            move || may_decide.get().then(|| view! {
                                <div class="ct-form-bar apl-bar">
                                    <Decisions ids=vec![id.clone()] now=Some(now) look=look acts=acts offline=offline.get() />
                                </div>
                            })
                        };
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back")
                                    on_click=Callback::new(move |_| look.pick(None)) />
                            </div>
                            <div class="ct-page">
                                <h1 class="t-large-title"><PersonName id=p.person.clone() name=p.name.clone() /></h1>
                                {offline_note}
                                {move || done(ui.lang.get(), look, held.get(), acts)}
                                {move || (!look.decline_open.get()).then(|| failure(ui.lang.get(), look))}
                                <p class="apl-sub t-body">{line(ui.lang.get(), &p, true)}</p>
                                {standing_line(&p)}
                                {body(p.clone())}
                                {one_over(&p)}
                                {buttons}
                            </div>
                        }
                        .into_any();
                    }
                    if selecting.get() {
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back")
                                    on_click=Callback::new(move |_| { look.failed.set(None); look.several.set(None); }) />
                                <span class="ct-nav-end">{email_ticked}</span>
                            </div>
                            <div class="ct-page">
                                <h1 class="t-large-title">{several_title}</h1>
                                {offline_note}
                                {move || (!look.decline_open.get()).then(|| failure(ui.lang.get(), look))}
                                {list}
                                {several_over}
                                <div class="ct-form-bar apl-bar">{several_buttons}</div>
                            </div>
                        }
                        .into_any();
                    }
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                            <span class="ct-nav-end">{move || add_button(ButtonKind::Quiet)}</span>
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{tr("apl-title")}</h1>
                            {sub}
                            {results_line}
                            {offline_note}
                            {move || done(ui.lang.get(), look, held.get(), acts)}
                            {filters}
                            {list}
                            {move || several_button().map(|b| view! { <div class="ct-form-bar apl-bar">{b}</div> })}
                        </div>
                    }
                    .into_any()
                }}
                {sheet()}
            </div>
        }
        .into_any();
    }

    let pane = move || {
        if matches!(state.get(), Load::Loading) {
            return Some(
                view! { <Inspector><div class="ct-pane"><SkeletonCard /></div></Inspector> }
                    .into_any(),
            );
        }
        let p = open_one.get()?;
        let (id, now) = (p.id.clone(), p.status);
        Some(view! {
            <Inspector>
                <PanelClose on_close=Callback::new(move |()| look.pick(None)) />
                <div class="ct-pane apl-pane">
                    <div class="apl-head">
                        <h2 class="t-title"><PersonName id=p.person.clone() name=p.name.clone() /></h2>
                        <p class="apl-sub t-body">{line(ui.lang.get(), &p, true)}</p>
                        {standing_line(&p)}
                    </div>
                    {move || (!look.decline_open.get()).then(|| failure(ui.lang.get(), look))}
                    {move || may_decide.get().then(|| view! {
                        <div class="apl-actions">
                            <Decisions ids=vec![id.clone()] now=Some(now) look=look acts=acts offline=offline.get() />
                        </div>
                    })}
                    {one_over(&p)}
                    {body(p.clone())}
                </div>
            </Inspector>
        }.into_any())
    };
    let has_people =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(a) if !a.people.is_empty())));
    let options = move || {
        let several = Signal::derive(move || {
            !look.table.get() && may_decide.get() && !offline.get() && !selecting.get()
        });
        has_people
            .get()
            .then(|| view! { <Options all=everyone look=look rows=rows.into() several=several acts=acts offline=offline /> })
    };
    let one_by_one = move || {
        view! {
            <div class="ct apl pc-main" on:click=move |ev| if on_empty(&ev) { look.pick(None) }>
                <section class="list-pane ct-list apl-list">
                    <div class="apl-top">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                        <h1 class="t-large-title">{tr("apl-title")}</h1>
                        <span class="apl-top-end apl-signs">{add_sign}{options}</span>
                    </div>
                    {sub}
                    {results_line}
                    {offline_note}
                    {move || done(ui.lang.get(), look, held.get(), acts)}
                    <Show when=move || matches!(state.get(), Load::Ready(_))>
                        <div class="apl-tools">
                            {filters}
                            {move || has_people.get().then(|| view! { <OtherView look=look /> })}
                        </div>
                    </Show>
                    {move || selecting.get().then(|| view! {
                        <div class="apl-selection">
                            <span class="apl-selected">
                                <span class="t-body-strong">{several_title}</span>
                                <span class="apl-selected-end">
                                    {email_ticked}
                                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet
                                        on_click=Callback::new(move |()| { look.failed.set(None); look.several.set(None); }) />
                                </span>
                            </span>
                            <span class="apl-actions">{several_buttons}</span>
                            {several_over}
                        </div>
                    })}
                    {list}
                </section>
                {pane}
            </div>
        }
    };
    let table = move || {
        view! {
            <div class="apl apl-wide pc-main">
                <div class="apl-top">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.on_back />
                    <div class="apl-top-name">
                        <h1 class="t-large-title">{tr("apl-title")}</h1>
                        {sub}
                        {results_line}
                    </div>
                    <span class="apl-top-end">
                        {move || has_people.get().then(|| view! { <OtherView look=look /> })}
                        {move || add_button(ButtonKind::Quiet)}
                        {options}
                    </span>
                </div>
                {offline_note}
                {move || done(ui.lang.get(), look, held.get(), acts)}
                {move || (!look.decline_open.get()).then(|| failure(ui.lang.get(), look))}
                <TableView all=everyone rows=rows.into() look=look acts=acts offline=offline />
            </div>
        }
    };
    let in_table = Memo::new(move |_| look.table.get() && has_people.get());
    view! {
        {move || if in_table.get() { table().into_any() } else { one_by_one().into_any() }}
        {sheet()}
    }
    .into_any()
}

/// The applicants Figma draws, 61 for 24 seats.
#[cfg(debug_assertions)]
fn sample(lang: Lang) -> All {
    use serde_json::json;
    use wameedh_supa::profile::Choice;
    use wameedh_supa::workshops::QuestionSettings;
    let n = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let q = |id: &str, kind: &str, label: String| FormQuestion {
        id: id.into(),
        kind: kind.into(),
        label: Words {
            en: label,
            ..Default::default()
        },
        ..Default::default()
    };
    let who =
        |id: &str, name: String, username: &str, level: &str, group: Option<&str>, at: &str| {
            Applicant {
                id: id.into(),
                person: id.into(),
                name,
                username: Some(username.into()),
                level: Some(level.into()),
                group: group.map(Into::into),
                sent_at: at.into(),
                answers: [
                    ("before".to_string(), json!("never")),
                    (
                        "sessions".to_string(),
                        json!(n("All three", "Les trois", "الثلاث كلها")),
                    ),
                ]
                .into(),
                ..Default::default()
            }
        };
    let mut people = vec![
        who(
            "amina",
            n("Amina Belkacem", "Amina Belkacem", "أمينة بلقاسم"),
            "amina.bk",
            "L3",
            Some("2"),
            "2026-12-04T21:14",
        ),
        who(
            "rayan",
            n("Rayan Boudiaf", "Rayan Boudiaf", "ريان بوضياف"),
            "rayan.b",
            "L3",
            Some("1"),
            "2026-12-04T22:02",
        ),
        who(
            "sara",
            n("Sara Meziane", "Sara Meziane", "سارة مزيان"),
            "sara.mz",
            "L1",
            Some("4"),
            "2026-12-05T09:30",
        ),
        who(
            "nour",
            n("Nour Hamidi", "Nour Hamidi", "نور حميدي"),
            "nour.h",
            "L2",
            Some("3"),
            "2026-12-05T11:47",
        ),
        who(
            "rania",
            n("Rania Saidi", "Rania Saidi", "رانيا سعيدي"),
            "rania.s",
            "M1",
            None,
            "2026-12-06T08:15",
        ),
        who(
            "karim",
            n("Karim Ait Ali", "Karim Ait Ali", "كريم آيت علي"),
            "karim.aa",
            "L2",
            Some("1"),
            "2026-12-06T19:40",
        ),
    ];
    let amina = &mut people[0];
    amina.answers.insert(
        "why".into(),
        json!(n(
            "I want to build a weather station for my L3 project and I have never used a microcontroller.",
            "Je veux construire une station météo pour mon projet de L3 et je n’ai jamais utilisé de microcontrôleur.",
            "أريد أن أبني محطة أرصاد لمشروع L3 ولم أستعمل متحكمًا دقيقًا من قبل.",
        )),
    );
    amina.answers.insert("cv".into(), json!(["f1"]));
    amina
        .files
        .insert("f1".into(), "line-follower-report.pdf".into());
    amina.before = vec![n(
        "Arduino first steps",
        "Premiers pas avec Arduino",
        "الخطوات الأولى مع Arduino",
    )];
    amina.past = vec![Past {
        name: amina.before[0].clone(),
        year: Some(2026),
        held: 2,
        came: 2,
        justified: 0,
    }];
    amina.free = vec![FreeAt {
        day: "2026-12-08".into(),
        starts: "14:00".into(),
        busy: None,
        until: None,
    }];
    people[2].answers.insert(
        "why".into(),
        json!(n(
            "Embedded systems represent a pivotal intersection of hardware and software, offering a unique opportunity to delve into real-time control. Furthermore, this workshop would foster my growth.",
            "Dans un monde en constante évolution, les systèmes embarqués jouent un rôle crucial. Cet atelier représente une opportunité unique d’approfondir mes connaissances et s’inscrit dans mon projet.",
            "في عالم اليوم تلعب الأنظمة المدمجة دورًا محوريًا في حياتنا. علاوة على ذلك تمثل هذه الورشة فرصة فريدة لي من أجل تعلم أشياء جديدة والعمل مع أشخاص مميزين في الجامعة وخارجها أيضًا.",
        )),
    );
    let karim = &mut people[5];
    let missed = |name: String| Past {
        name,
        year: Some(2026),
        held: 1,
        ..Past::default()
    };
    karim.past = vec![
        missed(n(
            "PCB design in KiCad",
            "Conception de PCB avec KiCad",
            "تصميم الدارات في KiCad",
        )),
        missed(n(
            "Python for engineers",
            "Python pour ingénieurs",
            "Python للمهندسين",
        )),
    ];
    karim.answers.insert(
        "why".into(),
        json!(n(
            "To finally learn embedded for the Roboko team.",
            "Pour enfin apprendre l’embarqué pour l’équipe Roboko.",
            "لأتعلم أخيرًا الأنظمة المدمجة لفريق Roboko.",
        )),
    );
    // The rest of the 61: 24 accepted, 4 on the waiting list, 27 more to review.
    for i in 0..28 {
        people.push(Applicant {
            status: if i < 24 {
                Standing::Accepted
            } else {
                Standing::Waiting
            },
            ..who(
                &format!("in{i}"),
                format!("Person {}", i + 1),
                "person",
                "L2",
                Some("1"),
                "2026-12-03T10:00",
            )
        });
    }
    All {
        id: "w".into(),
        name: n("Embedded Systems", "Systèmes embarqués", "الأنظمة المدمجة"),
        seats: Some(24),
        open: true,
        closes_at: Some("2026-12-07T23:59".into()),
        hold: true,
        may_decide: true,
        may_message: true,
        questions: vec![
            FormQuestion {
                settings: QuestionSettings {
                    machine: true,
                    ..Default::default()
                },
                ..q(
                    "why",
                    "paragraph",
                    n(
                        "Why do you want to join?",
                        "Pourquoi veux-tu participer ?",
                        "لماذا تريد الانضمام؟",
                    ),
                )
            },
            FormQuestion {
                settings: QuestionSettings {
                    choices: [
                        ("never", n("Never", "Jamais", "أبدًا")),
                        (
                            "once",
                            n("Once or twice", "Une ou deux fois", "مرة أو مرتين"),
                        ),
                        ("often", n("Often", "Souvent", "كثيرًا")),
                    ]
                    .map(|(value, en)| Choice {
                        value: value.into(),
                        for_answer: None,
                        words: Words {
                            en,
                            ..Default::default()
                        },
                    })
                    .into(),
                    ..Default::default()
                },
                ..q(
                    "before",
                    "choice",
                    n(
                        "Programmed a microcontroller before?",
                        "Déjà programmé un microcontrôleur ?",
                        "برمجت متحكمًا دقيقًا من قبل؟",
                    ),
                )
            },
            q(
                "sessions",
                "short",
                n(
                    "Sessions you can attend",
                    "Séances où tu peux venir",
                    "الحصص التي تستطيع حضورها",
                ),
            ),
            q(
                "cv",
                "file",
                n("CV or project", "CV ou projet", "السيرة أو المشروع"),
            ),
        ],
        people,
    }
}

/// The page in each state (debug only).
#[cfg(debug_assertions)]
#[component]
pub fn ApplicationsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let pc = use_pc().get_untracked();
    let is = |s: &str| state == s;
    let mut all = sample(lang);
    // Everybody decided was told, but in "tosend".
    all.people.iter_mut().for_each(|p| p.told = true);
    let look = Look::new();
    let first: Vec<String> = all.people.iter().take(6).map(|p| p.id.clone()).collect();
    match state.as_str() {
        "empty" => all.people.clear(),
        "nomatch" => look.level.set("M2".into()),
        "readonly" => all.may_decide = false,
        "long" => {
            all.people[0].name = "Mohamed El Amine Abderrahmane Benabdelmoumene".into();
            all.people[0].answers.insert("why".into(), serde_json::json!("I started with an Arduino kit my cousin left at home, then built a weather station that sends readings to my phone over Bluetooth. Last semester I tried to port it to an STM32 Blue Pill and got stuck on the clock configuration and the I2C driver, so I want to learn it properly. I would also like to build a small data logger for the lab power supplies, which our group needs for the measurement module next semester."));
        }
        "filenotopened" => look.unopened.set(Some(("f1".into(), "D-503".into()))),
        "notes" => {
            all.people[0].notes = vec![
                wameedh_supa::applications::Note {
                    by: "Lina Kaci".into(),
                    body: "Helped at the open day.".into(),
                    at: "2026-12-06".into(),
                    mine: false,
                },
                wameedh_supa::applications::Note {
                    by: "Abdallah Attia".into(),
                    body: "Knows C well.".into(),
                    at: "2026-12-06".into(),
                    mine: true,
                },
            ];
        }
        "tosend" => all.people[6..9]
            .iter_mut()
            .for_each(|p| (p.status, p.told) = (Standing::Accepted, false)),
        "decided" => all.people[0].status = Standing::Accepted,
        "addedone" => {
            all.people[0].added_by = Some("Lina Kaci".into());
            all.people[0].without_form = true;
            all.people[0].answers.clear();
        }
        _ => {}
    }
    let several = matches!(
        state.as_str(),
        "several" | "accepting" | "notaccepted" | "none"
    );
    if several {
        look.several.set(Some(if is("none") {
            Vec::new()
        } else {
            first.clone()
        }));
    }
    if is("accepting") {
        look.busy.set(Some(Standing::Accepted));
    }
    if is("notaccepted") {
        look.failed.set(Some((Standing::Accepted, "D-500".into())));
    }
    if is("done") {
        look.done.set(Some((6, Standing::Accepted)));
    }
    let one = matches!(
        state.as_str(),
        "one" | "decided" | "addedone" | "notes" | "longone" | "decline" | "flagged" | "notsaved"
    );
    if one
        || (pc && !matches!(state.as_str(), "empty" | "loading" | "error" | "nomatch") && !several)
    {
        look.picked.set(Some(
            if is("flagged") || is("decline") {
                "karim"
            } else {
                "amina"
            }
            .into(),
        ));
    }
    if is("notsaved") {
        look.failed.set(Some((Standing::Waiting, "D-500".into())));
    }
    let nassim = || wameedh_supa::people::FoundPerson {
        id: "nassim".into(),
        name: "Nassim Brahimi".into(),
        username: Some("nassim.b".into()),
        ..Default::default()
    };
    if is("added") {
        look.added.set(Some(nassim().name));
    }
    if matches!(
        state.as_str(),
        "add" | "addfound" | "addpicked" | "addform" | "addalready"
    ) {
        let s = state.clone();
        Effect::new(move |_| {
            look.add.show();
            match s.as_str() {
                "addfound" => {
                    look.add.finder.words.set("nas".into());
                    look.add.finder.found.set(vec![nassim()]);
                }
                "add" => {}
                _ => look.add.person.set(Some(nassim())),
            }
            look.add.filling.set(s == "addform");
            look.add
                .failed
                .set((s == "addalready").then(|| "D-409".into()));
        });
    }
    if matches!(
        state.as_str(),
        "table" | "tablenone" | "tableempty" | "filter" | "filtered"
    ) {
        use crate::screens::applications_table::joined;
        look.table.set(!state.starts_with("filter"));
        if state != "tableempty" {
            let level = if is("tablenone") {
                "M2".to_string()
            } else {
                joined(&["L1", "L2", "L3"])
            };
            look.conditions.set(vec![
                Condition::new(0, "before", if pc { "is" } else { "one_of" }, "never"),
                Condition::new(1, "level", "one_of", &level),
            ]);
        }
        if is("table") {
            look.several.set(Some(first[..3].to_vec()));
        }
        if is("filter") {
            Effect::new(move |_| look.filter_open.set(true));
        }
    }
    if is("decline") {
        look.declining.set(vec!["karim".into()]);
        Effect::new(move |_| look.decline_open.set(true));
    }
    let shown = match state.as_str() {
        "loading" => ApplicationsState::Loading,
        "error" => ApplicationsState::Error("D-503".into()),
        _ => ApplicationsState::Ready(all),
    };
    let nothing = Callback::new(|_: ()| ());
    let acts = Acts {
        on_decide: Callback::new(|_| ()),
        on_note: Callback::new(|_| ()),
        on_file: Callback::new(|_| ()),
        on_add: Callback::new(|_| ()),
        on_retry: nothing,
        on_email: Callback::new(|_| ()),
        on_message: Callback::new(|_| ()),
        on_results: nothing,
        on_back: nothing,
    };
    let offline = is("offline");
    let screen = view! {
        <Applications state=Signal::stored(shown) look=look acts=acts offline=Signal::stored(offline)
            loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) phone=!pc />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::CheckIn])
            selected=RwSignal::new("workshop-management")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn who(name: &str, level: &str, at: &str, status: Standing, flagged: bool) -> Applicant {
        Applicant {
            id: name.into(),
            name: name.into(),
            level: Some(level.into()),
            sent_at: at.into(),
            status,
            flagged,
            ..Default::default()
        }
    }

    #[test]
    fn says_if_they_are_free() {
        let person = |free: Value| -> Applicant {
            serde_json::from_value(json!({
                "id": "a", "person": "p", "name": "Amina", "sent_at": "2026-12-04T21:14", "free": free }))
            .unwrap()
        };
        let said = |free| free_row(Lang::En, &person(free));
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let one = said(json!([{ "day": "2026-12-08", "starts": "14:00" }])).unwrap();
        assert_eq!(plain(one.0), "Free on Tue 8 Dec, 14:00");
        assert_eq!(plain(one.1), "Yes, no class then");
        let two = json!([
            { "day": "2026-12-08", "starts": "14:00", "busy": "class", "until": "15:30" },
            { "day": "2026-12-10", "starts": "14:00" }]);
        let two = said(two).unwrap();
        assert_eq!(plain(two.0), "Free for the 2 sessions");
        assert_eq!(plain(two.1), "Tue 8 Dec, 14:00: class until 15:30");
        assert_eq!(said(json!([])), None);
    }

    #[test]
    fn says_if_they_came_before() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let past = |name: &str, held, came, justified| Past {
            name: name.into(),
            year: Some(2026),
            held,
            came,
            justified,
        };
        let mut p = who("K", "L2", "2026-12-06T19:40", Standing::Sent, false);
        p.past = vec![past("Arduino", 2, 2, 0), past("Old", 0, 0, 0)];
        assert_eq!(
            before_lines(Lang::En, &p)
                .into_iter()
                .map(plain)
                .collect::<Vec<_>>(),
            ["Arduino: came to 2 of 2", "Old"]
        );
        assert_eq!(never_came(Lang::En, &p), None);
        p.past = vec![past("PCB", 1, 0, 0), past("Python", 3, 0, 1)];
        assert_eq!(
            never_came(Lang::En, &p).map(plain).as_deref(),
            Some("Accepted twice in 2026, came to neither")
        );
        // With a reason each time, or another year: nothing to say.
        p.past = vec![past("PCB", 1, 0, 1)];
        assert_eq!(never_came(Lang::En, &p), None);
        p.past = vec![Past {
            year: Some(2025),
            ..past("PCB", 1, 0, 0)
        }];
        assert_eq!(never_came(Lang::En, &p), None);
    }

    #[test]
    fn the_flagged_ones_are_last_in_every_order() {
        let all = [
            who("Karim", "L2", "2026-12-04T08:00", Standing::Sent, true),
            who("Rayan", "L3", "2026-12-04T22:02", Standing::Sent, false),
            who("Amina", "L3", "2026-12-04T21:14", Standing::Sent, false),
            who("Nour", "L2", "2026-12-05T11:47", Standing::Accepted, false),
        ];
        let names = |s: &str, l: &str, o: &str| {
            listed(&all, s, l, o)
                .into_iter()
                .map(|p| p.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names("sent", "", ""), ["Amina", "Rayan", "Karim"]);
        assert_eq!(names("sent", "", "newest"), ["Rayan", "Amina", "Karim"]);
        assert_eq!(names("", "L2", "name"), ["Nour", "Karim"]);
    }

    #[test]
    fn a_grid_says_one_line_per_answered_row() {
        let w = |en: &str| Words {
            en: en.into(),
            ..Default::default()
        };
        let mut q = FormQuestion {
            id: "q".into(),
            kind: "choice_grid".into(),
            ..Default::default()
        };
        q.settings.rows = vec![w("Session 1"), w("Session 2")];
        q.settings.columns = vec![w("Morning"), w("Afternoon")];
        let mut p = who("Amina", "L3", "2026-12-04T21:14", Standing::Sent, false);
        p.answers.insert("q".into(), json!([["1"], []]));
        let said = answer_text(Lang::En, &q, &p).unwrap();
        assert_eq!(
            said.replace(['\u{2068}', '\u{2069}'], ""),
            "Session 1: Afternoon"
        );
        p.answers.insert("q".into(), json!([[], []]));
        assert_eq!(answer_text(Lang::En, &q, &p), None);
    }
}
