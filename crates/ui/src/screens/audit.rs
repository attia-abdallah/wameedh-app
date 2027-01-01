//! P0.39 Audit log (PC 34:5068, phone 135:24654; loading 135:24035, empty filter
//! 135:24269, error 135:24462, entry 135:24705): the newest entries of the append-only
//! log (vision 17.4), for the audit_log power. Each entry is a kind and the names it
//! needs; the sentence is written here in the reader's language. PC: the table with the
//! picked entry beside it; phone: a list, an entry opens its own page.
//!
//! The filters are Figma's five (Powers, Attendance overrides, Certificates, Write-offs,
//! Bans), each opening the choice menu with its kinds; picking kinds in several filters
//! shows any of them. What was done to several people in one go (23 certificates confirmed)
//! is one line with how many.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{AuditEntry, Catalogue};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, SkeletonRow, StateBlock};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::people::{Filter, title_name};
use crate::shared::load::{Load, load_error};
use wameedh_words::note::badge_name;

pub type AuditState = Load<Vec<AuditEntry>>;

/// Each filter: its label key, and its choices (value, label key, the kinds it keeps).
/// One choice of a filter: its value, its label key, the kinds it keeps.
type Choice = (&'static str, &'static str, &'static [&'static str]);

const FILTERS: [(&str, &[Choice]); 5] = [
    (
        "audit-filter-powers",
        &[
            (
                "titles",
                "audit-opt-titles",
                &["title_given", "title_taken"],
            ),
            (
                "powers",
                "audit-opt-powers",
                &["power_given", "power_changed", "power_taken"],
            ),
            (
                "editor",
                "audit-opt-editor",
                &[
                    "title_created",
                    "title_edited",
                    "title_deleted",
                    "title_powers",
                ],
            ),
        ],
    ),
    (
        "audit-filter-attendance",
        &[
            ("present", "audit-opt-present", &["marked_present"]),
            (
                "absent",
                "audit-opt-absent",
                &["marked_absent", "marked_justified"],
            ),
            ("undone", "audit-opt-undone", &["checkin_undone"]),
        ],
    ),
    (
        "audit-filter-certificates",
        &[
            (
                "confirmed",
                "audit-opt-cert-confirmed",
                &["certificate_confirmed"],
            ),
            (
                "changed",
                "audit-opt-cert-changed",
                &[
                    "certificate_changed",
                    "certificate_added",
                    "certificate_withdrawn",
                ],
            ),
        ],
    ),
    (
        "audit-filter-writeoffs",
        &[("written", "audit-opt-written", &["written_off"])],
    ),
    (
        "audit-filter-bans",
        &[
            (
                "suspended",
                "audit-opt-suspended",
                &["suspended", "suspension_ended"],
            ),
            ("banned", "audit-opt-banned", &["banned"]),
            (
                "closed",
                "audit-opt-closed",
                &["account_closed", "account_reopened"],
            ),
        ],
    ),
];

/// "View and edit", "View", "Edit", or None when neither.
fn parts(lang: Lang, view: Option<bool>, edit: Option<bool>) -> Option<String> {
    match (view.unwrap_or(false), edit.unwrap_or(false)) {
        (true, true) => Some(t(lang, "audit-view-edit", None)),
        (true, false) => Some(t(lang, "audit-view", None)),
        (false, true) => Some(t(lang, "audit-edit", None)),
        _ => None,
    }
}

fn power_name(lang: Lang, cat: &Catalogue, key: &str) -> String {
    cat.powers
        .iter()
        .find(|p| p.key == key)
        .map(|p| p.name.pick(lang.tag()).to_string())
        .unwrap_or_else(|| key.to_string())
}

fn when(lang: Lang, at: &str) -> String {
    let (day, time) = at.split_once(' ').unwrap_or((at, ""));
    let day = Day::parse(day)
        .map(|d| d.format(lang))
        .unwrap_or_else(|| day.to_string());
    let mut a = FluentArgs::new();
    a.set("day", day);
    a.set("time", time.to_string());
    t(lang, "audit-when", Some(&a))
}

fn show_day(lang: Lang, iso: &str) -> String {
    Day::parse(iso)
        .map(|d| d.format(lang))
        .unwrap_or_else(|| iso.to_string())
}

