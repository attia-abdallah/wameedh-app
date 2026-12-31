//! P1.06 My tickets (phone 56:2656, PC 453:71242) and P1.07 Ticket (377:103089, 453:80554),
//! opened from Me. The list: the sessions to come, then the workshops that are over. The
//! ticket is a card in the member card's style with its code small in the corner; tapping
//! it grows it to the card's width, the number and name under it (377:103380, R128). It
//! shows what the device remembers, so it opens and scans offline.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::tickets::{OwnPlace, Ticket, TicketSession, sort_tickets};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow,
    StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::comma;
use crate::screens::groups::named;
use crate::screens::member_card::qr_svg;
use crate::session::Account;

/// The ticket open: its workshop and session.
pub type OpenTicket = RwSignal<Option<(String, Option<u32>)>>;

/// Today on this device, YYYY-MM-DD.
pub fn today() -> String {
    let d = js_sys::Date::new_0();
    format!(
        "{:04}-{:02}-{:02}",
        d.get_full_year(),
        d.get_month() + 1,
        d.get_date()
    )
}

/// "Tue 8 Dec, 14:00, A103".
fn when(lang: Lang, s: &TicketSession) -> String {
    let day = |d: &Option<String>| d.as_deref().and_then(Day::parse);
    let days = match (day(&s.day), day(&s.ends_day)) {
        (Some(a), Some(b)) if b > a => {
            let mut x = FluentArgs::new();
            x.set("from", a.short_with_weekday(lang));
            x.set("to", b.short_with_weekday(lang));
            Some(t(lang, "wh-span", Some(&x)))
        }
        (Some(a), _) => Some(a.short_with_weekday(lang)),
        _ => None,
    };
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    [days, s.starts.clone(), s.room.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep)
}

/// "Embedded Systems, session 1"; the name alone when there's only one.
fn row_title(lang: Lang, t0: &Ticket, s: Option<&TicketSession>) -> String {
    match s {
        Some(s) if t0.sessions.len() > 1 => {
            let mut a = FluentArgs::new();
            a.set("name", t0.name.clone());
            a.set("n", s.n);
            t(lang, "tk-row", Some(&a))
        }
        _ => t0.name.clone(),
    }
}

/// A workshop that is over: "Checked in 3 of 3, certificate"; its last day when nobody was
/// checked in.
fn past_line(lang: Lang, t0: &Ticket) -> String {
    let Some(came) = t0.came.filter(|n| *n > 0) else {
        return t0
            .sessions
            .last()
            .map(|s| when(lang, s))
            .unwrap_or_default();
    };
    let mut a = FluentArgs::new();
    a.set("n", came);
    a.set("of", t0.sessions.len());
    let key = if t0.certificate {
        "tk-came-certificate"
    } else {
        "tk-came"
    };
    t(lang, key, Some(&a))
}

/// Me's My tickets row: the next session's, or the latest workshop once all are over.
pub fn me_line(lang: Lang, account: Account) -> Option<String> {
    let (next, over) = account
        .tickets
        .with(|l| l.as_ref().map(|l| sort_tickets(l, &today())))?;
    match next.first() {
        Some((w, s)) => Some(row_title(lang, w, s.as_ref())),
        None => over.first().map(|w| w.name.clone()),
    }
}

/// Me's Workshops attended row: those where they were checked in at least once.
pub fn attended(account: Account) -> Option<usize> {
    let came = |t: &&Ticket| t.came.is_some_and(|n| n > 0);
    account
        .tickets
        .with(|l| l.as_ref().map(|l| l.iter().filter(came).count()))
        .filter(|n| *n > 0)
}

/// "Session 1 of 3. Tue 8 Dec, 14:00, A103".
fn card_line(lang: Lang, t0: &Ticket, s: &TicketSession) -> String {
    let at = when(lang, s);
    if t0.sessions.len() < 2 {
        return at;
    }
    let mut a = FluentArgs::new();
    a.set("n", s.n);
    a.set("of", t0.sessions.len());
    let first = t(lang, "tk-session-of", Some(&a));
    if at.is_empty() {
        first
    } else {
        format!("{first}. {at}")
    }
}

