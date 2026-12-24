//! P1.22 Workshop management (PC 453:43182, phone 59:4226; redrawn 16 Dec from "In
//! preparation", which the sidebar renamed on 12 Dec): New workshop for the workshops
//! power, the drafts I work on with how many of their 8 parts are filled (the one part
//! left is named), then the preparation tickets my powers cover (they come with the
//! tickets' migration). States: full, empty, loading, error. Since 23 Dec (abdallah) the
//! published workshops stay there too: the next session and how many applied; once done,
//! they can be archived. The archive is its own page, opened from their heading. What can be
//! done to a workshop is in the ⋯ at the end of its row (`workshop_options`).
//!
//! P1.11 New workshop (PC 57:3323, phone 457:30056): a dialog with the name only. States:
//! creating, no name, name taken (D-409), not created.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::workshops::{Draft, Management, MyTicket, PublishedRow};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SectionHeader, Sheet, SkeletonRow,
    StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::workshop_options::{
    Changed, DeleteQuestion, OptionActions, Optioned, WorkshopOptions, changed_note,
};
use crate::shared::load::{Load, load_error};
use wameedh_core::Lang;

pub type WmState = Load<Management>;

/// A workshop just deleted, a draft (838:1316) or a posted one. It leaves the list at once;
/// the database deletes it when Undo is over, so closing the app before that keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletedDraft {
    pub id: String,
    pub name: String,
    pub step: DeleteStep,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeleteStep {
    /// "Embedded Systems deleted. Undo", for 6 seconds.
    Undo,
    /// Undo is over.
    Gone,
    Failed(ErrorCode),
}

/// The New workshop dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NewState {
    Typing,
    Creating,
    NoName,
    Taken,
    Failed(ErrorCode),
}

/// "Draft. 7 of 8 parts filled. Artwork missing".
pub fn draft_line(lang: Lang, d: &Draft) -> String {
    let mut a = FluentArgs::new();
    a.set("filled", d.filled());
    let mut line = t(lang, "wm-draft-line", Some(&a));
    if let Some(part) = d.last_missing() {
        line.push('.');
        line.push(' ');
        line.push_str(&t(lang, &format!("wm-missing-{part}"), None));
    }
    line
}

/// "Next session Tue 8 Dec, 14:00. 24 people applied", or "Ended Sat 28 Nov. …".
pub fn published_line(lang: Lang, w: &PublishedRow) -> String {
    let day = |d: &Option<String>| {
        d.as_deref()
            .and_then(wameedh_core::date::Day::parse)
            .map(|d| d.short_with_weekday(lang))
    };
    let mut a = FluentArgs::new();
    let when = if w.done {
        day(&w.last).map(|d| {
            a.set("day", d);
            t(lang, "wm-ended", Some(&a))
        })
    } else {
        day(&w.next).map(|d| {
            a.set(
                "day",
                match &w.starts {
                    Some(at) => format!("{d}{} {at}", if lang == Lang::Ar { "،" } else { "," }),
                    None => d,
                },
            );
            t(lang, "wm-next", Some(&a))
        })
    };
    a.set("n", w.applied);
    let applied = (w.applied > 0).then(|| t(lang, "wm-applied", Some(&a)));
    let hidden = (w.done && w.hidden_from_past).then(|| t(lang, "wm-hidden", None));
    if when.is_none() && applied.is_none() && hidden.is_none() {
        return t(lang, "wm-no-days", None);
    }
    [when, applied, hidden]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .sentences()
}

/// "Asked by Mahdi Haddad, Fri 4 Dec. Starts Mon 14 Dec".
pub fn ticket_line(lang: Lang, k: &MyTicket) -> String {
    let day = |d: &str| {
        wameedh_core::date::Day::parse(d)
            .map(|d| d.short_with_weekday(lang))
            .unwrap_or_default()
    };
    let mut a = FluentArgs::new();
    a.set("day", day(&k.at));
    let asked = match &k.by {
        Some(by) => {
            a.set("by", by.clone());
            t(lang, "wm-asked-by", Some(&a))
        }
        None => t(lang, "wm-asked", Some(&a)),
    };
    match &k.starts {
        Some(s) => {
            let mut x = FluentArgs::new();
            x.set("day", day(s));
            format!("{asked}. {}", t(lang, "wm-starts", Some(&x)))
        }
        None => asked,
    }
}

