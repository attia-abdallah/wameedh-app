//! P1.01 Workshops, the home (vision pick "home B": the timetable, a dot on days that have
//! a workshop). PC 73:27439: "Workshops", "Week of 6 Dec", Previous week and Next week; a
//! column per day ("7 Mon, today"), each session a card (time, name with its session
//! number, "A103, open to apply"), "Nothing" on an empty day. Phone 73:26936: the days as a
//! strip with dots, the chosen day's sessions by time, a line before each; a day with
//! nothing (73:27139) says so and names the next session. Visitors (73:27025) see what
//! anyone can see. Loading (138:103353), offline (138:103705, the week loaded before),
//! error (138:103536).
//!
//! The week starts on Saturday (R98). Saturday is a school day; only Friday is the weekend
//! (abdallah, 17 Dec), so Saturday to Thursday always show and Friday only when something
//! happens on it.
//!
//! Week or month (abdallah, 17 Dec; Figma 826:405 and 827:336 PC, 828:631 and 828:433
//! phone): the week stays the default; the month shows its weeks from Saturday. A session
//! over several days is one bar across them, like Google Calendar; on a phone it opens the
//! chosen day's list under "Days".
//!
//! All (abdallah, 23 Dec; Figma 924:97082 PC, 924:97293 phone) comes first: every workshop as
//! a wide box, what comes next before the rest and what is over under "Past". A box says
//! what it is, when it is next and where applying stands, with its sessions along the
//! copper trace. The view last chosen opens next time; each loads in its own shape.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::{Day, week_heads};
use wameedh_supa::workshops::{Month, Week, WeekItem, WorkshopPage};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::artwork::WorkshopPicture;
use crate::screens::workshop_page::{footer_line, session_when};

/// What Workshops shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shows {
    #[default]
    All,
    Week,
    Month,
}