/// The entry's title, or badge, translated when it is one of the app's own.
pub(crate) fn title_of(lang: Lang, e: &AuditEntry) -> String {
    e.title
        .as_deref()
        .map(|n| match e.kind.starts_with("badge_") {
            true => badge_name(lang, e.builtin.as_deref(), n),
            false => title_name(lang, e.builtin.as_deref(), n),
        })
        .unwrap_or_default()
}

/// The sentence in the What column.
pub fn what(lang: Lang, cat: &Catalogue, e: &AuditEntry) -> String {
    let mut a = FluentArgs::new();
    a.set("person", e.person.clone().unwrap_or_default());
    a.set("title", title_of(lang, e));
    a.set(
        "power",
        e.power
            .as_deref()
            .map(|k| power_name(lang, cat, k))
            .unwrap_or_default(),
    );
    a.set(
        "parts",
        parts(lang, e.view, e.edit).unwrap_or_else(|| t(lang, "audit-nothing", None)),
    );
    a.set(
        "until",
        e.until
            .as_deref()
            .map(|d| show_day(lang, d))
            .unwrap_or_default(),
    );
    a.set("old", e.old_title.clone().unwrap_or_default());
    a.set(
        "years",
        e.year
            .map(|y| format!("{y}\u{2013}{}", y + 1))
            .unwrap_or_default(),
    );
    a.set(
        "question",
        e.question
            .as_ref()
            .map(|w| w.get(lang.tag()).to_string())
            .unwrap_or_default(),
    );
    a.set("count", e.count.unwrap_or(1));
    a.set("who", {
        let mut n = FluentArgs::new();
        n.set("n", e.count.unwrap_or(1));
        e.person
            .clone()
            .unwrap_or_else(|| t(lang, "act-people", Some(&n)))
    });
    a.set("where", {
        let place = e
            .place
            .clone()
            .unwrap_or_else(|| t(lang, "audit-at-none", None));
        match e.session {
            Some(n) => {
                let mut at = FluentArgs::new();
                at.set("place", place);
                at.set("n", n);
                t(lang, "audit-at-session", Some(&at))
            }
            None => place,
        }
    });
    let many = e.count.is_some();
    let removed = e.view.is_none() && e.edit.is_none();
    let key = match e.kind.as_str() {
        "title_given" => "audit-what-title_given",
        "title_taken" => "audit-what-title_taken",
        "power_given" => "audit-what-power_given",
        "power_changed" => "audit-what-power_changed",
        "power_taken" => "audit-what-power_taken",
        "title_created" => "audit-what-title_created",
        "title_edited" if e.old_title.is_some() => "audit-what-title_renamed",
        "title_edited" => "audit-what-title_edited",
        "title_deleted" => "audit-what-title_deleted",
        "title_powers" if removed => "audit-what-title_powers_removed",
        "title_powers" => "audit-what-title_powers",
        "suspended" => "audit-what-suspended",
        "banned" => "audit-what-banned",
        "suspension_ended" => "audit-what-suspension_ended",
        "account_closed" => "audit-what-account_closed",
        "account_reopened" => "audit-what-account_reopened",
        "board_saved" => "audit-what-board_saved",
        "answer_unlocked" => "audit-what-answer_unlocked",
        "star_given" => "audit-what-star_given",
        "star_taken_back" => "audit-what-star_taken_back",
        "badge_given" => "audit-what-badge_given",
        "badge_taken" => "audit-what-badge_taken",
        "badge_created" => "audit-what-badge_created",
        "badge_edited" => "audit-what-badge_edited",
        "badge_deleted" => "audit-what-badge_deleted",
        "star_rules_changed" => "audit-what-star_rules_changed",
        "about_changed" => "audit-what-about_changed",
        "guide_changed" => "audit-what-guide_changed",
        "result_written" => "audit-what-result_written",
        "result_published" => "audit-what-result_published",
        "result_changed" => "audit-what-result_changed",
        "result_deleted" => "audit-what-result_deleted",
        "work_added" => "audit-what-work_added",
        "work_shown" => "audit-what-work_shown",
        "work_hidden" => "audit-what-work_hidden",
        "work_changed" => "audit-what-work_changed",
        "work_deleted" => "audit-what-work_deleted",
        "news_posted" => "audit-what-news_posted",
        "news_changed" => "audit-what-news_changed",
        "news_deleted" => "audit-what-news_deleted",
        "project_made" => "audit-what-project_made",
        "project_changed" => "audit-what-project_changed",
        "project_hidden" => "audit-what-project_hidden",
        "project_shown" => "audit-what-project_shown",
        "project_deleted" => "audit-what-project_deleted",
        "project_joined" => "audit-what-project_joined",
        "project_left" => "audit-what-project_left",
        "project_task_made" => "audit-what-project_task_made",
        "project_task_deleted" => "audit-what-project_task_deleted",
        "components_who" if e.place.is_some() => "audit-what-component_who",
        "components_who" => "audit-what-components_who",
        "recap_template_created" => "audit-what-recap_template_created",
        "recap_template_edited" => "audit-what-recap_template_edited",
        "recap_template_deleted" => "audit-what-recap_template_deleted",
        "recap_edited" => "audit-what-recap_edited",
        "marked_present" => "audit-what-marked_present",
        "marked_absent" => "audit-what-marked_absent",
        "marked_justified" => "audit-what-marked_justified",
        "checkin_undone" => "audit-what-checkin_undone",
        "certificate_confirmed" if many => "audit-what-certificate_confirmed_many",
        "certificate_confirmed" => "audit-what-certificate_confirmed",
        "certificate_changed" => "audit-what-certificate_changed",
        "certificate_added" if many => "audit-what-certificate_added_many",
        "certificate_added" => "audit-what-certificate_added",
        "certificate_withdrawn" => "audit-what-certificate_withdrawn",
        "written_off" => "audit-what-written_off",
        "posts_on" => "audit-what-posts_on",
        "posts_off" => "audit-what-posts_off",
        _ => "audit-what-other",
    };
    let text = t(lang, key, Some(&a));
    if let Some(r) = e.reason.as_deref().filter(|r| !r.is_empty()) {
        let mut b = FluentArgs::new();
        b.set("reason", r.to_string());
        return [text, t(lang, "audit-reason-tail", Some(&b))].sentences();
    }
    text
}