#[component]
pub fn WorkshopManagement(
    #[prop(into)] state: Signal<WmState>,
    phone: bool,
    on_new: Callback<()>,
    on_open: Callback<String>,
    /// A ticket: opens the workshop at its missing part.
    on_ticket: Callback<MyTicket>,
    /// What each workshop's ⋯ does.
    actions: OptionActions,
    on_retry: Callback<()>,
    #[prop(into)] deleted: Signal<Option<DeletedDraft>>,
    on_undo: Callback<()>,
    /// The archive's page is open.
    archive_open: RwSignal<bool>,
    #[prop(into)] changed: Signal<Option<Changed>>,
    /// The debug pages open this workshop's menu.
    #[prop(default = None)]
    menu_shown: Option<&'static str>,
    #[prop(optional)] on_back: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let asking = RwSignal::new(None::<Optioned>);
    // One workshop: tap it to open it, ⋯ for the rest.
    let row = move |of: Optioned, line: String| {
        let id = of.id.clone();
        let shown = menu_shown == Some(of.id.as_str());
        let has_more = !of.does().is_empty();
        view! {
            <div class="wo-row" class:wo-row-more=has_more>
                <ListRow title=of.name.clone() caption=line
                    end=if has_more { RowEnd::Nothing } else { RowEnd::Chevron }
                    on_click=Callback::new(move |_| on_open.run(id.clone())) />
                <WorkshopOptions of=of phone=phone actions=actions asking=asking shown=shown />
            </div>
        }
    };
    // The button shows while loading too (Figma); the list says whether it may.
    let can_create = move || match state.get() {
        WmState::Ready(m) => m.can_create,
        _ => true,
    };
    let new_button =
        move || can_create().then(|| view! { <Button label=tr("wm-new") on_click=on_new /> });
    let body = move || {
        let lang = ui.lang.get();
        let mut now = state.get();
        if let WmState::Ready(m) = &mut now
            && let Some(d) = deleted.get()
            && !matches!(d.step, DeleteStep::Failed(_))
        {
            m.drafts.retain(|x| x.id != d.id);
            m.published.retain(|x| x.id != d.id);
            m.archive.retain(|x| x.id != d.id);
        }
        match now {
            WmState::Loading => view! {
                <div class="wm-loading">{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            WmState::Error(code) => load_error(lang, "wm-error", code, on_retry),
            WmState::Ready(m) if archive_open.get() => {
                if m.archive.is_empty() {
                    return view! {
                        <StateBlock icon=Icon::Workshop title=tr("wm-archive-empty") body=tr("wm-archive-empty-body") />
                    }
                    .into_any();
                }
                let rows = m
                    .archive
                    .into_iter()
                    .map(|w| row(Optioned::published(&w, true), published_line(lang, &w)))
                    .collect::<Vec<_>>();
                view! { <ListCard>{rows}</ListCard> }.into_any()
            }
            WmState::Ready(m) if m.drafts.is_empty() && m.tickets.is_empty() && m.published.is_empty() && m.archive.is_empty() => view! {
                <StateBlock icon=Icon::Workshop title=tr("wm-empty") body=tr("wm-empty-body") />
            }
            .into_any(),
            WmState::Ready(m) => {
                let archived = m.archive.len() as u32;
                let archive_label = Signal::derive(move || {
                    let mut a = FluentArgs::new();
                    a.set("n", archived);
                    t(ui.lang.get(), "wm-archive-n", Some(&a))
                });
                let published = m
                    .published
                    .into_iter()
                    .map(|w| row(Optioned::published(&w, false), published_line(lang, &w)))
                    .collect::<Vec<_>>();
                let tickets = m
                    .tickets
                    .into_iter()
                    .map(|k| {
                        let mut a = FluentArgs::new();
                        a.set("name", k.name.clone());
                        a.set("part", t(lang, &format!("we-part-{}", k.part), None));
                        view! {
                            <ListRow title=t(lang, "wm-ticket", Some(&a)) caption=ticket_line(lang, &k)
                                end=RowEnd::Chevron on_click=Callback::new(move |_| on_ticket.run(k.clone())) />
                        }
                    })
                    .collect::<Vec<_>>();
                let rows = m
                    .drafts
                    .into_iter()
                    .map(|d| row(Optioned::draft(&d), draft_line(lang, &d)))
                    .collect::<Vec<_>>();
                view! {
                    {(!rows.is_empty()).then(|| view! {
                        <section class="wm-section">
                            <SectionHeader title=tr("wm-prep") />
                            <ListCard>{rows}</ListCard>
                        </section>
                    })}
                    {(!published.is_empty() || archived > 0).then(|| view! {
                        <section class="wm-section">
                            {if archived > 0 {
                                view! {
                                    <SectionHeader title=tr("wm-published") action=archive_label opens=true
                                        on_action=Callback::new(move |_| archive_open.set(true)) />
                                }.into_any()
                            } else {
                                view! { <SectionHeader title=tr("wm-published") /> }.into_any()
                            }}
                            {if published.is_empty() {
                                view! { <p class="t-body wm-none">{t(lang, "wm-published-none", None)}</p> }.into_any()
                            } else {
                                view! { <ListCard>{published}</ListCard> }.into_any()
                            }}
                        </section>
                    })}
                    {(!tickets.is_empty()).then(|| view! {
                        <section class="wm-section">
                            <SectionHeader title=tr("wm-tickets") />
                            <ListCard>{tickets}</ListCard>
                        </section>
                    })}
                }
                .into_any()
            }
        }
    };
    let note = move || {
        let lang = ui.lang.get();
        let d = deleted.get()?;
        let mut a = FluentArgs::new();
        a.set("name", d.name);
        match d.step {
            DeleteStep::Undo => Some(
                view! {
                    <p class="form-message form-message-success t-label-regular" role="status">
                        <IconView icon=Icon::Check size=18 />
                        <span>
                            {t(lang, "wm-deleted", Some(&a))}" "
                            <button type="button" class="message-action" on:click=move |_| on_undo.run(())>
                                {t(lang, "settings-undo", None)}
                            </button>
                        </span>
                    </p>
                }
                .into_any(),
            ),
            DeleteStep::Gone => None,
            DeleteStep::Failed(code) => {
                a.set("code", code.as_str());
                Some(
                    view! {
                        <p class="form-message form-message-error t-label-regular" role="alert">
                            <IconView icon=Icon::Alert size=18 />
                            <span>{t(lang, "wm-delete-failed", Some(&a))}</span>
                        </p>
                    }
                    .into_any(),
                )
            }
        }
    };
    let change_note = move || {
        changed
            .get()
            .map(|d| changed_note(ui.lang.get(), d, actions.on_change))
    };
    let back = Callback::new(move |_| {
        if archive_open.get_untracked() {
            archive_open.set(false);
        } else if let Some(cb) = on_back {
            cb.run(());
        }
    });
    let title = Signal::derive(move || {
        let key = if archive_open.get() {
            "wm-archive"
        } else {
            "tool-workshops"
        };
        t(ui.lang.get(), key, None)
    });
    view! {
        <div class="wm" class:wm-phone=phone>
            {(phone && on_back.is_some()).then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                </nav>
            })}
            <div class="wm-head">
                {move || (!phone && archive_open.get()).then(|| view! {
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                })}
                <h1 class="t-large-title">{title}</h1>
                {move || (!phone && !archive_open.get()).then(new_button)}
            </div>
            {note}
            {change_note}
            {move || (phone && !archive_open.get()).then(new_button)}
            {body}
        </div>
        <DeleteQuestion asking=asking on_delete=actions.on_delete />
    }
}