impl Shows {
    /// As the device remembers it.
    pub fn key(self) -> &'static str {
        match self {
            Shows::All => "all",
            Shows::Week => "week",
            Shows::Month => "month",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "week" => Shows::Week,
            "month" => Shows::Month,
            _ => Shows::All,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum WeekState {
    All(Vec<WorkshopPage>),
    Loading,
    Error(String),
    Ready(Box<Week>),
    Month(Box<Month>),
}

/// "6 Dec", "6 déc.", "6 ديسمبر".
fn day_month(lang: Lang, d: Day) -> String {
    let f = d.format(lang);
    f.strip_suffix(&format!(" {}", d.year))
        .unwrap_or(&f)
        .to_string()
}

/// "Sun", "Dim.", "الأحد".
fn short_day(lang: Lang, d: Day) -> &'static str {
    week_heads(lang)[(d.weekday() + 2) % 7]
}

/// The same inside a sentence: "Dim. 6 au mar. 8", since French writes its days small.
fn day_inside(lang: Lang, d: Day) -> String {
    match lang {
        Lang::Fr => short_day(lang, d).to_lowercase(),
        _ => short_day(lang, d).to_string(),
    }
}

/// The days a session covers: its day, to its last day when it lasts several.
fn span(x: &WeekItem) -> Option<(Day, Day)> {
    let a = Day::parse(&x.day)?;
    let b = x
        .ends_day
        .as_deref()
        .and_then(Day::parse)
        .filter(|b| *b > a)
        .unwrap_or(a);
    Some((a, b))
}

fn covers(x: &WeekItem, d: Day) -> bool {
    span(x).is_some_and(|(a, b)| a <= d && d <= b)
}

fn several(x: &WeekItem) -> bool {
    span(x).is_some_and(|(a, b)| b > a)
}

/// "Sun 6 to Tue 8".
fn span_line(lang: Lang, x: &WeekItem) -> Option<String> {
    let (a, b) = span(x).filter(|(a, b)| b > a)?;
    let mut f = FluentArgs::new();
    f.set("from", format!("{} {}", short_day(lang, a), a.day));
    f.set("to", format!("{} {}", day_inside(lang, b), b.day));
    Some(t(lang, "wh-span", Some(&f)))
}

/// The days shown: Saturday to Thursday, with Friday when it holds something.
pub fn shown_days(week: &Week) -> Vec<Day> {
    let Some(first) = Day::parse(&week.first) else {
        return Vec::new();
    };
    (0..7)
        .map(|i| first.add_days(i))
        .filter(|d| {
            // Friday (4, Monday is 0) is the weekend; it shows when something is on.
            d.weekday() != 4 || week.items.iter().any(|x| covers(x, *d))
        })
        .collect()
}

/// The Saturday of the week asked for, while it loads.
fn asked_saturday(around: &str) -> Option<Day> {
    let d = Day::parse(around)?;
    Some(d.add_days(-(((d.weekday() + 2) % 7) as i32)))
}

/// A phone's days to press, with a dot under those that hold something.
fn strip_view(
    lang: Lang,
    days: &[Day],
    on: Option<Day>,
    items: &[WeekItem],
    chosen: RwSignal<Option<String>>,
) -> impl IntoView + use<> {
    days.iter()
        .copied()
        .map(|d| {
            let has = items.iter().any(|x| covers(x, d));
            let is_on = on == Some(d);
            view! {
                <button type="button" class="wh-strip-day" class:wh-strip-on=is_on
                    aria-pressed=if is_on { "true" } else { "false" }
                    on:click=move |_| chosen.set(Some(d.iso()))>
                    <span class="t-caption">{short_day(lang, d)}</span>
                    <span class="t-headline wh-strip-number">{d.day}</span>
                    <span class="wh-dot" class:wh-dot-on=has></span>
                </button>
            }
        })
        .collect_view()
}

/// "Embedded Systems, session 1".
fn item_title(lang: Lang, x: &WeekItem) -> String {
    match x.session {
        Some(n) => {
            let mut a = FluentArgs::new();
            a.set("name", x.name.clone());
            a.set("n", n);
            t(lang, "wh-session", Some(&a))
        }
        None => x.name.clone(),
    }
}

/// "A103, open to apply".
fn item_caption(lang: Lang, x: &WeekItem) -> String {
    let status = match x.status.as_str() {
        "in" => Some("wh-in"),
        "open" => Some("wh-open"),
        "tonight" => Some("wh-tonight"),
        "members" => Some("wh-members"),
        "chosen" => Some("wh-chosen"),
        "closed" => Some("wh-closed"),
        _ => None,
    }
    .map(|k| t(lang, k, None));
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    [x.room.clone(), status]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(sep)
}

/// "Next: Tue 8, Embedded Systems at 14:00."
fn next_line(
    lang: Lang,
    items: &[WeekItem],
    next: Option<&(String, String, Option<String>)>,
    after: Day,
) -> Option<String> {
    let (name, day, starts) = items
        .iter()
        .find(|x| Day::parse(&x.day).is_some_and(|d| d > after))
        .map(|x| (x.name.clone(), x.day.clone(), x.starts.clone()))
        .or_else(|| next.cloned())?;
    let d = Day::parse(&day)?;
    let mut a = FluentArgs::new();
    a.set("day", format!("{} {}", day_inside(lang, d), d.day));
    a.set("name", name);
    a.set("time", starts.unwrap_or_default());
    Some(t(lang, "wh-next", Some(&a)))
}

/// Bars in lanes: each one goes in the first lane free from its start (Google Calendar's
/// stacking). Gives (lane, first column, last column) per bar, columns from 0.
fn lanes(bars: &[(usize, usize)]) -> Vec<usize> {
    let mut ends: Vec<usize> = Vec::new();
    bars.iter()
        .map(|&(a, b)| match ends.iter().position(|e| *e < a) {
            Some(l) => {
                ends[l] = b;
                l
            }
            None => {
                ends.push(b);
                ends.len() - 1
            }
        })
        .collect()
}

/// The bars of the items lasting several days, over `days` (columns): (item, first column,
/// last column, lane), sorted by start then length.
fn bars_over(items: &[WeekItem], days: &[Day]) -> Vec<(WeekItem, usize, usize, usize)> {
    let mut found: Vec<(WeekItem, usize, usize)> = items
        .iter()
        .filter(|x| several(x))
        .filter_map(|x| {
            let a = days.iter().position(|d| covers(x, *d))?;
            let b = days.iter().rposition(|d| covers(x, *d))?;
            Some((x.clone(), a, b))
        })
        .collect();
    found.sort_by_key(|(_, a, b)| (*a, usize::MAX - b));
    let l = lanes(&found.iter().map(|(_, a, b)| (*a, *b)).collect::<Vec<_>>());
    found
        .into_iter()
        .zip(l)
        .map(|((x, a, b), l)| (x, a, b, l))
        .collect()
}

/// A workshop's sessions as the week has them, for the search while offline.
pub fn page_items(p: &WorkshopPage) -> Vec<WeekItem> {
    let several = p.sessions.len() > 1;
    let status = match p.applied.as_deref() {
        Some("accepted") => "in",
        _ => p.status.as_str(),
    };
    p.sessions
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            Some(WeekItem {
                workshop: p.id.clone(),
                name: p.name.clone(),
                slug: p.slug.clone(),
                session: several.then_some(i as u32 + 1),
                title: s.title.clone(),
                day: s.day.clone()?,
                ends_day: s.ends_day.clone(),
                starts: s.starts.clone(),
                room: s.room.clone().or_else(|| p.room.clone()),
                status: status.into(),
            })
        })
        .collect()
}

/// "Tue 8 Dec, 14:00, A103": the next session, or the one under way.
pub fn next_when(lang: Lang, p: &WorkshopPage) -> Option<String> {
    if p.status == "past" {
        return None;
    }
    let s = p.sessions.iter().find(|s| {
        s.ends_day
            .as_deref()
            .or(s.day.as_deref())
            .is_some_and(|d| d >= p.today.as_str())
    });
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    let when = s.map(|s| session_when(lang, s));
    let room = s
        .and_then(|s| s.room.clone())
        .or_else(|| p.room.clone())
        .filter(|r| !r.is_empty());
    Some(
        [when, room]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(sep),
    )
    .filter(|l| !l.is_empty())
}

/// "Closes tonight", "You're in", "Took place 8 to 13 Dec".
pub fn stands(lang: Lang, p: &WorkshopPage) -> String {
    if p.status == "past" {
        return footer_line(lang, p);
    }
    let key = match (p.applied.as_deref(), p.status.as_str()) {
        (Some("accepted"), _) => "se-in",
        (Some("waiting"), _) => "se-waiting",
        (Some(_), _) => "se-applied",
        (_, "tonight") => "se-tonight",
        (_, "full") => "wpg-full",
        (_, "members") => "wpg-for-members",
        (_, "chosen") => "wpg-for-chosen",
        (_, "set") => "wpg-for-set",
        (_, "closed") => "se-closed",
        _ => "se-open",
    };
    t(lang, key, None)
}

