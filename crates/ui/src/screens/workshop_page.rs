//! P1.03 Workshop page. Phone 55:1796: back and share, the picture, the name, the
//! summary, the room (and instructors), its sessions down the trace, and a bar at the
//! bottom: where applying stands and Apply. Without a picture (74:7383, version 1;
//! 74:7440, version 2, from applying to the certificate) a line
//! ("Workshop, 3 sessions") and the name large. States: members only (55:1890) and for
//! chosen people (55:2088) with the lock note and Apply off; closed (55:2187); past
//! (55:2561); loading (55:2861); offline (55:2908); error (138:104035); not found
//! (138:104138, W-404). Its pictures under the sessions (935:158850, PC 935:159034). PC 55:3008: the week's workshops listed beside the page.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::workshops::{Missed, PageSession, WorkshopPage};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, SectionHeader, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::application_status::{StatusForm, StatusPage, moment};
use crate::screens::apply::{ApplyForm, ApplyPage, OneTapSheet};
use crate::screens::artwork::WorkshopPicture;
use crate::screens::contacts::comma;
use crate::screens::media::{MediaTile, Thumbs};
use crate::shared::load::load_error;

#[derive(Debug, Clone, PartialEq)]
pub enum PageState {
    Loading,
    Error(String),
    NotFound,
    Ready(Box<WorkshopPage>),
}

/// What shows a page's pictures and opens the album they are in; Media gives it.
#[derive(Clone, Copy)]
pub struct PageAlbum {
    pub thumbs: Thumbs,
    pub open: Callback<()>,
}

/// A workshop in the PC list beside the page: its id, name and first session's line.
#[derive(Debug, Clone, PartialEq)]
pub struct Listed {
    pub id: String,
    pub name: String,
    pub line: String,
}

/// "Tue 8 Dec, 14:00", "Sun 6 Dec to Tue 8 Dec, 09:00".
pub fn session_when(lang: Lang, s: &PageSession) -> String {
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    let first = s.day.as_deref().and_then(Day::parse);
    let last = s.ends_day.as_deref().and_then(Day::parse);
    let day = match (first, last) {
        (Some(a), Some(b)) if b > a => {
            let mut f = FluentArgs::new();
            f.set("from", a.short_with_weekday(lang));
            f.set("to", b.short_with_weekday(lang));
            Some(t(lang, "wh-span", Some(&f)))
        }
        (Some(a), _) => Some(a.short_with_weekday(lang)),
        _ => None,
    };
    [day, s.starts.clone()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep)
}

/// "You're in. Session 1 is tomorrow at 14:00": the next session from today.
fn in_line(lang: Lang, p: &WorkshopPage) -> String {
    let today = Day::parse(&p.today);
    let next = p.sessions.iter().enumerate().find(|(_, s)| {
        let last = s
            .ends_day
            .as_deref()
            .or(s.day.as_deref())
            .and_then(Day::parse);
        matches!((last, today), (Some(l), Some(t)) if l >= t)
    });
    let Some((i, s)) = next else {
        return t(lang, "wpg-in", None);
    };
    let day = s.day.as_deref().and_then(Day::parse);
    let when = match (day, today) {
        (Some(d), Some(t)) if d <= t => t_(lang, "wpg-in-today"),
        (Some(d), Some(t)) if d == t.add_days(1) => t_(lang, "wpg-in-tomorrow"),
        (Some(d), _) => d.short_with_weekday(lang),
        _ => return t(lang, "wpg-in", None),
    };
    let mut a = FluentArgs::new();
    a.set("when", when);
    a.set("n", i + 1);
    a.set("time", s.starts.clone().unwrap_or_default());
    let key = match (p.sessions.len() > 1, s.starts.is_some()) {
        (true, true) => "wpg-in-next-at",
        (true, false) => "wpg-in-next",
        (false, true) => "wpg-in-one-at",
        (false, false) => "wpg-in-one",
    };
    t(lang, key, Some(&a))
}

fn t_(lang: Lang, key: &str) -> String {
    t(lang, key, None)
}

/// "Instructors: Ayoub Bensalem, Lina Kaci"; nothing when nobody is named.
pub fn instructors_line(lang: Lang, names: &[String]) -> Option<String> {
    let mut a = FluentArgs::new();
    a.set("n", names.len());
    a.set("names", names.join(comma(lang)));
    (!names.is_empty()).then(|| t(lang, "wpg-instructors", Some(&a)))
}

/// The club's own question asks for IGEE students.
fn for_igee(m: &Missed) -> bool {
    m.key == "igee_student" && m.op == "is" && m.want == [serde_json::Value::Bool(true)]
}