/// P1.11 New workshop: the name, then Create draft.
#[component]
pub fn NewWorkshopSheet(
    open: RwSignal<bool>,
    state: RwSignal<NewState>,
    name: RwSignal<String>,
    /// The trimmed name.
    on_create: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let create = Callback::new(move |_| {
        if state.get_untracked() == NewState::Creating {
            return;
        }
        let n = name.get_untracked().trim().to_string();
        if n.is_empty() {
            state.set(NewState::NoName);
        } else {
            on_create.run(n);
        }
    });
    // Typing clears a field error.
    Effect::new(move |was: Option<String>| {
        let now = name.get();
        if was.is_some_and(|w| w != now)
            && matches!(state.get_untracked(), NewState::NoName | NewState::Taken)
        {
            state.set(NewState::Typing);
        }
        now
    });
    let field_error = Signal::derive(move || match state.get() {
        NewState::NoName => Some(t(ui.lang.get(), "nw-no-name", None)),
        NewState::Taken => Some(t(ui.lang.get(), "nw-taken", None)),
        _ => None,
    });
    let banner = move || match state.get() {
        NewState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code.as_str());
            Some(view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "nw-failed", Some(&a))}</span>
                </p>
            })
        }
        _ => None,
    };
    view! {
        <Sheet open=open title=tr("wm-new") form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("nw-create") busy=Signal::derive(move || state.get() == NewState::Creating)
                    on_click=create />
            }.into_any())>
            {banner}
            <form class="nw-form" on:submit=move |ev| { ev.prevent_default(); create.run(()) }>
                <TextField label=tr("nw-name") value=name error=field_error autocomplete="off" />
            </form>
            <p class="t-body">{tr("nw-body")}</p>
        </Sheet>
    }
}