/// The kind's name: the phone row and the entry's heading ("Title given").
fn kind_name(lang: Lang, kind: &str) -> String {
    let key = match kind {
        "title_given" => "audit-kind-title_given",
        "title_taken" => "audit-kind-title_taken",
        "power_given" => "audit-kind-power_given",
        "power_changed" => "audit-kind-power_changed",
        "power_taken" => "audit-kind-power_taken",
        "title_created" => "audit-kind-title_created",
        "title_edited" => "audit-kind-title_edited",
        "title_deleted" => "audit-kind-title_deleted",
        "title_powers" => "audit-kind-title_powers",
        "suspended" => "audit-kind-suspended",
        "banned" => "audit-kind-banned",
        "suspension_ended" => "audit-kind-suspension_ended",
        "account_closed" => "audit-kind-account_closed",
        "account_reopened" => "audit-kind-account_reopened",
        "board_saved" => "audit-kind-board_saved",
        "answer_unlocked" => "audit-kind-answer_unlocked",
        "star_given" => "audit-kind-star_given",
        "star_taken_back" => "audit-kind-star_taken_back",
        "badge_given" => "audit-kind-badge_given",
        "badge_taken" => "audit-kind-badge_taken",
        "badge_created" => "audit-kind-badge_created",
        "badge_edited" => "audit-kind-badge_edited",
        "badge_deleted" => "audit-kind-badge_deleted",
        "star_rules_changed" => "audit-kind-star_rules_changed",
        "about_changed" => "audit-kind-about_changed",
        "guide_changed" => "audit-kind-guide_changed",
        "result_written" => "audit-kind-result_written",
        "result_published" => "audit-kind-result_published",
        "result_changed" => "audit-kind-result_changed",
        "result_deleted" => "audit-kind-result_deleted",
        "work_added" => "audit-kind-work_added",
        "work_shown" => "audit-kind-work_shown",
        "work_hidden" => "audit-kind-work_hidden",
        "work_changed" => "audit-kind-work_changed",
        "work_deleted" => "audit-kind-work_deleted",
        "news_posted" => "audit-kind-news_posted",
        "news_changed" => "audit-kind-news_changed",
        "news_deleted" => "audit-kind-news_deleted",
        "project_made" => "audit-kind-project_made",
        "project_changed" => "audit-kind-project_changed",
        "project_hidden" => "audit-kind-project_hidden",
        "project_shown" => "audit-kind-project_shown",
        "project_deleted" => "audit-kind-project_deleted",
        "project_joined" => "audit-kind-project_joined",
        "project_left" => "audit-kind-project_left",
        "project_task_made" => "audit-kind-project_task_made",
        "project_task_deleted" => "audit-kind-project_task_deleted",
        "components_who" => "audit-kind-components_who",
        "recap_template_created" => "audit-kind-recap_template_created",
        "recap_template_edited" => "audit-kind-recap_template_edited",
        "recap_template_deleted" => "audit-kind-recap_template_deleted",
        "recap_edited" => "audit-kind-recap_edited",
        "marked_present" | "marked_absent" | "marked_justified" => "audit-kind-attendance",
        "checkin_undone" => "audit-kind-checkin_undone",
        "certificate_confirmed" => "audit-kind-certificate_confirmed",
        "certificate_changed" => "audit-kind-certificate_changed",
        "certificate_added" => "audit-kind-certificate_added",
        "certificate_withdrawn" => "audit-kind-certificate_withdrawn",
        "written_off" => "audit-kind-written_off",
        "posts_on" => "audit-kind-posts_on",
        "posts_off" => "audit-kind-posts_off",
        _ => "audit-kind-other",
    };
    t(lang, key, None)
}