/// Which answer of the profile keeps the reader from applying, and what to do when it's
/// wrong (55:2088).
fn missed_line(lang: Lang, m: &Missed) -> String {
    use serde_json::Value;
    let none = m.mine.is_empty();
    if for_igee(m) {
        let key = if none {
            "wpg-note-igee-none"
        } else {
            "wpg-note-igee"
        };
        return t(lang, key, None);
    }
    let word = |v: &Value| match v {
        Value::Bool(b) => t(lang, if *b { "aud-yes" } else { "aud-no" }, None),
        Value::String(s) => m
            .options
            .iter()
            .find(|c| c.value == *s)
            .map_or_else(|| s.clone(), |c| c.words.get(lang.tag()).to_string()),
        v => v.to_string(),
    };
    let mut want: Vec<String> = m.want.iter().map(word).collect();
    let last = want.pop().unwrap_or_default();
    let mut want = if want.is_empty() {
        last
    } else {
        let mut a = FluentArgs::new();
        a.set("a", want.join(comma(lang)));
        a.set("b", last);
        t(lang, "fb-or", Some(&a))
    };
    let around = match m.op.as_str() {
        "is_not" => Some("wpg-want-not"),
        "at_least" => Some("wpg-want-least"),
        "at_most" => Some("wpg-want-most"),
        _ => None,
    };
    if let Some(key) = around {
        let mut a = FluentArgs::new();
        a.set("x", want);
        want = t(lang, key, Some(&a));
    }
    let label = m.label.get(lang.tag()).trim().to_string();
    // "Level: L2 or L3", and "Do you have a laptop? Yes".
    let asked = if label.ends_with(['?', '؟']) {
        format!("{label} {want}")
    } else {
        let mut a = FluentArgs::new();
        a.set("question", label);
        a.set("want", want);
        t(lang, "wpg-want", Some(&a))
    };
    let mut a = FluentArgs::new();
    a.set("asked", asked);
    if none {
        return t(lang, "wpg-note-rule-none", Some(&a));
    }
    let mine: Vec<String> = m.mine.iter().map(word).collect();
    a.set("mine", mine.join(comma(lang)));
    t(lang, "wpg-note-rule", Some(&a))
}

/// What the bar at the bottom says.
pub fn footer_line(lang: Lang, p: &WorkshopPage) -> String {
    let mut a = FluentArgs::new();
    if p.applied.as_deref() == Some("accepted") && p.status != "past" {
        return in_line(lang, p);
    }
    if let Some(applied) = p.applied.as_deref()
        && p.status != "past"
    {
        let day = p.applied_on.as_deref().and_then(Day::parse);
        a.set(
            "day",
            day.map(|d| d.short_with_weekday(lang)).unwrap_or_default(),
        );
        let key = if applied == "waiting" {
            "wpg-waiting-since"
        } else {
            "wpg-applied-on"
        };
        return t(lang, key, Some(&a));
    }
    match p.status.as_str() {
        "full" => {
            let Some(n) = p.seats else {
                return t(lang, "wpg-full", None);
            };
            a.set("n", n);
            let mut line = t(lang, "wpg-full-seats", Some(&a));
            if let Some(w) = p.waiting.filter(|w| *w > 0) {
                let mut x = FluentArgs::new();
                x.set("n", w);
                line = format!("{line}. {}", t(lang, "wpg-waiting", Some(&x)));
            }
            return line;
        }
        "members" => return t(lang, "wpg-for-members", None),
        "set" => return t(lang, "wpg-for-set", None),
        "chosen" => {
            let key = match &p.missed {
                Some(m) if for_igee(m) => "wpg-for-igee",
                _ => "wpg-for-chosen",
            };
            return t(lang, key, None);
        }
        "closed" => {
            return match p.closed_on.as_deref().and_then(Day::parse) {
                Some(d) => {
                    a.set("day", d.short_with_weekday(lang));
                    t(lang, "wpg-closed-on", Some(&a))
                }
                None => t(lang, "wpg-closed", None),
            };
        }
        "past" => {
            let first = p.first_day.as_deref().and_then(Day::parse);
            let last = p.last_day.as_deref().and_then(Day::parse);
            let when = match (first, last) {
                (Some(f), Some(l)) if l > f => {
                    // "8 to 13 Dec", or "28 Nov to 3 Dec" across months.
                    let to = l.format(lang);
                    let to = to
                        .strip_suffix(&format!(" {}", l.year))
                        .unwrap_or(&to)
                        .to_string();
                    let from = if f.month == l.month {
                        f.day.to_string()
                    } else {
                        let s = f.format(lang);
                        s.strip_suffix(&format!(" {}", f.year))
                            .unwrap_or(&s)
                            .to_string()
                    };
                    a.set("from", from);
                    a.set("to", to);
                    t(lang, "wpg-took-place", Some(&a))
                }
                (Some(f), _) => {
                    a.set("day", f.short_with_weekday(lang));
                    t(lang, "wpg-took-place-on", Some(&a))
                }
                _ => t(lang, "wpg-past", None),
            };
            let came = p.came.map(|n| {
                let mut x = FluentArgs::new();
                x.set("n", n);
                t(lang, "wpg-came", Some(&x))
            });
            return [when, came.unwrap_or_default()].sentences();
        }
        _ => {}
    }
    // On the trace it already says when applying closes (74:7440).
    let closes = closes_line(lang, p).filter(|_| !on_the_trace(p));
    [closes.unwrap_or_default(), seats_line(lang, p)].sentences()
}

