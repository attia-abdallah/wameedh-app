//! P0.31 Person, the Log tab (PC 73:14156): "Log", then the entries about this person,
//! newest first. Each says what happened from the person's side ("Media power given,
//! club-wide"), a reason when there is one, who did it and the day, then the app admin's
//! note under a line on the leading edge, or "Add a note" (R17: notes are the app
//! admin's alone). The other column says so: "Notes on log entries: app admin only."
//!
//! Also here: "Doesn't want to appear in posts" asks for a reason when switched on
//! (174:79936, phone 174:80678), and the line under Filled by admins once it is on
//! ("Since Tue 8 Dec. Told the media team…. Set by Rania Saidi from Media", 174:80140).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{AdminField, AuditEntry, Catalogue};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, SectionHeader, Sheet, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::people::title_name;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LogState {
    Loading,
    Error(String),
    Ready(Vec<AuditEntry>),
}

fn power_name(lang: Lang, cat: &Catalogue, key: &str) -> String {
    cat.powers
        .iter()
        .find(|p| p.key == key)
        .map(|p| p.name.pick(lang.tag()).to_string())
        .unwrap_or_else(|| key.to_string())
}

/// "View and edit", "View", "Edit".
fn parts(lang: Lang, view: Option<bool>, edit: Option<bool>) -> String {
    match (view.unwrap_or(false), edit.unwrap_or(false)) {
        (true, true) => t(lang, "audit-view-edit", None),
        (true, false) => t(lang, "audit-view", None),
        _ => t(lang, "audit-edit", None),
    }
}

/// What happened, from the person's side: "Media power given, club-wide".
pub fn headline(lang: Lang, cat: &Catalogue, e: &AuditEntry) -> String {
    let mut a = FluentArgs::new();
    a.set(
        "title",
        e.title
            .as_deref()
            .map(|n| title_name(lang, e.builtin.as_deref(), n))
            .unwrap_or_default(),
    );
    a.set(
        "power",
        e.power
            .as_deref()
            .map(|k| power_name(lang, cat, k))
            .unwrap_or_default(),
    );
    a.set("parts", parts(lang, e.view, e.edit));
    a.set(
        "until",
        e.until
            .as_deref()
            .and_then(Day::parse)
            .map(|d| d.format(lang))
            .unwrap_or_default(),
    );
    a.set(
        "question",
        e.question
            .as_ref()
            .map(|w| w.get(lang.tag()).to_string())
            .unwrap_or_default(),
    );
    let key = match e.kind.as_str() {
        "title_given" => "plog-title_given",
        "title_taken" => "plog-title_taken",
        "power_given" if e.event == Some(true) => "plog-power_given_event",
        "power_given" => "plog-power_given",
        "power_changed" => "plog-power_changed",
        "power_taken" => "plog-power_taken",
        "suspended" => "plog-suspended",
        "banned" => "plog-banned",
        "suspension_ended" => "plog-suspension_ended",
        "account_closed" => "plog-account_closed",
        "account_reopened" => "plog-account_reopened",
        "answer_unlocked" => "plog-answer_unlocked",
        "star_given" => "plog-star_given",
        "star_taken_back" => "plog-star_taken_back",
        "posts_on" => "plog-posts_on",
        "posts_off" => "plog-posts_off",
        _ => "plog-other",
    };
    t(lang, key, Some(&a))
}

/// "abdallah, 1 Oct 2026".
fn by_line(lang: Lang, e: &AuditEntry) -> String {
    let day = e.at.split(' ').next().unwrap_or_default();
    let day = Day::parse(day)
        .map(|d| d.format(lang))
        .unwrap_or_else(|| day.to_string());
    match &e.by {
        // The name isolated, so a Latin name keeps its place in Arabic.
        Some(by) => format!(
            "\u{2068}{by}\u{2069}{} {day}",
            if lang == Lang::Ar { "،" } else { "," }
        ),
        None => day,
    }
}