/// Old and new value, each left out when there is none.
fn values(lang: Lang, cat: &Catalogue, e: &AuditEntry) -> (Option<String>, Option<String>) {
    let with_power = |p: Option<String>| -> Option<String> {
        p.map(|p| match e.power.as_deref() {
            Some(k) if e.kind == "title_powers" => format!("{}: {p}", power_name(lang, cat, k)),
            _ => p,
        })
    };
    match e.kind.as_str() {
        "title_given" | "badge_given" => (None, Some(title_of(lang, e))),
        "title_taken" | "badge_taken" => (Some(title_of(lang, e)), None),
        "power_given" | "power_changed" | "power_taken" | "title_powers" => (
            with_power(parts(lang, e.old_view, e.old_edit)),
            with_power(parts(lang, e.view, e.edit)),
        ),
        "title_edited" => (
            e.old_title.clone(),
            e.old_title.as_ref().map(|_| title_of(lang, e)),
        ),
        "suspended" => {
            let mut a = FluentArgs::new();
            a.set(
                "until",
                e.until
                    .as_deref()
                    .map(|d| show_day(lang, d))
                    .unwrap_or_default(),
            );
            (None, Some(t(lang, "audit-val-suspended", Some(&a))))
        }
        "banned" => (None, Some(t(lang, "audit-val-banned", None))),
        "suspension_ended" => (None, Some(t(lang, "audit-val-ended", None))),
        "account_closed" => (
            Some(t(lang, "audit-val-open", None)),
            Some(t(lang, "audit-val-closed", None)),
        ),
        "marked_present" | "marked_absent" | "marked_justified" | "checkin_undone" => {
            let said = |s: &Option<String>| {
                s.as_deref().map(|s| {
                    let key = match s {
                        "present" => "dr-present",
                        "absent" => "dr-absent",
                        _ => "dr-justified",
                    };
                    t(lang, key, None)
                })
            };
            (said(&e.was), said(&e.now))
        }
        "certificate_changed" => (e.was.clone(), e.now.clone()),
        "account_reopened" => (
            Some(t(lang, "audit-val-closed", None)),
            Some(t(lang, "audit-val-open", None)),
        ),
        _ => (None, None),
    }
}