/// The debug pages `#wm-<full|empty|loading|error|deleted|deletefailed>` and
/// `#nw-<full|creating|noname|taken|error>`, Figma's drafts and names.
#[cfg(debug_assertions)]
#[component]
pub fn WorkshopManagementPreview(screen: &'static str, state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    use crate::screens::workshop_options::Change;
    let nothing = OptionActions {
        on_send: Callback::new(|_| ()),
        on_change: Callback::new(|_| ()),
        on_delete: Callback::new(|_| ()),
    };
    let m: Management = serde_json::from_value(serde_json::json!({
        "can_create": true,
        "drafts": [
            { "id": "a", "name": "Python for engineers", "missing": ["artwork"], "can_send": true },
            { "id": "b", "name": "Git and the terminal",
              "can_send": true,
              "missing": ["basics", "artwork", "audience", "sessions", "seats", "form"] }
        ],
        "published": [
            { "id": "e", "name": "Embedded Systems", "next": "2026-12-08", "starts": "14:00",
              "last": "2026-12-13", "applied": 24, "can_archive": true },
            { "id": "f", "name": "Arduino first steps", "done": true, "last": "2026-11-28",
              "applied": 31, "can_archive": true }
        ],
        "archive": [
            { "id": "g", "name": "PCB design in KiCad", "done": true, "last": "2026-11-14", "applied": 40, "can_archive": true },
            { "id": "h", "name": "Soldering for beginners", "done": true, "last": "2026-10-31", "applied": 52, "hidden_from_past": true, "can_archive": true },
            { "id": "i", "name": "Linux install party", "done": true, "last": "2026-10-17", "applied": 1, "can_archive": true }
        ],
        "tickets": [
            { "workshop": "a", "name": "Python for engineers", "part": "artwork", "by": "Mahdi Haddad",
              "at": "2026-12-04", "starts": "2026-12-14" },
            { "workshop": "e", "name": "Embedded Systems", "part": "artwork", "by": "Lina Kaci",
              "at": "2026-12-03", "starts": "2026-12-08" },
            { "workshop": "b", "name": "Git and the terminal", "part": "artwork", "by": "Mahdi Haddad", "at": "2026-12-07" }
        ]
    }))
    .unwrap_or_default();
    let wm = match (screen, state.as_str()) {
        ("wm", "loading") => WmState::Loading,
        ("wm", "error") => WmState::Error("D-503".into()),
        ("wm", "empty") => WmState::Ready(Management {
            can_create: true,
            ..Default::default()
        }),
        // Nothing was archived yet.
        ("wm", "archiveempty") => WmState::Ready(Management {
            archive: vec![],
            ..m
        }),
        _ => WmState::Ready(m),
    };
    let (nw, typed) = match state.as_str() {
        "creating" => (NewState::Creating, "Git and the terminal"),
        "noname" => (NewState::NoName, ""),
        "taken" => (NewState::Taken, "Embedded Systems"),
        "error" => (NewState::Failed(ErrorCode::D500), "Git and the terminal"),
        _ => (NewState::Typing, "Git and the terminal"),
    };
    let open = RwSignal::new(screen == "nw");
    let nw = RwSignal::new(nw);
    let name = RwSignal::new(typed.to_string());
    let wm = StoredValue::new(wm);
    // `#wm-deleted`, `#wm-deletefailed`.
    let step = match state.as_str() {
        "deleted" => Some(DeleteStep::Undo),
        "deletefailed" => Some(DeleteStep::Failed(ErrorCode::D500)),
        _ => None,
    };
    let deleted = StoredValue::new(step.map(|step| DeletedDraft {
        id: "c".into(),
        name: "Arduino first steps".into(),
        step,
    }));
    // `#wm-archive`, `#wm-archiveempty`; `#wm-archived`, `#wm-archivefailed`, `#wm-hidden`.
    let archive_open = RwSignal::new(matches!(
        state.as_str(),
        "archive" | "archiveempty" | "optionsarchive"
    ));
    let change = match state.as_str() {
        "archived" | "archivefailed" => Some(Change::Archive(true)),
        "hidden" => Some(Change::Past(false)),
        _ => None,
    };
    let just = StoredValue::new(change.map(|change| Changed {
        id: "c".into(),
        name: "Git and GitHub".into(),
        change,
        failed: (state == "archivefailed").then_some(ErrorCode::D500),
    }));
    // `#wm-options`, `#wm-optionsdraft`, `#wm-optionsarchive`: a workshop's menu open.
    let menu = match state.as_str() {
        "options" => Some("f"),
        "optionsdraft" => Some("a"),
        "optionsarchive" => Some("h"),
        _ => None,
    };
    let tickets = crate::screens::part_tickets::TicketsForm::new();
    if screen == "wm" && state == "tickets" {
        tickets.open_draft("Git and the terminal".into());
        tickets.parts.set(
            serde_json::from_value(serde_json::json!([
                { "part": "basics" },
                { "part": "artwork", "sent": [{ "id": "l", "name": "Lina Kaci", "at": "2026-12-04" }] },
                { "part": "audience", "people": [{ "id": "m", "name": "Mahdi Haddad" }] },
                { "part": "sessions", "people": [{ "id": "m", "name": "Mahdi Haddad" }] },
                { "part": "seats", "people": [{ "id": "m", "name": "Mahdi Haddad" }] },
                { "part": "form", "sent": [
                    { "id": "m", "name": "Mahdi Haddad", "at": "2026-12-04" },
                    { "id": "n", "name": "Nour Saadi", "at": "2026-12-04" }] }
            ]))
            .unwrap_or_default(),
        );
    }
    let page = move |phone: bool| {
        view! {
            <WorkshopManagement state=Signal::stored(wm.get_value()) phone=phone
                on_new=Callback::new(move |_| open.set(true)) on_open=Callback::new(|_| ())
                on_ticket=Callback::new(|_| ()) actions=nothing menu_shown=menu deleted=deleted.get_value() on_undo=Callback::new(|_| ())
                archive_open=archive_open changed=just.get_value() on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
            <NewWorkshopSheet open=open state=nw name=name on_create=Callback::new(|_| ()) />
            <crate::screens::part_tickets::TicketsSheet form=tickets on_send=Callback::new(|_| ()) />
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