/// "Group A, team 3", for whoever is at the door.
fn place_line(lang: Lang, place: &OwnPlace) -> Option<String> {
    let team = place.team.as_ref().map(|team| {
        let n = team.n.to_string();
        let alone = place.group.is_none();
        team.name
            .clone()
            .unwrap_or_else(|| named(lang, if alone { "gr-team" } else { "tk-team-in" }, &n))
    });
    let group = place.group.as_ref();
    let parts: Vec<String> = [group.map(|g| named(lang, "gr-group", &g.name)), team]
        .into_iter()
        .flatten()
        .collect();
    (!parts.is_empty()).then(|| parts.join(comma(lang)))
}

#[component]
fn Trace() -> impl IntoView {
    view! {
        <svg class="card-trace" viewBox="0 0 297 80" aria-hidden="true">
            <path class="card-trace-line" d="M1 1V40H140L178 78H296" />
            <circle class="card-via" cx="1" cy="1" r="5" />
            <circle class="card-via" cx="296" cy="78" r="5" />
        </svg>
    }
}

/// The card; `None` while it loads (377:104267).
#[component]
fn TicketCard(
    #[prop(into)] ticket: Signal<Option<(Ticket, Option<TicketSession>)>>,
    #[prop(into)] offline: Signal<bool>,
    start_large: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let number = Memo::new(move |_| {
        account
            .card
            .with(|c| c.as_ref().and_then(|c| c.card.clone()))
            .unwrap_or_default()
    });
    let name = move || {
        account
            .profile
            .with(|p| p.as_ref().map(|p| p.full_name.clone()).unwrap_or_default())
    };
    // Offline it opens on the large code (377:103673).
    let large = RwSignal::new(start_large || offline.get_untracked());
    let touched = RwSignal::new(false);
    let checked = move || ticket.with(|t| t.as_ref()?.1.as_ref()?.checked_in.clone());
    let ready = Memo::new(move |_| ticket.with(Option::is_some) && !number.with(String::is_empty));
    let plate = move || {
        view! {
            <button type="button" class="card-plate card-plate-button"
                aria-expanded=move || large.get().to_string()
                aria-label=move || t(ui.lang.get(), if large.get() { "tk-code-close" } else { "tk-code-open" }, None)
                on:click=move |_| {
                    touched.set(true);
                    large.update(|l| *l = !*l);
                }>
                <span class="card-qr" inner_html=move || qr_svg(&account.qr().unwrap_or_else(|| number.get()))></span>
            </button>
        }
    };
    let words = move || {
        view! {
            <div class="tk-who">
                <p class="card-number">{number}</p>
                <p class="card-since" class:t-caption=move || !large.get() class:t-body=move || large.get()>{name}</p>
            </div>
        }
    };
    view! {
        <Show when=move || offline.get()>
            <p class="form-message t-label-regular" role="status">
                <IconView icon=Icon::Offline size=18 /><span>{tr("tk-offline")}</span>
            </p>
        </Show>
        {move || checked().map(|at| {
            let mut a = FluentArgs::new();
            a.set("time", at);
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(ui.lang.get(), "tk-checked", Some(&a))}</span>
                </p>
            }
        })}
        <article class="card tk" class:tk-large=move || large.get() && ready.get()
            class:tk-touched=move || touched.get() aria-busy=move || (!ready.get()).to_string()>
            <IconView icon=Icon::Bulb size=24 />
            <p class="card-kind t-label">{tr("tk-ticket")}</p>
            <Show when=move || ready.get() fallback=move || view! {
                <span class="card-skel-bar tk-skel-name"></span>
                <span class="card-skel-bar tk-skel-line"></span>
                <Trace />
                <div class="tk-code">
                    <div class="tk-who">
                        <span class="card-skel-bar tk-skel-number"></span>
                        <span class="card-skel-bar tk-skel-who"></span>
                    </div>
                    <span class="card-plate tk-skel-plate"></span>
                </div>
                <span class="card-skel-bar tk-skel-door"></span>
            }>
                <h1 class="card-name t-title">{move || ticket.with(|t| t.as_ref().map(|t| t.0.name.clone()))}</h1>
                {move || {
                    let lang = ui.lang.get();
                    ticket
                        .with(|t| {
                            let (w, s) = t.as_ref()?;
                            Some(card_line(lang, w, s.as_ref()?))
                        })
                        .filter(|l| !l.is_empty())
                        .map(|l| view! { <p class="card-line t-body">{l}</p> })
                }}
                {move || {
                    ticket
                        .with(|t| place_line(ui.lang.get(), &t.as_ref()?.0.place))
                        .map(|l| view! { <p class="card-line t-body">{l}</p> })
                }}
                <Trace />
                <div class="tk-code">{words}{plate}</div>
                <Show when=move || !large.get() && checked().is_none()>
                    <p class="card-door t-caption">{tr("tk-door")}</p>
                </Show>
            </Show>
        </article>
    }
}