/// "6 of 24 seats left", when the organisers show them.
fn seats_line(lang: Lang, p: &WorkshopPage) -> String {
    let Some(n) = p.seats else {
        return String::new();
    };
    let mut a = FluentArgs::new();
    a.set("n", n);
    let key = match p.left {
        None => "wpg-seats",
        Some(0) => "wpg-full-seats",
        Some(left) => {
            a.set("left", left);
            "wpg-seats-left"
        }
    };
    t(lang, key, Some(&a))
}

/// "Closes tonight at 23:59"; nothing when the organisers close it themselves.
fn closes_line(lang: Lang, p: &WorkshopPage) -> Option<String> {
    let mut a = FluentArgs::new();
    match p.closes.as_deref()? {
        "date" => {
            let at = p.closes_at.clone().unwrap_or_default();
            let (day, time) = at.split_once('T').unwrap_or((at.as_str(), ""));
            a.set("time", time.to_string());
            if p.status == "tonight" {
                return Some(t(lang, "wpg-closes-tonight", Some(&a)));
            }
            a.set("day", Day::parse(day)?.short_with_weekday(lang));
            Some(t(lang, "wpg-closes-date", Some(&a)))
        }
        "before_first" => {
            a.set("h", p.closes_hours.unwrap_or(0));
            Some(t(lang, "wpg-closes-before", Some(&a)))
        }
        "last" => Some(t(lang, "wpg-closes-last", None)),
        _ => None,
    }
}

/// Without a picture there are two pages (R3). While the reader can apply and it's known when
/// that closes, the trace goes from applying to the certificate (74:7440, version 2);
/// otherwise it holds the sessions alone (74:7383, version 1).
fn on_the_trace(p: &WorkshopPage) -> bool {
    p.picture.is_none()
        && p.applied.is_none()
        && !p.sessions.is_empty()
        && matches!(p.status.as_str(), "open" | "tonight")
        && closes_line(Lang::En, p).is_some()
}

