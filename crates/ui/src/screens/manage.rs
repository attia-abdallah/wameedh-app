//! P1.10 Manage, the phone's Manage tab (Figma 57:3214, loading 140:9625, nothing for you
//! 140:9749, error 140:9850, offline 140:9960; PC has no such screen, the sidebar's Manage
//! group lists the same tools). Coming up: the next 7 days' sessions of the workshops the
//! person works on. In preparation for you: their drafts and the tickets sent to them, for
//! those whose powers make workshops. Then only the tools the powers open (R15).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::workshops::{Coming, Draft, ManageToday, MyTicket};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow, StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::shell::Tool;

#[derive(Debug, Clone, PartialEq)]
pub enum ManageState {
    Loading,
    Ready(Box<ManageToday>),
    Error(String),
}

/// "Tomorrow 14:00, A103. 24 accepted"; "Thu 10 Dec. Applications close tonight, 31 applied".
pub fn coming_line(lang: Lang, today: &str, c: &Coming) -> String {
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    let day = Day::parse(&c.day).map(|d| {
        let offset = Day::parse(today).map(|t| (t, t.add_days(1)));
        match offset {
            Some((t, _)) if t == d => t_(lang, "mg-today"),
            Some((_, tomorrow)) if tomorrow == d => t_(lang, "mg-tomorrow"),
            _ => d.short_with_weekday(lang),
        }
    });
    let day = match (day, &c.starts) {
        (Some(d), Some(s)) => Some(format!("{d} {s}")),
        (d, s) => d.or_else(|| s.clone()),
    };
    let at = [day, c.room.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep);
    let mut a = FluentArgs::new();
    let count = if c.open {
        a.set("n", c.applied);
        let applied = t(lang, "mg-applied", Some(&a));
        if c.tonight {
            format!("{}{sep}{applied}", t_(lang, "mg-closes-tonight"))
        } else {
            applied
        }
    } else {
        a.set("n", c.accepted);
        t(lang, "mg-accepted", Some(&a))
    };
    if at.is_empty() {
        count
    } else {
        format!("{at}. {count}")
    }
}

fn t_(lang: Lang, key: &str) -> String {
    t(lang, key, None)
}

/// "Sessions missing" when one part is left, else "Draft. 2 of 8 parts filled".
fn draft_caption(lang: Lang, d: &Draft) -> String {
    match d.missing.as_slice() {
        [one] => t_(lang, &format!("wm-missing-{one}")),
        _ => {
            let mut a = FluentArgs::new();
            a.set("filled", d.filled());
            t(lang, "wm-draft-line", Some(&a))
        }
    }
}

/// "Artwork missing. Asked by Mahdi Haddad".
fn ticket_caption(lang: Lang, k: &MyTicket) -> String {
    let missing = t_(lang, &format!("wm-missing-{}", k.part));
    match &k.by {
        Some(by) => {
            let mut a = FluentArgs::new();
            a.set("by", by.clone());
            format!("{missing}. {}", t(lang, "mg-asked-by", Some(&a)))
        }
        None => missing,
    }
}