#[component]
pub fn Tickets(
    open: OpenTicket,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// Back to Me, or to the application it was opened from.
    on_back: Callback<()>,
    /// Opened from the application: back leaves the ticket at once.
    #[prop(optional, into)]
    direct: Signal<bool>,
    /// "See this week's workshops", from the empty list.
    on_week: Callback<()>,
    /// Debug pages show the past and the upcoming around Figma's day.
    #[prop(optional, into)]
    day: Option<String>,
    /// `#ticket-open`: the large code.
    #[prop(optional)]
    start_large: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let day = StoredValue::new(day.unwrap_or_else(today));
    let ticket = Signal::derive(move || {
        let (id, n) = open.get()?;
        account.tickets.with(|l| {
            let w = l.as_ref()?.iter().find(|w| w.workshop == id)?.clone();
            let s = match n {
                Some(n) => w.sessions.iter().find(|s| s.n == n).cloned(),
                // From the application: the next session, or the last once it's over.
                None => day.with_value(|d| {
                    w.sessions
                        .iter()
                        .find(|s| !s.past(d))
                        .or(w.sessions.last())
                        .cloned()
                }),
            };
            Some((w, s))
        })
    });
    let list = move || {
        let lang = ui.lang.get();
        let Some(all) = account.tickets.get() else {
            return match account.tickets_error.get() {
                Some(code) => {
                    let mut a = FluentArgs::new();
                    a.set("code", code.as_str());
                    view! {
                        <StateBlock icon=Icon::Alert title=tr("tk-error")
                            body=t(lang, "server-error", Some(&a))
                            action=Box::new(move || view! {
                                <Button label=tr("me-retry") kind=ButtonKind::Secondary
                                    on_click=Callback::new(move |_| account.load_tickets()) />
                            }.into_any()) />
                    }
                    .into_any()
                }
                None => view! {
                    <div class="tk-loading">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
                }
                .into_any(),
            };
        };
        if all.is_empty() {
            return view! {
                <StateBlock icon=Icon::Workshop title=tr("tk-empty") body=tr("tk-empty-body")
                    action=Box::new(move || view! {
                        <Button label=tr("wpg-see-week") kind=ButtonKind::Secondary on_click=on_week />
                    }.into_any()) />
            }
            .into_any();
        }
        let (next, over) = day.with_value(|d| sort_tickets(&all, d));
        let row = |w: Ticket, s: Option<TicketSession>, title: String, line: String| {
            let to = (w.workshop, s.map(|s| s.n));
            view! {
                <ListRow title=title caption=Signal::stored(line) end=RowEnd::Chevron
                    on_click=Callback::new(move |_| open.set(Some(to.clone()))) />
            }
        };
        let next = next
            .into_iter()
            .map(|(w, s)| {
                let title = row_title(lang, &w, s.as_ref());
                let line = s.as_ref().map(|s| when(lang, s)).unwrap_or_default();
                row(w, s, title, line)
            })
            .collect::<Vec<_>>();
        let over = over
            .into_iter()
            .map(|w| {
                let (s, title) = (w.sessions.last().cloned(), w.name.clone());
                let line = past_line(lang, &w);
                row(w, s, title, line)
            })
            .collect::<Vec<_>>();
        view! {
            {(!next.is_empty()).then(|| view! {
                <SectionHeader title=tr("tk-upcoming") /><ListCard>{next}</ListCard>
            })}
            {(!over.is_empty()).then(|| view! {
                <SectionHeader title=tr("tk-past") /><ListCard>{over}</ListCard>
            })}
        }
        .into_any()
    };
    let opened = Memo::new(move |_| open.with(Option::is_some));
    let back = Callback::new(move |_| {
        if open.with_untracked(Option::is_some) && !direct.get_untracked() {
            open.set(None);
        } else {
            on_back.run(());
        }
    });
    view! {
        <div class="tk-screen" class:tk-phone=phone class:tk-pc=!phone>
            <nav class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
            </nav>
            <Show when=move || opened.get() fallback=move || view! {
                <div class="tk-list">
                    <h1 class="t-large-title tk-title">{tr("me-tickets")}</h1>
                    <Show when=move || offline.get()>
                        <p class="form-message t-label-regular" role="status">
                            <IconView icon=Icon::Offline size=18 /><span>{tr("tk-list-offline")}</span>
                        </p>
                    </Show>
                    {list}
                </div>
            }>
                <div class="tk-body"><TicketCard ticket=ticket offline=offline start_large=start_large /></div>
            </Show>
        </div>
    }
}