#[component]
fn Page(
    p: WorkshopPage,
    phone: bool,
    on_apply: Callback<()>,
    on_see: Callback<()>,
    on_ticket: Callback<()>,
    /// Shown from the device, loaded at this time ("08:40"): Apply waits for a connection.
    saved_at: Option<String>,
    on_learning: Callback<(String, String)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let saved = saved_at.is_some();
    let saved_note = saved_at.map(|at| {
        let mut a = FluentArgs::new();
        a.set("time", at);
        view! {
            <p class="form-message t-label-regular wpg-offline" role="status">
                <IconView icon=Icon::Offline size=18 />
                <span>{t(lang, "wpg-offline", Some(&a))}</span>
            </p>
        }
    });
    let pictured = p.picture.is_some();
    let n = p.sessions.len();
    let mut a = FluentArgs::new();
    a.set("n", n);
    let kind_line = t(lang, "wpg-kind", Some(&a));
    let sessions_title = t(lang, "wpg-sessions", Some(&a));
    let note = match p.status.as_str() {
        "members" => Some(t(lang, "wpg-note-members", None)),
        "chosen" => Some(match &p.missed {
            Some(m) => missed_line(lang, m),
            None => t(lang, "wpg-note-chosen", None),
        }),
        "set" => {
            let mut a = FluentArgs::new();
            a.set("n", p.picked.unwrap_or(0));
            Some(t(lang, "wpg-note-set", Some(&a)))
        }
        _ => None,
    };
    // Its learning space, for who takes part or helps (P1.03, 94:2063), and the next task due.
    let learning = p.learning.clone().map(|l| {
        let of = (p.id.clone(), p.name.clone());
        let task = match (l.n, l.title.clone()) {
            (Some(n), _) => {
                let mut a = FluentArgs::new();
                a.set("n", n);
                Some(t(lang, "ls-task-n", Some(&a)))
            }
            (None, title) => title,
        };
        let due = task.zip(l.due.as_deref()).map(|(task, at)| {
            let mut a = FluentArgs::new();
            a.set("task", task);
            a.set("when", moment(lang, at));
            t(lang, "wpg-task-due", Some(&a))
        });
        let open = Callback::new(move |()| on_learning.run(of.clone()));
        let title = t(lang, "wpg-learning", None);
        view! {
            <ListCard>
                {match due {
                    Some(d) => view! { <ListRow title=title caption=Signal::stored(d) end=RowEnd::Chevron on_click=open /> }.into_any(),
                    None => view! { <ListRow title=title end=RowEnd::Chevron on_click=open /> }.into_any(),
                }}
            </ListCard>
        }
    });
    let can_apply = !saved && matches!(p.status.as_str(), "open" | "tonight");
    let accepted = p.applied.as_deref() == Some("accepted") && p.status != "past";
    let applied = p.applied.is_some() && !accepted;
    let shows_apply = p.applied.is_none()
        && matches!(
            p.status.as_str(),
            "open" | "tonight" | "members" | "chosen" | "set"
        );
    let joins = !applied && !accepted && !saved && p.status == "full";
    let line = footer_line(lang, &p);
    let traced = on_the_trace(&p);
    let closes = closes_line(lang, &p).filter(|_| traced);
    let room = p.room.clone();
    let instructors = instructors_line(lang, &p.instructors);
    let steps = p
        .sessions
        .iter()
        .map(|s| {
            let when = session_when(lang, s);
            let room = s.room.clone().filter(|r| Some(r) != p.room.as_ref());
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            let when = [Some(when), room]
                .into_iter()
                .flatten()
                .filter(|x| !x.is_empty())
                .collect::<Vec<_>>()
                .join(sep);
            view! {
                <li class="wpg-step">
                    <span class="wpg-via" aria-hidden="true"></span>
                    <span class="t-label wpg-when">{when}</span>
                    {s.title.clone().map(|x| view! { <span class="t-body wpg-step-title" dir="auto">{x}</span> })}
                </li>
            }
        })
        .collect_view();
    // Offline they can't be had, so nothing stands in for them.
    let pictures = p
        .pictures
        .clone()
        .filter(|x| x.n > 0 && !saved)
        .zip(use_context::<PageAlbum>())
        .map(|(x, album)| {
            let mut a = FluentArgs::new();
            a.set("n", x.n);
            let all = t(lang, "wpg-all-pictures", Some(&a));
            let shown = if phone { 4 } else { 6 };
            view! {
                <section class="wpg-pictures">
                    <SectionHeader title=t(lang, "wpg-pictures", None) action=all.clone() opens=true on_action=album.open />
                    <button type="button" class="md-strip wpg-strip" aria-label=all on:click=move |_| album.open.run(())>
                        {x.strip.into_iter().take(shown).map(|x| view! { <MediaTile tile=x thumbs=album.thumbs /> }).collect_view()}
                    </button>
                </section>
            }
        });
    view! {
        <div class="wpg-body">
            {saved_note}
            {match p.picture.clone() {
                Some(x) => view! {
                    <WorkshopPicture workshop=p.id.clone() picture=x class="wpg-picture" />
                }
                .into_any(),
                None => view! { <p class="t-label wpg-kind">{kind_line}</p> }.into_any(),
            }}
            <h1 class=if pictured { "t-large-title wpg-title" } else { "wpg-name" } dir="auto">{p.name.clone()}</h1>
            {p.summary.clone().map(|s| view! { <p class="t-body wpg-summary" dir="auto">{s}</p> })}
            {note.map(|x| view! {
                <p class="t-label-regular wpg-note"><IconView icon=Icon::Lock size=18 /><span>{x}</span></p>
            })}
            {(room.is_some() || instructors.is_some()).then(|| view! {
                <div class="wpg-facts">
                    {room.map(|r| view! {
                        <p class="t-body wpg-fact"><IconView icon=Icon::Room size=20 /><span>{r}</span></p>
                    })}
                    {instructors.map(|x| view! {
                        <p class="t-body wpg-fact"><IconView icon=Icon::Me size=20 /><span>{x}</span></p>
                    })}
                </div>
            })}
            {p.description.clone().map(|s| view! { <p class="t-body wpg-description" dir="auto">{s}</p> })}
            {learning}
            {(n > 0).then(|| view! {
                {(!traced).then(|| view! { <h2 class="t-headline wpg-sessions">{sessions_title}</h2> })}
                <ol class="wpg-steps">
                    {closes.map(|x| view! {
                        <li class="wpg-step">
                            <span class="wpg-via" aria-hidden="true"></span>
                            <span class="t-label wpg-step-title">{t(lang, "wpg-apply", None)}</span>
                            <span class="t-body wpg-when">{x}</span>
                        </li>
                    })}
                    {steps}
                    {traced.then(|| view! {
                        <li class="wpg-step">
                            <span class="wpg-via" aria-hidden="true"></span>
                            <span class="t-label wpg-when">{t(lang, "wpg-certificate", None)}</span>
                            <span class="t-body wpg-step-title">{t(lang, "wpg-certificate-after", Some(&a))}</span>
                        </li>
                    })}
                </ol>
            })}
            {pictures}
        </div>
        <div class="wpg-bar" class:wpg-bar-pc=!phone>
            <p class="t-label-regular wpg-line">{line}</p>
            {shows_apply.then(|| view! {
                <Button label=t(lang, "wpg-apply", None) disabled=!can_apply on_click=on_apply />
            })}
            {applied.then(|| view! {
                <Button label=t(lang, "wpg-see-status", None) kind=ButtonKind::Secondary on_click=on_see />
            })}
            {accepted.then(|| view! {
                <Button label=t(lang, "st-open-ticket", None) on_click=on_ticket />
            })}
            {joins.then(|| view! {
                <Button label=t(lang, "wpg-join-waiting", None) kind=ButtonKind::Secondary on_click=on_apply />
            })}
        </div>
    }
}