#[component]
pub fn Manage(
    #[prop(into)] tools: Signal<Vec<Tool>>,
    on_tool: Callback<Tool>,
    #[prop(into)] state: Signal<ManageState>,
    #[prop(into)] offline: Signal<bool>,
    /// When what's shown was loaded ("09:40"), while offline.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    /// A coming session: the workshop's page.
    on_workshop: Callback<String>,
    on_draft: Callback<Draft>,
    on_ticket: Callback<MyTicket>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    // Only those who make workshops have drafts or tickets.
    let makes = Memo::new(move |_| {
        tools.with(|l| {
            l.iter()
                .any(|t| matches!(t, Tool::WorkshopManagement | Tool::Media))
        })
    });
    let tool_rows = move || {
        let lang = ui.lang.get();
        tools
            .get()
            .into_iter()
            .map(|tool| {
                view! {
                    <button type="button" class="manage-tool" on:click=move |_| on_tool.run(tool)>
                        <span class="manage-tool-text">
                            <span class="manage-tool-name t-body-strong">{t(lang, tool.label_id(), None)}</span>
                            <span class="manage-tool-line t-label-regular">{t(lang, tool.line_id(), None)}</span>
                        </span>
                        <IconView icon=Icon::Chevron size=20 />
                    </button>
                }
            })
            .collect_view()
    };
    let your_tools = move || {
        view! {
            <SectionHeader title=tr("manage-your-tools") />
            <div class="manage-tools">{tool_rows}</div>
        }
    };
    let offline_note = move || {
        offline.get().then(|| {
            let mut a = FluentArgs::new();
            a.set("time", loaded_at.get().unwrap_or_default());
            view! {
                <p class="form-message t-label-regular manage-offline" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{t(ui.lang.get(), "mg-offline", Some(&a))}</span>
                </p>
            }
        })
    };
    let body = move || match state.get() {
        ManageState::Loading => view! {
            <div class="manage-loading" role="status" aria-label=tr("mg-loading")>
                {(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        ManageState::Error(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <StateBlock icon=Icon::Alert title=tr("mg-error")
                    body=t(ui.lang.get(), "server-error", Some(&a))
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                    }.into_any()) />
            }
            .into_any()
        }
        ManageState::Ready(m) => {
            let lang = ui.lang.get();
            let today = m.today.clone().unwrap_or_default();
            let coming = m
                .coming
                .iter()
                .map(|c| {
                    let mut a = FluentArgs::new();
                    a.set("name", c.name.clone());
                    let title = match c.session {
                        Some(n) => {
                            a.set("n", n);
                            t(lang, "wh-session", Some(&a))
                        }
                        None => c.name.clone(),
                    };
                    let id = c.slug.clone().unwrap_or_else(|| c.workshop.clone());
                    view! {
                        <ListRow title=title caption=coming_line(lang, &today, c) end=RowEnd::Chevron
                            on_click=Callback::new(move |_| on_workshop.run(id.clone())) />
                    }
                })
                .collect::<Vec<_>>();
            let waiting = m
                .tickets
                .iter()
                .cloned()
                .map(|k| {
                    let caption = ticket_caption(lang, &k);
                    view! {
                        <ListRow title=k.name.clone() caption=caption end=RowEnd::Chevron
                            on_click=Callback::new(move |_| on_ticket.run(k.clone())) />
                    }
                    .into_any()
                })
                .chain(m.drafts.iter().cloned().map(|d| {
                    let caption = draft_caption(lang, &d);
                    view! {
                        <ListRow title=d.name.clone() caption=caption end=RowEnd::Chevron
                            on_click=Callback::new(move |_| on_draft.run(d.clone())) />
                    }
                    .into_any()
                }))
                .collect::<Vec<_>>();
            view! {
                {(!coming.is_empty()).then(|| view! {
                    <SectionHeader title=tr("mg-coming") />
                    <ListCard>{coming}</ListCard>
                })}
                {makes.get().then(|| view! {
                    <SectionHeader title=tr("mg-prep") />
                    {if waiting.is_empty() {
                        view! { <p class="t-body manage-nothing">{tr("mg-nothing")}</p> }.into_any()
                    } else {
                        view! { <ListCard>{waiting}</ListCard> }.into_any()
                    }}
                })}
                {your_tools}
            }
            .into_any()
        }
    };
    view! {
        <div class="manage">
            {offline_note}
            {body}
        </div>
    }
}

/// The debug pages `#manage-{full,loading,nothing,error,offline}`: the app admin's tools and
/// Figma's two sessions and two drafts (57:3214).
#[cfg(debug_assertions)]
#[component]
pub fn ManagePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PhoneShell, TabId, Who};
    let mut m: ManageToday = serde_json::from_value(serde_json::json!({
        "today": "2026-12-07",
        "coming": [
            { "workshop": "e", "name": "Embedded Systems", "session": 1, "day": "2026-12-08",
              "starts": "14:00", "room": "A103", "open": false, "applied": 31, "accepted": 24 },
            { "workshop": "p", "name": "PCB design in KiCad", "day": "2026-12-10", "open": true,
              "tonight": true, "applied": 31, "accepted": 0 }
        ],
        "tickets": [
            { "workshop": "a", "name": "Python for engineers", "part": "artwork", "by": "Mahdi Haddad", "at": "2026-12-04" }
        ],
        "drafts": [
            { "id": "b", "name": "Git and the terminal", "missing": ["sessions"] }
        ]
    }))
    .unwrap_or_default();
    if state == "nothing" {
        m.tickets.clear();
        m.drafts.clear();
    }
    let st = match state.as_str() {
        "loading" => ManageState::Loading,
        "error" => ManageState::Error("D-503".into()),
        _ => ManageState::Ready(Box::new(m)),
    };
    let nothing = Callback::new(|_| ());
    view! {
        <PhoneShell who=Signal::stored(Who::PowerHolder) selected=RwSignal::new(TabId::Manage)
            inbox=3u32 offline=false on_inbox=nothing on_search=nothing>
            <Manage tools=Signal::stored(Tool::ALL.to_vec()) on_tool=Callback::new(|_| ())
                state=st offline=state == "offline" loaded_at=Some("09:40".to_string())
                on_workshop=Callback::new(|_| ()) on_draft=Callback::new(|_| ())
                on_ticket=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) />
        </PhoneShell>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coming_lines() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let c = |day: &str, open, tonight| Coming {
            workshop: "e".into(),
            name: "Embedded Systems".into(),
            slug: None,
            session: Some(1),
            day: day.into(),
            starts: (day == "2026-12-08").then(|| "14:00".into()),
            room: (day == "2026-12-08").then(|| "A103".into()),
            open,
            tonight,
            applied: 31,
            accepted: 24,
        };
        assert_eq!(
            plain(coming_line(
                Lang::En,
                "2026-12-07",
                &c("2026-12-08", false, false)
            )),
            "Tomorrow 14:00, A103. 24 accepted"
        );
        assert_eq!(
            plain(coming_line(
                Lang::En,
                "2026-12-07",
                &c("2026-12-10", true, true)
            )),
            "Thu 10 Dec. Applications close tonight, 31 applied"
        );
    }
}