/// The picked entry: rows By, For, When, Reason, then Old and New value.
#[component]
fn EntryDetail(
    entry: AuditEntry,
    #[prop(into)] catalogue: Signal<Catalogue>,
    /// The phone page heads its values as headlines (135:24705).
    #[prop(optional)]
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let lang = ui.lang.get();
        let e = entry.clone();
        let (old, new) = values(lang, &catalogue.get(), &e);
        let row = |label: String, value: String| {
            view! {
                <div class="row">
                    <span class="row-text"><span class="row-title t-body">{label}</span></span>
                    <span class="row-value t-body">{value}</span>
                </div>
            }
        };
        let rows = [
            e.by.clone().map(|v| row(t(lang, "audit-by", None), v)),
            e.person.clone().map(|v| row(t(lang, "audit-for", None), v)),
            Some(row(t(lang, "audit-when-label", None), when(lang, &e.at))),
            e.reason
                .clone()
                .filter(|r| !r.is_empty())
                .map(|v| row(t(lang, "audit-reason", None), v)),
        ]
        .into_iter()
        .flatten()
        .collect_view();
        let value = |label: &'static str, v: Option<String>| {
            v.map(|v| view! {
                <section class="audit-value">
                    <h3 class=if phone { "t-headline" } else { "t-label" }>{t(lang, label, None)}</h3>
                    <p class="t-body">{v}</p>
                </section>
            })
        };
        view! {
            <div class="list-card audit-rows">{rows}</div>
            {value("audit-old", old)}
            {value("audit-new", new)}
        }
    }
}