#[component]
pub fn WorkshopPageScreen(
    #[prop(into)] state: Signal<PageState>,
    phone: bool,
    /// PC: the workshops beside the page, and the one open.
    #[prop(into)]
    listed: Signal<Vec<Listed>>,
    on_open: Callback<String>,
    on_back: Callback<()>,
    on_apply: Callback<()>,
    on_retry: Callback<()>,
    /// Back to the week, from "not found".
    on_week: Callback<()>,
    /// P1.04, over the page: its form, and what sends it (true: the waiting list).
    apply: ApplyForm,
    #[prop(into)] offline: Signal<bool>,
    on_send: Callback<bool>,
    on_apply_retry: Callback<()>,
    /// P1.05, over the page: the reader's application.
    status: StatusForm,
    on_see: Callback<()>,
    on_withdraw: Callback<()>,
    /// Accepted: opens the ticket of this workshop.
    on_ticket: Callback<String>,
    /// The page shown is the one kept on the device, from this time.
    #[prop(optional, into)]
    saved_at: Signal<Option<String>>,
    /// P3.01: the workshop and its name.
    on_learning: Callback<(String, String)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let slug = move || match state.get() {
        PageState::Ready(p) => p.slug.clone(),
        _ => None,
    };
    let body = move || {
        let lang = ui.lang.get();
        match state.get() {
            PageState::Loading => view! {
                <div class="wpg-body">
                    <div class="sk wpg-skel-picture"></div>
                    <div class="sk wpg-skel-title"></div>
                    <div class="sk wpg-skel-line"></div>
                    <div class="sk wpg-skel-short"></div>
                </div>
            }
            .into_any(),
            PageState::Error(code) => load_error(lang, "wpg-error", code, on_retry),
            PageState::NotFound => view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "wpg-gone", None)
                    body=t(lang, "wpg-gone-body", None)
                    action=Box::new(move || view! {
                        <Button label=tr("wpg-see-week") kind=ButtonKind::Secondary on_click=on_week />
                    }.into_any()) />
            }
            .into_any(),
            PageState::Ready(p) => {
                let id = p.id.clone();
                view! {
                    <Page p=*p phone=phone on_apply=on_apply on_see=on_see saved_at=saved_at.get() on_learning=on_learning
                        on_ticket=Callback::new(move |_| on_ticket.run(id.clone())) />
                }
                .into_any()
            }
        }
    };
    let nav = move || {
        view! {
            <nav class="wpg-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                {move || slug().map(|s| view! {
                    <IconButton icon=Icon::Share label=tr("wp-share")
                        on_click=Callback::new(move |_| crate::screens::publish::share(&s)) />
                })}
            </nav>
        }
    };
    let open_page = Signal::derive(move || match state.get() {
        PageState::Ready(p) => Some(*p),
        _ => None,
    });
    let page_name = Signal::derive(move || open_page.get().map(|p| p.name).unwrap_or_default());
    let apply_page = move || {
        if status.open.get() {
            return view! {
                <StatusPage form=status name=page_name phone=phone offline=offline
                    on_withdraw=on_withdraw on_retry=on_see
                    on_ticket=Callback::new(move |_| {
                        if let Some(p) = open_page.get_untracked() {
                            on_ticket.run(p.id);
                        }
                    })
                    on_back=Callback::new(move |_| status.open.set(false)) />
            }
            .into_any();
        }
        view! {
            <ApplyPage form=apply phone=phone offline=offline on_send=on_send on_retry=on_apply_retry
                name=page_name on_see=on_see
                on_back=Callback::new(move |_| apply.open.set(false)) />
        }
        .into_any()
    };
    let applying = Memo::new(move |_| status.open.get() || apply.as_page());
    let one_tap =
        view! { <OneTapSheet form=apply page=open_page offline=offline on_send=on_send /> };
    if phone {
        return view! {
            <Show when=move || applying.get()
                fallback=move || view! { <div class="wpg wpg-phone">{nav}{body}</div> }>
                {apply_page}
            </Show>
            {one_tap}
        }
        .into_any();
    }
    let open_id = move || match state.get() {
        PageState::Ready(p) => Some(p.id.clone()),
        _ => None,
    };
    view! {
        <div class="wpg-split">
            <aside class="wpg-list">
                <nav class="wpg-list-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
                <h1 class="t-large-title wpg-list-title">{tr("wh-title")}</h1>
                <div class="wpg-rows">
                    {move || listed.get().into_iter().map(|w| {
                        let id = w.id.clone();
                        let on = open_id() == Some(w.id.clone());
                        view! {
                            <button type="button" class="wpg-row" class:wpg-row-on=on
                                aria-current=if on { "page" } else { "false" }
                                on:click=move |_| on_open.run(id.clone())>
                                <span class="wpg-row-text">
                                    <span class="t-body wpg-row-name">{w.name}</span>
                                    <span class="t-caption wpg-row-line">{w.line}</span>
                                </span>
                                <IconView icon=Icon::Chevron size=20 />
                            </button>
                        }
                    }).collect_view()}
                </div>
            </aside>
            <Show when=move || applying.get() fallback=move || view! {
                <div class="wpg wpg-pc">
                    <nav class="wpg-nav wpg-nav-pc">
                        {move || slug().map(|s| view! {
                            <IconButton icon=Icon::Share label=tr("wp-share")
                                on_click=Callback::new(move |_| crate::screens::publish::share(&s)) />
                        })}
                    </nav>
                    {body}
                </div>
            }>
                <div class="ap-pane">{apply_page}</div>
            </Show>
            {one_tap}
        </div>
    }
    .into_any()
}