/// Its sessions along the trace: two to four of them, each day under its via, filled once
/// it's over. More than that is a line: "Six sessions, 8 Dec to 20 Jan".
fn sessions_view(lang: Lang, p: &WorkshopPage) -> Option<AnyView> {
    if p.status == "past" || p.sessions.len() < 2 {
        return None;
    }
    let days: Vec<(Day, bool)> = p
        .sessions
        .iter()
        .filter_map(|s| {
            let last = s.ends_day.as_ref().or(s.day.as_ref())?;
            Some((Day::parse(s.day.as_deref()?)?, *last < p.today))
        })
        .collect();
    if days.len() == p.sessions.len() && days.len() <= 4 {
        let stops = days
            .into_iter()
            .map(|(d, over)| {
                view! {
                    <span class="t-caption wh-stop">
                        <span class="wh-via" class:wh-via-over=over aria-hidden="true"></span>
                        {day_month(lang, d)}
                    </span>
                }
            })
            .collect_view();
        return Some(view! { <span class="wh-stops">{stops}</span> }.into_any());
    }
    let mut a = FluentArgs::new();
    a.set("n", p.sessions.len());
    let count = t(lang, "wpg-sessions", Some(&a));
    let line = match (
        days.iter().map(|d| d.0).min(),
        days.iter().map(|d| d.0).max(),
    ) {
        (Some(from), Some(to)) if to > from => {
            let mut f = FluentArgs::new();
            f.set("from", day_month(lang, from));
            f.set("to", day_month(lang, to));
            let sep = if lang == Lang::Ar { "، " } else { ", " };
            format!("{count}{sep}{}", t(lang, "wh-span", Some(&f)))
        }
        _ => count,
    };
    Some(view! { <span class="t-caption wh-caption">{line}</span> }.into_any())
}

/// A workshop in All.
fn box_view(lang: Lang, phone: bool, p: WorkshopPage) -> impl IntoView {
    let open = expect_context::<Open>().0;
    let id = p.id.clone();
    view! {
        <button type="button" class="wh-box" class:wh-box-phone=phone on:click=move |_| open.run(id.clone())>
            {p.picture.clone().map(|x| view! {
                <WorkshopPicture workshop=p.id.clone() picture=x class="wh-box-picture" />
            })}
            <span class="wh-box-text">
            <span class="t-title wh-name" dir="auto">{p.name.clone()}</span>
            {p.summary.clone().filter(|s| !s.trim().is_empty())
                .map(|s| view! { <span class="t-body wh-caption" dir="auto">{s}</span> })}
            {next_when(lang, &p).map(|w| view! { <span class="t-body wh-name">{w}</span> })}
            <span class="t-caption wh-caption">{stands(lang, &p)}</span>
            {sessions_view(lang, &p)}
            </span>
        </button>
    }
}

fn all_view(lang: Lang, phone: bool, pages: Vec<WorkshopPage>) -> AnyView {
    if pages.is_empty() {
        return view! {
            <StateBlock icon=Icon::Workshop title=t(lang, "wh-none", None) body=String::new() />
        }
        .into_any();
    }
    let (over, ahead): (Vec<_>, Vec<_>) = pages.into_iter().partition(|p| p.status == "past");
    let past = (!over.is_empty()).then(|| {
        view! {
            <h2 class="t-headline wh-past">{t(lang, "se-past", None)}</h2>
            {over.into_iter().map(|p| box_view(lang, phone, p)).collect_view()}
        }
    });
    view! {
        <div class="wh-boxes">
            {ahead.into_iter().map(|p| box_view(lang, phone, p)).collect_view()}
            {past}
        </div>
    }
    .into_any()
}