#[component]
pub fn AuditLog(
    #[prop(into)] state: Signal<AuditState>,
    #[prop(into)] catalogue: Signal<Catalogue>,
    phone: bool,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// The debug page opens an entry on a phone.
    #[prop(optional)]
    start_open: Option<i64>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let picks: [RwSignal<String>; 5] = std::array::from_fn(|_| RwSignal::new(String::new()));
    let picked = RwSignal::new(None::<i64>);
    // On a phone, the entry opened as its own page.
    let open = RwSignal::new(start_open);
    let kinds = move || -> Option<Vec<&'static str>> {
        let mut out = Vec::new();
        for (i, (_, opts)) in FILTERS.iter().enumerate() {
            let v = picks[i].get();
            if let Some((_, _, ks)) = opts.iter().find(|(val, _, _)| *val == v) {
                out.extend(ks.iter().copied());
            }
        }
        (!out.is_empty()).then_some(out)
    };
    let shown = Memo::new(move |_| match state.get() {
        AuditState::Ready(list) => {
            let k = kinds();
            Some(
                list.into_iter()
                    .filter(|e| k.as_ref().is_none_or(|k| k.contains(&e.kind.as_str())))
                    .collect::<Vec<_>>(),
            )
        }
        _ => None,
    });
    // PC: the first entry shown is picked, as in Figma.
    Effect::new(move |_| {
        if let Some(list) = shown.get()
            && picked
                .get_untracked()
                .is_none_or(|p| !list.iter().any(|e| e.id == p))
        {
            picked.set(list.first().map(|e| e.id));
        }
    });

    let filter_row = move || {
        let items = FILTERS
            .iter()
            .enumerate()
            .map(|(i, (label, opts))| {
                let options = Signal::derive(move || {
                    let lang = ui.lang.get();
                    opts.iter()
                        .map(|(v, l, _)| (v.to_string(), t(lang, l, None)))
                        .collect::<Vec<_>>()
                });
                view! { <Filter label=tr(label) options=options value=picks[i] phone=phone /> }
            })
            .collect_view();
        view! { <div class="people-filters audit-filters">{items}</div> }
    };
    let note = move || view! { <p class="t-caption audit-note">{tr("audit-note")}</p> };

    let list = move || {
        let lang = ui.lang.get();
        let cat = catalogue.get();
        match state.get() {
            AuditState::Loading => view! {
                {filter_row}
                <div class="powers-skeleton">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            AuditState::Error(code) => load_error(lang, "audit-error", code, on_retry),
            AuditState::Ready(_) => {
                let rows = shown.get().unwrap_or_default();
                if rows.is_empty() {
                    let filtered = kinds().is_some();
                    let (title, body) = if filtered {
                        ("audit-empty-filter", "audit-empty-filter-body")
                    } else {
                        ("audit-empty", "audit-empty-body")
                    };
                    if !filtered {
                        return view! {
                            {filter_row}
                            <StateBlock icon=Icon::Workshop title=t(lang, title, None) body=t(lang, body, None) />
                        }
                        .into_any();
                    }
                    let clear = Callback::new(move |_| picks.iter().for_each(|p| p.set(String::new())));
                    return view! {
                        {filter_row}
                        <StateBlock icon=Icon::Workshop title=t(lang, title, None) body=t(lang, body, None)
                            action=Box::new(move || view! {
                                <Button label=tr("audit-clear") kind=ButtonKind::Secondary on_click=clear />
                            }.into_any()) />
                    }
                    .into_any();
                }
                if phone {
                    let items = rows
                        .into_iter()
                        .map(|e| {
                            let id = e.id;
                            let mut a = FluentArgs::new();
                            a.set("by", e.by.clone().unwrap_or_default());
                            a.set("what", what(lang, &cat, &e).trim_end_matches('.').to_string());
                            a.set("when", when(lang, &e.at));
                            view! {
                                <button type="button" class="row row-button" on:click=move |_| open.set(Some(id))>
                                    <span class="row-text">
                                        <span class="row-title t-body">{kind_name(lang, &e.kind)}</span>
                                        <span class="row-caption t-caption">{t(lang, "audit-phone-line", Some(&a))}</span>
                                    </span>
                                    <IconView icon=Icon::Chevron size=20 />
                                </button>
                            }
                        })
                        .collect_view();
                    // The phone list draws no filters (135:24654).
                    view! { <div class="list-card">{items}</div> {note} }.into_any()
                } else {
                    let items = rows
                        .into_iter()
                        .map(|e| {
                            let id = e.id;
                            view! {
                                <button type="button" class="audit-row"
                                    class:audit-row-on=move || picked.get() == Some(id)
                                    aria-current=move || (picked.get() == Some(id)).then_some("true")
                                    on:click=move |_| picked.set(Some(id))>
                                    <span class="t-label audit-when">{when(lang, &e.at)}</span>
                                    <span class="t-label-regular audit-who">{e.by.clone().unwrap_or_default()}</span>
                                    <span class="t-label-regular audit-what">{what(lang, &cat, &e)}</span>
                                </button>
                            }
                        })
                        .collect_view();
                    view! {
                        {filter_row}
                        <div class="audit-table">
                            <div class="audit-row audit-head t-caption" aria-hidden="true">
                                <span>{tr("audit-col-when")}</span><span>{tr("audit-col-who")}</span><span>{tr("audit-col-what")}</span>
                            </div>
                            {items}
                        </div>
                        {note}
                    }
                    .into_any()
                }
            }
        }
    };

    let entry_by = move |id: Option<i64>| -> Option<AuditEntry> {
        let id = id?;
        match state.get() {
            AuditState::Ready(list) => list.into_iter().find(|e| e.id == id),
            _ => None,
        }
    };
    let side = move || {
        let lang = ui.lang.get();
        entry_by(picked.get()).map(|e| {
            view! {
                <aside class="audit-entry panel-closes">
                    <crate::screens::shell::PanelClose on_close=Callback::new(move |_| picked.set(None)) />
                    <h2 class="t-title">{kind_name(lang, &e.kind)}</h2>
                    <EntryDetail entry=e catalogue=catalogue />
                </aside>
            }
        })
    };

    view! {
        <Show when=move || !(phone && open.get().is_some())
            fallback=move || {
                let lang = ui.lang.get();
                view! {
                    <div class="boards boards-phone">
                        <nav class="auth-nav give-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| open.set(None)) />
                        </nav>
                        {entry_by(open.get()).map(|e| view! {
                            <h1 class="t-large-title boards-title">{kind_name(lang, &e.kind)}</h1>
                            <EntryDetail entry=e catalogue=catalogue phone=true />
                        })}
                    </div>
                }
            }>
            <div class="audit" class:audit-phone=phone
                on:click=move |ev| if !phone && crate::screens::shell::on_empty(&ev) { picked.set(None) }>
                <div class="audit-list">
                    {on_back.map(|cb| view! {
                        <nav class="auth-nav give-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                        </nav>
                    })}
                    <h1 class="t-large-title boards-title">{tr("audit-title")}</h1>
                    {list}
                </div>
                {(!phone).then_some(side)}
            </div>
        </Show>
    }
}