/// Debug page: `#ap-*` (P1.04, `apply` true) and `#wpg-{full,members,chosen,igee,level,closed,past,long,loading,error,gone}`, Figma's
/// Embedded Systems (55:1796, 55:3008).
#[cfg(debug_assertions)]
#[component]
pub fn WorkshopPagePreview(state: String, #[prop(optional)] apply: bool) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    provide_context(crate::screens::artwork::debug_pictures());
    provide_context(PageAlbum {
        thumbs: crate::screens::media::debug_thumbs(),
        open: Callback::new(|_| ()),
    });
    // `#wpg-pastpictures`.
    let with_pictures = state == "pastpictures";
    let state = if with_pictures {
        "past".to_string()
    } else {
        state
    };
    let status = match state.as_str() {
        "members" | "chosen" | "set" | "closed" | "past" if !apply => state.as_str(),
        "igee" | "level" if !apply => "chosen",
        "seatsfull" => "full",
        _ => "tonight",
    };
    let long = state == "long";
    let p: WorkshopPage = serde_json::from_value(serde_json::json!({
        "id": "w1", "name": if long { "Introduction to embedded systems with STM32, sensors and low-power design" } else { "Embedded Systems" },
        "slug": "embedded-systems",
        "picture": matches!(state.as_str(), "full" | "long" | "offline").then_some("1"),
        "summary": "Program an STM32 from blinking an LED to reading sensors over I2C.",
        "description": if long { Some("Three evenings in A103. Bring a laptop with STM32CubeIDE installed; boards are lent at the door and come back at the end of each session. The last session is a small project of your own, shown to the others, and it earns the certificate.") } else { None },
        "room": "A103", "instructors": if long { vec!["Ayoub Bensalem", "Lina Kaci", "Dr. Samir Belaid", "Yasmine Ait Ahmed"] } else { vec!["Ayoub Bensalem", "Lina Kaci"] }, "seats": 24, "left": 6, "closes": if state == "nopicture" { "by_hand" } else { "date" }, "closes_at": "2026-12-07T23:59",
        "closed_on": "2026-12-06", "first_day": "2026-12-08", "last_day": "2026-12-13", "came": (status == "past").then_some(21),
        "missed": match state.as_str() {
            "igee" => serde_json::json!({ "key": "igee_student", "label": { "en": "Are you an IGEE student?" }, "op": "is", "want": [true], "mine": [false] }),
            "level" => serde_json::json!({ "key": "level", "label": { "en": "Level", "fr": "Niveau", "ar": "المستوى" }, "op": "one_of", "want": ["L2", "L3"], "mine": ["L1"] }),
            _ => serde_json::Value::Null,
        },
        "today": "2026-12-07", "status": status, "waiting": 4, "picked": 24,
        "applied": match state.as_str() { "applied" => Some("sent"), "waitlist" => Some("waiting"), "accepted" => Some("accepted"), _ => None },
        "applied_on": "2026-12-04",
        "pictures": with_pictures.then(|| serde_json::json!({ "n": 42, "videos": 2, "strip": [
            { "id": "1.p", "kind": "picture" }, { "id": "2.p", "kind": "picture" }, { "id": "3.p", "kind": "picture" },
            { "id": "4.p", "kind": "picture" }, { "id": "5.p", "kind": "picture" }, { "id": "6.p", "kind": "picture" }] })),
        "sessions": [
            { "day": "2026-12-08", "starts": "14:00", "title": "Blink: GPIO, clocks and your first program" },
            { "day": "2026-12-10", "starts": "14:00", "title": "I2C and reading a temperature sensor" },
            { "day": "2026-12-13", "starts": "14:00", "title": "A small project, then your certificate" }
        ]
    }))
    .unwrap();
    let st = match state.as_str() {
        "loading" if !apply => PageState::Loading,
        "error" if !apply => PageState::Error("D-503".into()),
        "gone" => PageState::NotFound,
        _ => PageState::Ready(Box::new(p)),
    };
    let st = StoredValue::new(st);
    let listed = vec![
        Listed {
            id: "w1".into(),
            name: "Embedded Systems".into(),
            line: "Tue 8 Dec, 14:00, A103".into(),
        },
        Listed {
            id: "w2".into(),
            name: "PCB design in KiCad".into(),
            line: "Thu 10 Dec, 14:00, Lab B12".into(),
        },
        Listed {
            id: "w3".into(),
            name: "Arduino first steps".into(),
            line: "Wed 9 Dec, 10:00, A103".into(),
        },
        Listed {
            id: "w4".into(),
            name: "Python for engineers".into(),
            line: "Mon 14 Dec, 14:00, A103".into(),
        },
    ];
    let listed = StoredValue::new(listed);
    let form = ApplyForm::new(crate::screens::apply_form::Answers::new(Callback::new(
        |_| (),
    )));
    let status_form = StatusForm::new();
    let of_status = state.strip_prefix("status:").map(str::to_string);
    if let Some(s) = &of_status {
        crate::screens::application_status::sample(&status_form, s);
    } else if apply {
        crate::screens::apply::sample(&form, &state);
    }
    let offline = apply && matches!(state.as_str(), "offline" | "status:offline");
    let saved_at = StoredValue::new((state == "offline" && !apply).then(|| "08:40".to_string()));
    let pc = use_pc();
    let none = Callback::new(|_| ());
    let page = move |phone: bool| {
        view! {
            <WorkshopPageScreen state=Signal::stored(st.get_value()) phone=phone on_learning=Callback::new(|_| ())
                listed=listed.get_value() on_open=Callback::new(|_| ()) on_back=none on_apply=none
                on_retry=none on_week=none apply=form offline=offline
                on_send=Callback::new(|_| ()) on_apply_retry=none
                status=status_form on_see=none on_withdraw=none on_ticket=Callback::new(|_| ())
                saved_at=saved_at.get_value() />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || page(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::WorkshopManagement, Tool::Media])
                selected=RwSignal::new("workshops")>
                {page(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without Fluent's isolation marks.
    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    fn page(status: &str) -> WorkshopPage {
        serde_json::from_value(serde_json::json!({
            "id": "w", "name": "W", "today": "2026-12-07", "status": status,
            "closes": "date", "closes_at": "2026-12-07T23:59", "seats": 24, "left": 6,
            "first_day": "2026-12-08", "last_day": "2026-12-13", "closed_on": "2026-12-06"
        }))
        .unwrap()
    }

    #[test]
    fn which_answer_keeps_somebody_out() {
        let says = |lang: Lang, v: serde_json::Value| {
            plain(missed_line(lang, &serde_json::from_value(v).unwrap()))
        };
        assert_eq!(
            says(
                Lang::En,
                serde_json::json!({ "key": "igee_student", "op": "is", "want": [true], "mine": [false] })
            ),
            "For IGEE students. Your profile says you aren’t one; if that’s wrong, edit your profile."
        );
        let level = |op: &str, want: &[&str], mine: &[&str]| {
            serde_json::json!({ "key": "level", "label": { "en": "Level", "fr": "Niveau" }, "op": op, "want": want, "mine": mine,
                "options": [{ "value": "Other", "en": "Other", "fr": "Autre" }] })
        };
        assert_eq!(
            says(Lang::En, level("one_of", &["L1", "L2", "Other"], &["L3"])),
            "For people whose profile says “Level: L1, L2 or Other”. Yours says L3; if that’s wrong, edit your profile."
        );
        assert_eq!(
            says(Lang::En, level("is_not", &["L1"], &[])),
            "For people whose profile says “Level: not L1”. Yours doesn’t say; add it there."
        );
        assert!(says(Lang::Fr, level("is", &["Other"], &["L1"])).contains("Niveau\u{a0}: Autre"));
        assert!(
            says(Lang::En, serde_json::json!({ "key": "laptop", "label": { "en": "Do you have a laptop?" }, "op": "is", "want": [true], "mine": [false] }))
                .starts_with("For people whose profile says “Do you have a laptop? Yes”. Yours says No;")
        );
    }

    #[test]
    fn without_a_picture_the_trace_starts_at_applying() {
        let with = |change: &dyn Fn(&mut WorkshopPage)| {
            let mut p = page("tonight");
            p.sessions = vec![
                serde_json::from_value(
                    serde_json::json!({ "day": "2026-12-08", "starts": "14:00" }),
                )
                .unwrap(),
            ];
            change(&mut p);
            p
        };
        let p = with(&|_| ());
        assert!(on_the_trace(&p));
        assert_eq!(plain(footer_line(Lang::En, &p)), "6 of 24 seats left");
        assert_eq!(
            plain(footer_line(Lang::En, &with(&|p| p.left = Some(0)))),
            "All 24 seats taken"
        );
        // Its sessions alone: no session, no closing said, closed, or applied already.
        assert!(!on_the_trace(&with(&|p| p.sessions.clear())));
        assert!(!on_the_trace(&with(&|p| p.closes = Some("by_hand".into()))));
        assert!(!on_the_trace(&with(&|p| p.status = "closed".into())));
        assert!(!on_the_trace(&with(&|p| p.applied = Some("sent".into()))));
    }

    #[test]
    fn the_bar_says_where_applying_stands() {
        assert_eq!(
            plain(footer_line(Lang::En, &page("tonight"))),
            "Closes tonight at 23:59. 6 of 24 seats left"
        );
        assert_eq!(
            plain(footer_line(Lang::En, &page("members"))),
            "For club members"
        );
        assert_eq!(
            plain(footer_line(Lang::En, &page("closed"))),
            "Applications closed on Sun 6 Dec"
        );
        let mut p = page("full");
        p.waiting = Some(4);
        assert_eq!(
            plain(footer_line(Lang::En, &p)),
            "All 24 seats taken. 4 on the waiting list"
        );
        p.applied = Some("sent".into());
        p.applied_on = Some("2026-12-04".into());
        assert_eq!(plain(footer_line(Lang::En, &p)), "Applied Fri 4 Dec");
        let mut over = page("past");
        assert_eq!(
            plain(footer_line(Lang::En, &over)),
            "Took place 8 to 13 Dec"
        );
        over.came = Some(21);
        assert_eq!(
            plain(footer_line(Lang::En, &over)),
            "Took place 8 to 13 Dec. 21 attended"
        );
        assert_eq!(
            plain(footer_line(Lang::Fr, &over)),
            "A eu lieu du 8 au 13 déc. 21 présents"
        );
    }

    #[test]
    fn who_teaches_is_named_when_somebody_does() {
        let names = |n: &[&str]| n.iter().map(|x| x.to_string()).collect::<Vec<_>>();
        let line = |l, n: &[&str]| instructors_line(l, &names(n)).map(plain);
        assert_eq!(line(Lang::En, &[]), None);
        assert_eq!(line(Lang::En, &["Lina"]).unwrap(), "Instructor: Lina");
        assert_eq!(
            line(Lang::En, &["Ayoub", "Lina"]).unwrap(),
            "Instructors: Ayoub, Lina"
        );
        assert_eq!(
            line(Lang::Ar, &["أيوب", "لينا"]).unwrap(),
            "التأطير: أيوب، لينا"
        );
    }

    #[test]
    fn a_session_over_several_days_says_both() {
        let s = PageSession {
            day: Some("2026-12-06".into()),
            ends_day: Some("2026-12-08".into()),
            starts: Some("09:00".into()),
            title: None,
            room: None,
        };
        assert_eq!(
            plain(session_when(Lang::En, &s)),
            "Sun 6 Dec to Tue 8 Dec, 09:00"
        );
    }
}