/// Figma's tickets, on 7 Dec.
#[cfg(debug_assertions)]
pub fn sample(state: &str) -> Vec<Ticket> {
    let s = |n: u32, day: &str, room: &str| serde_json::json!({ "n": n, "day": day, "starts": "14:00", "room": room });
    let mut list: Vec<Ticket> = serde_json::from_value(serde_json::json!([
        { "workshop": "es", "name": "Embedded Systems", "sessions": [
            s(1, "2026-12-08", "A103"), s(2, "2026-12-10", "A103"), s(3, "2026-12-13", "A103")] },
        { "workshop": "ar", "name": "Arduino first steps", "came": 2, "sessions": [
            s(1, "2026-11-18", "A103"), s(2, "2026-11-25", "A103")] },
        { "workshop": "pcb", "name": "PCB design in KiCad 2025", "came": 3, "certificate": true, "sessions": [
            s(1, "2025-12-02", "Lab B12"), s(2, "2025-12-04", "Lab B12"), s(3, "2025-12-07", "Lab B12")] }
    ]))
    .unwrap();
    if state == "group" {
        list[0].place = serde_json::from_value(serde_json::json!({
            "group": { "name": "A", "room": "A103" }, "team": { "n": 3 } }))
        .unwrap();
    }
    if state == "checked" {
        list[0].sessions[0].checked_in = Some("13:56".into());
    }
    list
}

/// `#tickets-*` and `#ticket-*`.
#[cfg(debug_assertions)]
#[component]
pub fn TicketsPreview(one: bool, state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let account = expect_context::<Account>();
    let arabic = expect_context::<Ui>().lang.get_untracked() == Lang::Ar;
    account.profile.set(Some(wameedh_supa::Profile {
        full_name: if arabic {
            "أمينة بلقاسم"
        } else {
            "Amina Belkacem"
        }
        .into(),
        username: Some("amina.bk".into()),
        level: Some("L3".into()),
        group: Some("2".into()),
        left: 0,
    }));
    if !(one && state == "loading") {
        account.card.set(Some(wameedh_supa::card::MyCard {
            member: true,
            card: Some("W-0142".into()),
            code: None,
            since: "2025-10-01".into(),
            titles: vec![],
        }));
    }
    match state.as_str() {
        "loading" => account.tickets.set(None),
        "error" => {
            account.tickets.set(None);
            account
                .tickets_error
                .set(Some(wameedh_core::ErrorCode::D503));
        }
        "empty" => account.tickets.set(Some(vec![])),
        s => account.tickets.set(Some(sample(s))),
    }
    let open: OpenTicket = RwSignal::new(one.then(|| ("es".to_string(), Some(1))));
    let offline = state == "offline";
    let start_large = state == "open";
    let pc = use_pc();
    let none = Callback::new(|_| ());
    let page = move |phone: bool| {
        view! {
            <Tickets open=open phone=phone offline=offline on_back=none on_week=none
                day="2026-12-07" start_large=start_large />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || page(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("me")>
                {page(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticket_lines() {
        let plain = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let l = sample("full");
        let s = &l[0].sessions[0];
        assert_eq!(
            plain(row_title(Lang::En, &l[0], Some(s))),
            "Embedded Systems, session 1"
        );
        assert_eq!(
            plain(card_line(Lang::En, &l[0], s)),
            "Session 1 of 3. Tue 8 Dec, 14:00, A103"
        );
        assert_eq!(plain(past_line(Lang::En, &l[1])), "Checked in 2 of 2");
        assert_eq!(
            plain(past_line(Lang::En, &l[2])),
            "Checked in 3 of 3, certificate"
        );
        let mut nobody = l[2].clone();
        nobody.came = None;
        assert_eq!(
            plain(past_line(Lang::En, &nobody)),
            "Sun 7 Dec, 14:00, Lab B12"
        );
        // One session only: its number says nothing.
        nobody.sessions.drain(..2);
        assert_eq!(
            plain(card_line(Lang::En, &nobody, &nobody.sessions[0])),
            "Sun 7 Dec, 14:00, Lab B12"
        );
    }
}