/// Debug page `#audit-{full,loading,empty,error,entry}`: entries like Figma's (34:5068).
#[cfg(debug_assertions)]
#[component]
pub fn AuditPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let entries: Vec<AuditEntry> = serde_json::from_value(serde_json::json!([
        { "id": 5, "at": "2026-12-14 10:12", "kind": "title_given", "by": "Yacine Ouali", "person": "Lina Kaci", "title": "Mentor", "builtin": "mentor" },
        { "id": 4, "at": "2026-12-02 09:40", "kind": "suspended", "by": "abdallah", "person": "Nour Hamidi", "until": "2027-01-03", "reason": "Repeated no-shows at workshops she applied to." },
        { "id": 3, "at": "2026-11-12 18:04", "kind": "power_changed", "by": "abdallah", "person": "Amina Belkacem", "power": "pictures", "old_view": true, "old_edit": false, "view": true, "edit": true },
        { "id": 9, "at": "2026-11-12 18:00", "kind": "certificate_confirmed", "by": "Yacine Ouali", "count": 23, "place": "Embedded Systems" },
        { "id": 8, "at": "2026-11-09 16:12", "kind": "marked_present", "by": "Lina Kaci", "person": "Yacine Ouali", "place": "Embedded Systems", "session": 2, "was": "absent", "now": "present", "reason": "Came after the scan window" },
        { "id": 7, "at": "2026-11-03 11:42", "kind": "written_off", "by": "Ayoub Bensalem", "count": 2, "place": "Arduino Uno", "reason": "Damaged" },
        { "id": 2, "at": "2026-11-03 11:40", "kind": "account_closed", "by": "abdallah", "person": "Rayan Boudiaf", "reason": "Second account, same student ID" },
        { "id": 1, "at": "2026-10-01 09:15", "kind": "title_given", "by": "abdallah", "person": "Amina Belkacem", "title": "Media team", "builtin": "media_team" }
    ]))
    .unwrap();
    let catalogue: Catalogue = serde_json::from_value(serde_json::json!({
        "groups": [],
        "powers": [ { "key": "pictures", "sort": 5, "per_event": true, "grp": "media",
            "name": { "en": "Pictures and tags", "fr": "Photos et tags", "ar": "الصور والوسوم" } } ]
    }))
    .unwrap();
    let st = match state.as_str() {
        "loading" => AuditState::Loading,
        "error" => AuditState::Error("D-503".into()),
        "empty" => AuditState::Ready(vec![]),
        _ => AuditState::Ready(entries),
    };
    let start = match state.as_str() {
        "entry" => Some(3),
        "attendance" => Some(8),
        _ => None,
    };
    let st = StoredValue::new(st);
    let catalogue = StoredValue::new(catalogue);
    let screen = move |phone: bool| {
        match start {
        Some(id) => view! {
            <AuditLog state=Signal::stored(st.get_value()) catalogue=Signal::stored(catalogue.get_value())
                phone=phone on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) start_open=id />
        }
        .into_any(),
        None => view! {
            <AuditLog state=Signal::stored(st.get_value()) catalogue=Signal::stored(catalogue.get_value())
                phone=phone on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
        }
        .into_any(),
    }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_was_done_by_hand() {
        let says = |lang, v: serde_json::Value| {
            let e: AuditEntry = serde_json::from_value(v).unwrap();
            what(lang, &Catalogue::default(), &e).replace(['\u{2068}', '\u{2069}'], "")
        };
        let one = serde_json::json!({ "id": 1, "at": "2026-11-09 16:12", "kind": "marked_present",
            "person": "Yacine Ouali", "place": "Embedded Systems", "session": 2 });
        assert_eq!(
            says(Lang::En, one),
            "Marked Yacine Ouali present at Embedded Systems, session 2"
        );
        let many = serde_json::json!({ "id": 1, "at": "2026-11-09 16:12", "kind": "marked_absent",
            "count": 3, "place": "Embedded Systems", "session": 2 });
        assert_eq!(
            says(Lang::En, many),
            "Marked 3 people absent at Embedded Systems, session 2"
        );
        let off = serde_json::json!({ "id": 1, "at": "2026-11-09 16:12", "kind": "written_off",
            "count": 2, "place": "Arduino Uno", "reason": "Damaged" });
        assert_eq!(
            says(Lang::En, off),
            "Wrote off Arduino Uno: 2. Reason: Damaged"
        );
    }

    #[test]
    fn every_filter_finds_an_entry_the_page_can_say() {
        for k in FILTERS.iter().flat_map(|f| f.1).flat_map(|c| c.2) {
            assert_ne!(
                kind_name(Lang::En, k),
                t(Lang::En, "audit-kind-other", None),
                "{k}"
            );
        }
    }
}