/// Loading, in the shape of what is coming.
fn loading_view(shows: Shows, phone: bool) -> AnyView {
    match (shows, phone) {
        (Shows::All, _) => view! {
            <div class="wh-boxes" aria-hidden="true">
                {(0..3).map(|_| view! {
                    <div class="wh-box wh-box-skel" class:wh-box-phone=phone>
                        <span class="sk wh-box-picture"></span>
                        <span class="wh-box-text"><span class="sk wh-skel-line"></span>
                            <span class="sk wh-skel-long"></span><span class="sk wh-skel-short"></span></span>
                    </div>
                }).collect_view()}
            </div>
        }
        .into_any(),
        (_, true) => view! {
            <div class="wh-loading">
                {(0..4).map(|_| view! { <crate::controls::SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        (Shows::Week, false) => view! {
            <div class="wh-days" aria-hidden="true">
                {(0..6).map(|i| view! {
                    <div class="wh-day">
                        <span class="sk wh-skel-day"></span>
                        {(0..1 + i % 2).map(|_| view! {
                            <div class="wh-skel"><span class="sk wh-skel-time"></span>
                                <span class="sk wh-skel-fill"></span></div>
                        }).collect_view()}
                    </div>
                }).collect_view()}
            </div>
        }
        .into_any(),
        (Shows::Month, false) => view! {
            <div class="wh-month" aria-hidden="true">
                {(0..5).map(|_| view! {
                    <div class="wh-month-week">
                        {(0..7).map(|_| view! {
                            <div class="wh-month-items"><span class="sk wh-skel-time"></span></div>
                        }).collect_view()}
                    </div>
                }).collect_view()}
            </div>
        }
        .into_any(),
    }
}

/// Opens a session's workshop page (P1.03).
#[derive(Clone, Copy)]
struct Open(Callback<String>);

#[component]
fn Card(x: WeekItem) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = expect_context::<Open>().0;
    let id = x.workshop.clone();
    let title = {
        let x = x.clone();
        move || item_title(ui.lang.get(), &x)
    };
    let caption = {
        let x = x.clone();
        move || item_caption(ui.lang.get(), &x)
    };
    // Over several days the days stand where the time does ("Sun 6 to Tue 8").
    let top = {
        let x = x.clone();
        move || span_line(ui.lang.get(), &x).or_else(|| x.starts.clone())
    };
    view! {
        <button type="button" class="wh-card" on:click=move |_| open.run(id.clone())>
            {move || top().map(|s| view! { <span class="t-code wh-time">{s}</span> })}
            <span class="t-body-strong wh-name">{title}</span>
            <span class="t-caption wh-caption">{caption}</span>
        </button>
    }
}

/// A phone's list of one day: what lasts several days under "Days", then by start time.
fn day_list(lang: Lang, items: &[WeekItem], on: Day) -> Vec<(Option<String>, Vec<WeekItem>)> {
    let mut groups: Vec<(Option<String>, Vec<WeekItem>)> = Vec::new();
    let long: Vec<WeekItem> = items
        .iter()
        .filter(|x| several(x) && covers(x, on))
        .cloned()
        .collect();
    if !long.is_empty() {
        groups.push((Some(t(lang, "wh-days", None)), long));
    }
    for x in items.iter().filter(|x| !several(x) && covers(x, on)) {
        match groups.last_mut() {
            Some((s, g)) if *s == x.starts && !several(&g[0]) => g.push(x.clone()),
            _ => groups.push((x.starts.clone(), vec![x.clone()])),
        }
    }
    groups
}

fn list_view(lang: Lang, groups: Vec<(Option<String>, Vec<WeekItem>)>) -> AnyView {
    let open = expect_context::<Open>().0;
    groups
        .into_iter()
        .map(|(s, g)| {
            view! {
                <div class="wh-slot">
                    <span class="t-label-regular wh-slot-time">{s}</span>
                    <div class="wh-slot-items">
                        {g.into_iter().map(|x| {
                            let title = item_title(lang, &x);
                            let sep = if lang == Lang::Ar { "، " } else { ", " };
                            let caption = [span_line(lang, &x), Some(item_caption(lang, &x))]
                                .into_iter()
                                .flatten()
                                .filter(|s| !s.is_empty())
                                .collect::<Vec<_>>()
                                .join(sep);
                            let mine = x.status == "in";
                            let id = x.workshop.clone();
                            view! {
                                <button type="button" class="wh-item" class:wh-item-in=mine
                                    on:click=move |_| open.run(id.clone())>
                                    <span class="t-body-strong wh-name">{title}</span>
                                    <span class="t-caption wh-caption">{caption}</span>
                                </button>
                            }
                        }).collect_view()}
                    </div>
                </div>
            }
        })
        .collect_view()
        .into_any()
}

#[component]
pub fn WorkshopsHome(
    #[prop(into)] state: Signal<WeekState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// When the week shown was loaded ("09:40"), while offline.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    /// The day open on a phone.
    chosen: RwSignal<Option<String>>,
    /// The day the week was asked around (2026-12-08).
    #[prop(into)]
    around: Signal<String>,
    /// All, the week or the month.
    shows: RwSignal<Shows>,
    /// -1 for the week (or month) before, 1 for the one after.
    on_week: Callback<i32>,
    /// Opens a workshop's page, by its id.
    on_open: Callback<String>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    provide_context(Open(on_open));
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let week = move || match state.get() {
        WeekState::Ready(w) => Some(*w),
        _ => None,
    };
    let month = move || match state.get() {
        WeekState::Month(m) => Some(*m),
        _ => None,
    };
    let line = move || {
        let lang = ui.lang.get();
        if shows.get() == Shows::All {
            return None;
        }
        if shows.get() == Shows::Month {
            let d = month()
                .and_then(|m| Day::parse(&m.month))
                .or_else(|| Day::parse(&around.get()))?;
            return Some(d.month_year(lang));
        }
        let first = match week() {
            Some(w) => shown_days(&w).into_iter().next()?,
            // While loading: the Saturday of the week asked for.
            None => asked_saturday(&around.get())?,
        };
        let mut a = FluentArgs::new();
        a.set("day", day_month(lang, first));
        Some(t(lang, "wh-week", Some(&a)))
    };
    let offline_note = move || {
        (offline.get() && !matches!(state.get(), WeekState::Loading | WeekState::Error(_))).then(
            || {
                let mut a = FluentArgs::new();
                a.set("time", loaded_at.get().unwrap_or_default());
                let key = match shows.get() {
                    Shows::All => "wh-offline-all",
                    Shows::Week => "wh-offline",
                    Shows::Month => "wh-offline-month",
                };
                view! {
                    <p class="form-message t-label-regular wh-offline" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{t(ui.lang.get(), key, Some(&a))}</span>
                    </p>
                }
            },
        )
    };
    let switch = move || {
        let pick = move |to: Shows, key: &'static str| {
            view! {
                <button type="button" class="view t-label"
                    aria-pressed=move || if shows.get() == to { "true" } else { "false" }
                    on:click=move |_| shows.set(to)>{tr(key)}</button>
            }
        };
        view! {
            <div class="views wh-switch" role="group">
                {pick(Shows::All, "wh-show-all")}{pick(Shows::Week, "wh-show-week")}{pick(Shows::Month, "wh-show-month")}
            </div>
        }
    };
    let head = move || {
        let lang = ui.lang.get();
        let all = shows.get() == Shows::All;
        let (before, after) = if shows.get() == Shows::Month {
            ("wh-previous-month", "wh-next-month")
        } else {
            ("wh-previous", "wh-next-week")
        };
        if phone {
            // On a phone the top bar holds the title, search and the bell (73:26936); the
            // week line and the switch share a row (828:631).
            return view! {
                <header class="wh-head wh-head-phone">
                    {(!all).then(|| view! { <p class="t-body wh-week">{line}</p> })}
                    {switch}
                </header>
            }
            .into_any();
        }
        view! {
            <header class="wh-head">
                <div class="wh-heading">
                    <h1 class="t-large-title wh-title">{tr("wh-title")}</h1>
                    {(!all).then(|| view! { <p class="t-body wh-week">{line}</p> })}
                </div>
                {switch}
                {(!all).then(|| view! {
                    <div class="wh-weeks">
                        <Button label=t(lang, before, None) kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| on_week.run(-1)) />
                        <Button label=t(lang, after, None) kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| on_week.run(1)) />
                    </div>
                })}
            </header>
        }
        .into_any()
    };
    let error = move |code: String| {
        let mut a = FluentArgs::new();
        a.set("code", code);
        let key = match shows.get_untracked() {
            Shows::All => "wh-error-all",
            Shows::Week => "wh-error",
            Shows::Month => "wh-error-month",
        };
        view! {
            <StateBlock icon=Icon::Alert title=t(ui.lang.get(), key, None)
                body=t(ui.lang.get(), "server-error", Some(&a))
                action=Box::new(move || view! {
                    <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                }.into_any()) />
        }
    };
    let pc_week = move |w: Week| {
        let lang = ui.lang.get();
        let today = Day::parse(&w.today);
        let days = shown_days(&w);
        let n = days.len();
        let bars = bars_over(&w.items, &days)
            .into_iter()
            .map(|(x, a, b, l)| {
                let style = format!("grid-column: {} / {}; grid-row: {};", a + 1, b + 2, l + 1);
                view! { <div class="wh-bar" style=style><Card x=x /></div> }
            })
            .collect_view();
        let cols = days
            .iter()
            .copied()
            .map(|d| {
                let items: Vec<WeekItem> = w
                    .items
                    .iter()
                    .filter(|x| !several(x) && covers(x, d))
                    .cloned()
                    .collect();
                let long = w.items.iter().any(|x| several(x) && covers(x, d));
                let mut name = short_day(lang, d).to_string();
                if today == Some(d) {
                    name = format!("{name}{}", t(lang, "wh-today", None));
                }
                let body = if items.is_empty() {
                    (!long).then(|| view! { <p class="t-body wh-nothing">{t(lang, "wh-nothing", None)}</p> }).into_any()
                } else {
                    items.into_iter().map(|x| view! { <Card x=x /> }).collect_view().into_any()
                };
                view! {
                    <section class="wh-day">
                        <h2 class="wh-day-head">
                            <span class="t-title wh-day-number">{d.day}</span>
                            <span class="t-label-regular wh-day-name">{name}</span>
                        </h2>
                        {body}
                    </section>
                }
            })
            .collect_view();
        let grid = format!("--wh-n: {n};");
        view! {
            <div class="wh-band" style=grid.clone()>{bars}</div>
            <div class="wh-days" style=grid>{cols}</div>
        }
        .into_any()
    };
    let pc_month = move |m: Month| {
        let lang = ui.lang.get();
        let today = Day::parse(&m.today);
        let (Some(first), Some(last), Some(one)) = (
            Day::parse(&m.first),
            Day::parse(&m.last),
            Day::parse(&m.month),
        ) else {
            return ().into_any();
        };
        let heads = (0..7)
            .map(|i| view! { <span class="t-label-regular wh-month-head">{short_day(lang, first.add_days(i))}</span> })
            .collect_view();
        let mut weeks = Vec::new();
        let mut start = first;
        while start <= last {
            let days: Vec<Day> = (0..7).map(|i| start.add_days(i)).collect();
            let bars = bars_over(&m.items, &days);
            let lanes_used = bars.iter().map(|b| b.3 + 1).max().unwrap_or(0);
            let numbers = days
                .iter()
                .enumerate()
                .map(|(c, d)| {
                    let out = d.month != one.month;
                    let label = if today == Some(*d) {
                        format!("{}{}", d.day, t(lang, "wh-today", None))
                    } else {
                        d.day.to_string()
                    };
                    let style = format!("grid-column: {};", c + 1);
                    view! { <span class="t-label-regular wh-month-number" class:wh-month-out=out style=style>{label}</span> }
                })
                .collect_view();
            let bar_views = bars
                .into_iter()
                .map(|(x, a, b, l)| {
                    let style = format!("grid-column: {} / {}; grid-row: {};", a + 1, b + 2, l + 2);
                    let title = item_title(lang, &x);
                    let room = x.room.clone();
                    let id = x.workshop.clone();
                    view! {
                        <button type="button" class="t-caption wh-month-bar" style=style
                            on:click=move |_| on_open.run(id.clone())>
                            <span class="wh-month-bar-name">{title}</span>
                            {room.map(|r| view! { <span class="wh-month-bar-room">{r}</span> })}
                        </button>
                    }
                })
                .collect_view();
            let singles = days
                .iter()
                .enumerate()
                .map(|(c, d)| {
                    let items: Vec<WeekItem> = m
                        .items
                        .iter()
                        .filter(|x| !several(x) && covers(x, *d))
                        .cloned()
                        .collect();
                    let more = items.len().saturating_sub(2);
                    let style = format!("grid-column: {}; grid-row: {};", c + 1, lanes_used + 2);
                    let lines = items
                        .into_iter()
                        .take(2)
                        .map(|x| {
                            let text = [x.starts.clone(), Some(item_title(lang, &x))]
                                .into_iter()
                                .flatten()
                                .collect::<Vec<_>>()
                                .join(" ");
                            let id = x.workshop.clone();
                            view! {
                                <button type="button" class="t-caption wh-month-line" title=text.clone()
                                    on:click=move |_| on_open.run(id.clone())>{text.clone()}</button>
                            }
                        })
                        .collect_view();
                    let more = (more > 0).then(|| {
                        let mut a = FluentArgs::new();
                        a.set("n", more);
                        view! { <span class="t-caption wh-month-more">{t(lang, "wh-more", Some(&a))}</span> }
                    });
                    view! { <div class="wh-month-items" style=style>{lines}{more}</div> }
                })
                .collect_view();
            weeks.push(view! {
                <div class="wh-month-week">{numbers}{bar_views}{singles}</div>
            });
            start = start.add_days(7);
        }
        view! {
            <div class="wh-month">
                <div class="wh-month-heads">{heads}</div>
                {weeks}
            </div>
        }
        .into_any()
    };
    let pc_body = move || match state.get() {
        WeekState::Loading => loading_view(shows.get(), false),
        WeekState::All(l) => all_view(ui.lang.get(), false, l),
        WeekState::Error(code) => error(code).into_any(),
        WeekState::Ready(w) => pc_week(*w),
        WeekState::Month(m) => pc_month(*m),
    };
    // The phone's chosen day: the one picked, else today when it's shown, else the first
    // day with something, else the first day shown.
    let pick_day = move |days: &[Day], items: &[WeekItem], today: &str| {
        chosen
            .get()
            .and_then(|c| Day::parse(&c))
            .filter(|d| days.contains(d))
            .or_else(|| Day::parse(today).filter(|d| days.contains(d)))
            .or_else(|| {
                days.iter()
                    .copied()
                    .find(|d| items.iter().any(|x| covers(x, *d)))
            })
            .or_else(|| days.first().copied())
    };
    // All, down at what is over (73:27139).
    let to_past = RwSignal::new(false);
    let see_past = Callback::new(move |_: ()| {
        to_past.set(true);
        shows.set(Shows::All);
    });
    Effect::new(move |_| {
        if to_past.get() && matches!(state.get(), WeekState::All(_)) {
            to_past.set(false);
            request_animation_frame(|| {
                if let Ok(Some(past)) = document().query_selector(".wh-past") {
                    past.scroll_into_view();
                }
            });
        }
    });
    let chosen_list = move |lang: Lang,
                            items: &[WeekItem],
                            next: Option<&(String, String, Option<String>)>,
                            on: Day| {
        let groups = day_list(lang, items, on);
        if groups.is_empty() {
            let mut a = FluentArgs::new();
            a.set("day", t(lang, &format!("wh-day-{}", on.weekday()), None));
            let title = t(lang, "wh-nothing-on", Some(&a));
            view! {
                <StateBlock icon=Icon::Workshop title=title
                    body=next_line(lang, items, next, on).unwrap_or_default()
                    action=Box::new(move || view! { <Button label=t(lang, "wh-see-past", None) kind=ButtonKind::Secondary on_click=see_past /> }.into_any()) />
            }
            .into_any()
        } else {
            list_view(lang, groups)
        }
    };
    let phone_body = move || match state.get() {
        WeekState::Loading => {
            // The week's days are known before it loads: they stay, and nothing jumps.
            let days = (shows.get() == Shows::Week).then(|| asked_saturday(&around.get())).flatten().map(|first| {
                let days: Vec<Day> = (0..6).map(|i| first.add_days(i)).collect();
                let on = chosen.get().as_deref().and_then(Day::parse).filter(|d| days.contains(d));
                view! { <div class="wh-strip">{strip_view(ui.lang.get(), &days, on, &[], chosen)}</div> }
            });
            view! { {days} {loading_view(shows.get(), true)} }.into_any()
        }
        WeekState::All(l) => all_view(ui.lang.get(), true, l),
        WeekState::Error(code) => error(code).into_any(),
        WeekState::Ready(w) => {
            let lang = ui.lang.get();
            let days = shown_days(&w);
            let Some(on) = pick_day(&days, &w.items, &w.today) else {
                return ().into_any();
            };
            let strip = strip_view(lang, &days, Some(on), &w.items, chosen);
            let next = w
                .next
                .as_ref()
                .map(|n| (n.name.clone(), n.day.clone(), n.starts.clone()));
            view! {
                <div class="wh-strip">{strip}</div>
                <div class="wh-list">{chosen_list(lang, &w.items, next.as_ref(), on)}</div>
            }
            .into_any()
        }
        WeekState::Month(m) => {
            let lang = ui.lang.get();
            let (Some(first), Some(last), Some(one)) = (
                Day::parse(&m.first),
                Day::parse(&m.last),
                Day::parse(&m.month),
            ) else {
                return ().into_any();
            };
            let mut days = Vec::new();
            let mut d = first;
            while d <= last {
                days.push(d);
                d = d.add_days(1);
            }
            let in_month: Vec<Day> = days
                .iter()
                .copied()
                .filter(|d| d.month == one.month)
                .collect();
            let Some(on) = pick_day(&in_month, &m.items, &m.today) else {
                return ().into_any();
            };
            let today = Day::parse(&m.today);
            let heads = (0..7)
                .map(|i| view! { <span class="t-caption wh-grid-head">{short_day(lang, first.add_days(i))}</span> })
                .collect_view();
            let cells = days
                .into_iter()
                .map(|d| {
                    let out = d.month != one.month;
                    let has = !out && m.items.iter().any(|x| covers(x, d));
                    let is_today = today == Some(d);
                    view! {
                        <button type="button" class="wh-grid-day" class:wh-strip-on=d == on
                            class:wh-month-out=out disabled=out
                            aria-pressed=if d == on { "true" } else { "false" }
                            on:click=move |_| chosen.set(Some(d.iso()))>
                            <span class="t-headline wh-strip-number">{d.day}</span>
                            {if is_today {
                                view! { <span class="t-caption wh-grid-today">{t(lang, "wh-today-short", None)}</span> }.into_any()
                            } else {
                                view! { <span class="wh-dot" class:wh-dot-on=has></span> }.into_any()
                            }}
                        </button>
                    }
                })
                .collect_view();
            view! {
                <div class="wh-grid">{heads}{cells}</div>
                <div class="wh-list">{chosen_list(lang, &m.items, None, on)}</div>
            }
            .into_any()
        }
    };
    view! {
        <div class="wh" class:wh-phone=phone>
            {head}
            {offline_note}
            {move || if phone { phone_body() } else { pc_body() }}
        </div>
    }
}