/// The Log tab's two columns.
#[component]
pub fn PersonLog(
    #[prop(into)] state: Signal<LogState>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    /// The app admin: notes show, with Add a note.
    #[prop(into)]
    notes: Signal<bool>,
    /// Add or change the note on an entry: (entry, the note so far).
    on_note: Callback<(i64, String)>,
    on_retry: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            LogState::Loading => view! {
                <div class="plog-list">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            LogState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "plog-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            LogState::Ready(list) if list.is_empty() => {
                view! { <p class="person-empty t-body">{t(lang, "plog-empty", None)}</p> }.into_any()
            }
            LogState::Ready(list) => {
                let cat = catalogue.get();
                let admin = notes.get();
                let rows = list
                    .into_iter()
                    .map(|e| {
                        let reason = e.reason.clone().filter(|r| !r.is_empty()).map(|r| {
                            let mut a = FluentArgs::new();
                            a.set("reason", r);
                            view! { <p class="plog-reason t-caption">{t(lang, "plog-reason", Some(&a))}</p> }
                        });
                        let (id, note) = (e.id, e.note.clone());
                        let end = admin.then(|| match note.clone() {
                            Some(n) => view! {
                                <button type="button" class="plog-note t-label-regular"
                                    on:click=move |_| on_note.run((id, n.clone()))><span dir="auto">{note.clone()}</span></button>
                            }
                            .into_any(),
                            None => view! {
                                <button type="button" class="plog-add t-label"
                                    on:click=move |_| on_note.run((id, String::new()))>{t(lang, "plog-add-note", None)}</button>
                            }
                            .into_any(),
                        });
                        view! {
                            <div class="plog-entry">
                                <p class="t-body-strong plog-what">{headline(lang, &cat, &e)}</p>
                                {reason}
                                <p class="plog-by t-caption">{by_line(lang, &e)}</p>
                                {end}
                            </div>
                        }
                    })
                    .collect_view();
                view! { <div class="plog-list">{rows}</div> }.into_any()
            }
        }
    };
    view! {
        <div class="person-columns plog" class:plog-phone=phone>
            <section class="person-column">
                <SectionHeader title=tr("person-tab-log") />
                {body}
            </section>
            {(!phone).then(|| view! {
                <section class="person-column">
                    <p class="plog-only t-caption">{tr("plog-only-admin")}</p>
                </section>
            })}
        </div>
    }
}

/// The app admin's note on one entry (R17): add, change, or empty it to remove it.
#[component]
pub fn LogNoteSheet(
    open: RwSignal<bool>,
    /// The note so far ("" for a new one).
    #[prop(into)]
    start: Signal<String>,
    #[prop(into)] busy: Signal<bool>,
    on_save: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let note = RwSignal::new(String::new());
    Effect::new(move |_| {
        if open.get() {
            note.set(start.get_untracked());
        }
    });
    let title = Signal::derive(move || {
        let k = if start.get().is_empty() {
            "plog-add-note"
        } else {
            "plog-change-note"
        };
        t(ui.lang.get(), k, None)
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("plog-save") busy=busy
                    on_click=Callback::new(move |_| on_save.run(note.get_untracked().trim().to_string())) />
            }.into_any())>
            <TextField label=tr("plog-note") value=note autocomplete="off" />
        </Sheet>
    }
}

/// "Amina doesn't want to appear in posts": the reason, kept in the log (174:79936).
#[component]
pub fn PostsReasonSheet(
    open: RwSignal<bool>,
    /// The person's first name.
    #[prop(into)]
    first: Signal<String>,
    #[prop(into)] busy: Signal<bool>,
    on_save: Callback<String>,
    on_cancel: Callback<()>,
    #[prop(optional)] start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let reason = RwSignal::new(start.unwrap_or_default().to_string());
    let tried = RwSignal::new(false);
    Effect::new(move |_| {
        if open.get() && start.is_none() {
            reason.set(String::new());
            tried.set(false);
        }
    });
    let error = Signal::derive(move || {
        (tried.get() && reason.with(|r| r.trim().is_empty()))
            .then(|| t(ui.lang.get(), "posts-reason-missing", None))
    });
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("first", first.get());
        t(ui.lang.get(), "posts-title", Some(&a))
    });
    let save = Callback::new(move |_| {
        tried.set(true);
        let r = reason.get_untracked().trim().to_string();
        if !r.is_empty() {
            on_save.run(r);
        }
    });
    // Closing the sheet any other way than Save leaves the switch off.
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if was == Some(true) && !now && !busy.get_untracked() {
            on_cancel.run(());
        }
        now
    });
    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("plog-save") busy=busy on_click=save />
            }.into_any())>
            <TextField label=tr("posts-reason") value=reason error=error autocomplete="off" />
        </Sheet>
    }
}

/// Under Filled by admins, once "Doesn't want to appear in posts" is on:
/// "Since Tue 8 Dec. Told the media team…. Set by Rania Saidi from Media".
pub fn posts_line(lang: Lang, f: &AdminField, this_year: i32) -> Option<String> {
    if f.value.as_ref().and_then(|v| v.as_bool()) != Some(true) {
        return None;
    }
    let mut out = Vec::new();
    if let Some(d) = f.since.as_deref().and_then(Day::parse) {
        let day = if d.year == this_year {
            d.short_with_weekday(lang)
        } else {
            d.format_with_weekday(lang)
        };
        let mut a = FluentArgs::new();
        a.set("day", day);
        out.push(t(lang, "posts-since", Some(&a)));
    }
    if let Some(r) = f.reason.as_deref().filter(|r| !r.is_empty()) {
        let r = r.trim_end_matches('.');
        out.push(format!("{r}."));
    }
    if let Some(by) = &f.set_by {
        let mut a = FluentArgs::new();
        a.set("who", by.clone());
        let k = if f.via_media == Some(true) {
            "posts-set-by-media"
        } else {
            "posts-set-by"
        };
        out.push(t(lang, k, Some(&a)));
    }
    (!out.is_empty()).then(|| out.join(" "))
}