/// Debug page: `#wh-{full,visitor,nothing,loading,offline,error,long,several,month}`, All as
/// `#wh-{all,allpast,allnone,allloading,alloffline,allerror,alllong}`, `#wh-monthloading`,
/// Figma's week of 6 Dec 2026 (73:27439, 73:26936), the week with the Robotics Days
/// (826:405, 828:631) and December (827:336, 828:433).
#[cfg(debug_assertions)]
#[component]
pub fn WorkshopsHomePreview(state: String) -> impl IntoView {
    provide_context(crate::screens::artwork::debug_pictures());
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let visitor = state == "visitor";
    let you = if visitor { "open" } else { "in" };
    let long = state == "long";
    let first_name = if long {
        "Introduction to embedded systems with STM32, sensors and low-power design"
    } else {
        "Embedded Systems"
    };
    let item = |name: &str, n: Option<u32>, day: &str, at: &str, room: &str, status: &str| {
        serde_json::json!({ "workshop": name, "name": name, "session": n, "day": day,
            "starts": at, "room": room, "status": status })
    };
    let mut items = vec![
        item(
            first_name,
            if long { None } else { Some(1) },
            "2026-12-08",
            "14:00",
            "A103",
            you,
        ),
        item(
            "Git and the terminal",
            None,
            "2026-12-08",
            "14:00",
            "Lab B12",
            "open",
        ),
        item(
            "Robotics team meeting",
            None,
            "2026-12-08",
            "16:00",
            "Lab B12",
            "members",
        ),
        item(
            "Arduino first steps",
            None,
            "2026-12-09",
            "10:00",
            "A103",
            "open",
        ),
        item(
            "PCB design in KiCad",
            None,
            "2026-12-10",
            "14:00",
            "Lab B12",
            "tonight",
        ),
        item(
            "Embedded Systems",
            Some(2),
            "2026-12-10",
            "14:00",
            "A103",
            you,
        ),
    ];
    if state == "several" || state == "month" {
        let mut robotics = item(
            "IGEE Robotics Days",
            None,
            "2026-12-06",
            "09:00",
            "Hall A",
            "open",
        );
        robotics["ends_day"] = "2026-12-08".into();
        items.insert(0, robotics);
    }
    if state == "month" {
        items.push(item(
            "Embedded Systems",
            Some(3),
            "2026-12-13",
            "14:00",
            "A103",
            you,
        ));
        items.push(item(
            "Python for engineers",
            None,
            "2026-12-14",
            "14:00",
            "A103",
            "open",
        ));
        let mut hack = item(
            "C Hackathon",
            None,
            "2026-12-23",
            "09:00",
            "Lab B12",
            "open",
        );
        hack["ends_day"] = "2026-12-26".into();
        items.push(hack);
        items.push(item(
            "Year-end meeting",
            None,
            "2026-12-28",
            "10:00",
            "",
            "chosen",
        ));
    }
    let shows = RwSignal::new(match state.as_str() {
        s if s.starts_with("all") => Shows::All,
        s if s.starts_with("month") => Shows::Month,
        _ => Shows::Week,
    });
    let st = if let Some(all) = state.strip_prefix("all") {
        match all {
            "loading" => WeekState::Loading,
            "error" => WeekState::Error("D-503".into()),
            "none" => WeekState::All(Vec::new()),
            _ => WeekState::All(sample_all(all)),
        }
    } else if state == "monthloading" {
        WeekState::Loading
    } else if state == "month" {
        let m: Month = serde_json::from_value(serde_json::json!({
            "month": "2026-12-01", "first": "2026-11-28", "last": "2027-01-01",
            "today": "2026-12-17", "items": items
        }))
        .unwrap();
        WeekState::Month(Box::new(m))
    } else {
        let week: Week = serde_json::from_value(serde_json::json!({
            "first": "2026-12-05", "today": "2026-12-07", "items": items
        }))
        .unwrap();
        match state.as_str() {
            "loading" => WeekState::Loading,
            "error" => WeekState::Error("D-503".into()),
            _ => WeekState::Ready(Box::new(week)),
        }
    };
    let chosen = RwSignal::new(Some(
        if state == "nothing" {
            "2026-12-07"
        } else {
            "2026-12-08"
        }
        .to_string(),
    ));
    let st = StoredValue::new(st);
    let offline = state.ends_with("offline");
    let pc = use_pc();
    let page = move |phone: bool| {
        view! {
            <WorkshopsHome state=Signal::stored(st.get_value()) phone=phone offline=offline
                loaded_at=Some("09:40".to_string()) chosen=chosen around="2026-12-08"
                shows=shows on_week=Callback::new(|_| ()) on_open=Callback::new(|_| ())
                on_retry=Callback::new(|_| ()) />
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

/// Figma's workshops in All (924:97082).
#[cfg(any(debug_assertions, test))]
fn sample_all(which: &str) -> Vec<WorkshopPage> {
    let s =
        |day: &str, room: &str| serde_json::json!({ "day": day, "starts": "14:00", "room": room });
    let past = which == "past";
    let long = which == "long";
    let mut all = serde_json::json!([
        { "id": "e", "picture": "1", "today": if past { "2026-12-09" } else { "2026-12-07" },
          "name": if long { "Introduction to embedded systems with STM32, sensors and low-power design" } else { "Embedded Systems" },
          "summary": "Program an STM32 from blinking an LED to reading sensors over I2C.",
          "status": "open", "applied": "accepted", "room": "A103",
          "sessions": [s("2026-12-08", "A103"), s("2026-12-10", "A103"), s("2026-12-13", "A103")] },
        { "id": "g", "today": "2026-12-07", "name": "Git and the terminal",
          "summary": "Commits, branches, and working on one project with several people.",
          "status": "open", "sessions": [s("2026-12-08", "Lab B12")] },
        { "id": "p", "picture": "14", "today": "2026-12-07", "name": "PCB design in KiCad",
          "summary": "From a schematic to a board the club can order.", "status": "tonight",
          "sessions": [s("2026-12-10", "Lab B12"), s("2026-12-17", "Lab B12")] }
    ]);
    if let Some(l) = all.as_array_mut() {
        if long {
            l[2]["sessions"] = (8..14)
                .map(|d| s(&format!("2026-12-{d:02}"), "Lab B12"))
                .collect();
        }
        if past {
            l.truncate(1);
            l.push(serde_json::json!({ "id": "a", "today": "2026-12-07", "name": "Arduino first steps",
                "summary": "Your first circuit and sketch on an Arduino Uno.", "status": "past",
                "first_day": "2026-11-28", "last_day": "2026-11-28", "sessions": [s("2026-11-28", "A103")] }));
        }
    }
    serde_json::from_value(all).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn a_box_says_what_comes_next_and_where_applying_stands() {
        let l = sample_all("past");
        // On the 9th the first session is over.
        assert_eq!(
            next_when(Lang::En, &l[0]).map(plain).as_deref(),
            Some("Thu 10 Dec, 14:00, A103")
        );
        assert_eq!(stands(Lang::En, &l[0]), "You’re in");
        assert_eq!(next_when(Lang::En, &l[1]), None);
        assert_eq!(plain(stands(Lang::En, &l[1])), "Took place on Sat 28 Nov");
        let l = sample_all("");
        assert_eq!(stands(Lang::En, &l[1]), "Open to apply");
        assert_eq!(stands(Lang::En, &l[2]), "Closes tonight");
    }

    #[test]
    fn a_workshop_gives_its_sessions_to_the_search() {
        let l = page_items(&sample_all("")[0]);
        assert_eq!(l.len(), 3);
        assert_eq!((l[1].session, l[1].status.as_str()), (Some(2), "in"));
        assert_eq!(page_items(&sample_all("")[1])[0].session, None);
    }

    #[test]
    fn the_view_is_remembered() {
        for s in [Shows::All, Shows::Week, Shows::Month] {
            assert_eq!(Shows::from_key(s.key()), s);
        }
        assert_eq!(Shows::from_key(""), Shows::All);
    }

    fn at(day: &str, ends: Option<&str>) -> WeekItem {
        WeekItem {
            workshop: "w".into(),
            name: "W".into(),
            slug: None,
            session: None,
            title: None,
            day: day.into(),
            ends_day: ends.map(Into::into),
            starts: None,
            room: None,
            status: "open".into(),
        }
    }

    #[test]
    fn bars_stack_in_the_first_free_lane() {
        assert_eq!(lanes(&[(0, 2), (1, 3), (3, 4), (5, 6)]), vec![0, 1, 0, 0]);
    }

    #[test]
    fn a_bar_is_cut_to_the_days_shown() {
        let days: Vec<Day> = (0..7)
            .map(|i| Day::parse("2026-12-19").unwrap().add_days(i))
            .collect();
        let bars = bars_over(
            &[at("2026-12-23", Some("2026-12-26")), at("2026-12-20", None)],
            &days,
        );
        assert_eq!(bars.len(), 1);
        assert_eq!((bars[0].1, bars[0].2, bars[0].3), (4, 6, 0));
    }

    #[test]
    fn the_week_asked_for_starts_on_its_saturday() {
        for day in ["2026-12-05", "2026-12-08", "2026-12-11"] {
            assert_eq!(asked_saturday(day).unwrap().iso(), "2026-12-05");
        }
        assert_eq!(asked_saturday("2026-12-12").unwrap().iso(), "2026-12-12");
    }

    #[test]
    fn friday_shows_when_something_lasts_over_it() {
        let w = Week {
            first: "2026-12-19".into(),
            today: "2026-12-19".into(),
            items: vec![at("2026-12-23", Some("2026-12-26"))],
            next: None,
        };
        assert_eq!(shown_days(&w).len(), 7);
    }
}
