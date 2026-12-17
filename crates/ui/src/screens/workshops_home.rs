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

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::{Day, week_heads};
use wameedh_supa::workshops::{Week, WeekItem};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, StateBlock};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq)]
pub enum WeekState {
    Loading,
    Error(String),
    Ready(Box<Week>),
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
    week_heads(lang)[(d.weekday() + 1) % 7]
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
            d.weekday() != 4 || week.items.iter().any(|x| Day::parse(&x.day) == Some(*d))
        })
        .collect()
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
fn next_line(lang: Lang, week: &Week, after: Day) -> Option<String> {
    let (name, day, starts) = week
        .items
        .iter()
        .find(|x| Day::parse(&x.day).is_some_and(|d| d > after))
        .map(|x| (x.name.clone(), x.day.clone(), x.starts.clone()))
        .or_else(|| {
            week.next
                .as_ref()
                .map(|n| (n.name.clone(), n.day.clone(), n.starts.clone()))
        })?;
    let d = Day::parse(&day)?;
    let mut a = FluentArgs::new();
    a.set("day", format!("{} {}", short_day(lang, d), d.day));
    a.set("name", name);
    a.set("time", starts.unwrap_or_default());
    Some(t(lang, "wh-next", Some(&a)))
}

#[component]
fn Card(x: WeekItem) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let title = {
        let x = x.clone();
        move || item_title(ui.lang.get(), &x)
    };
    let caption = {
        let x = x.clone();
        move || item_caption(ui.lang.get(), &x)
    };
    view! {
        <div class="wh-card">
            {x.starts.clone().map(|s| view! { <span class="t-code wh-time">{s}</span> })}
            <span class="t-body-strong wh-name">{title}</span>
            <span class="t-caption wh-caption">{caption}</span>
        </div>
    }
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
    /// -1 for the week before, 1 for the week after.
    on_week: Callback<i32>,
    on_retry: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let week = move || match state.get() {
        WeekState::Ready(w) => Some(*w),
        _ => None,
    };
    let line = move || {
        let first = match week() {
            Some(w) => shown_days(&w).into_iter().next()?,
            // While loading: the Saturday of the week asked for.
            None => {
                let d = Day::parse(&around.get())?;
                d.add_days(-(((d.weekday() + 2) % 7) as i32))
            }
        };
        let mut a = FluentArgs::new();
        a.set("day", day_month(ui.lang.get(), first));
        Some(t(ui.lang.get(), "wh-week", Some(&a)))
    };
    let offline_note = move || {
        (offline.get() && week().is_some()).then(|| {
            let mut a = FluentArgs::new();
            a.set("time", loaded_at.get().unwrap_or_default());
            view! {
                <p class="form-message t-label-regular wh-offline" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{t(ui.lang.get(), "wh-offline", Some(&a))}</span>
                </p>
            }
        })
    };
    let head = move || {
        view! {
            <header class="wh-head">
                <div class="wh-heading">
                    // On a phone the top bar holds the title, search and the bell (73:26936).
                    {(!phone).then(|| view! { <h1 class="t-large-title wh-title">{tr("wh-title")}</h1> })}
                    <p class="t-body wh-week">{line}</p>
                </div>
                {(!phone).then(|| view! {
                    <div class="wh-weeks">
                        <Button label=tr("wh-previous") kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| on_week.run(-1)) />
                        <Button label=tr("wh-next-week") kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| on_week.run(1)) />
                    </div>
                })}
            </header>
        }
    };
    let error = move |code: String| {
        let mut a = FluentArgs::new();
        a.set("code", code);
        view! {
            <StateBlock icon=Icon::Alert title=t(ui.lang.get(), "wh-error", None)
                body=t(ui.lang.get(), "server-error", Some(&a))
                action=Box::new(move || view! {
                    <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                }.into_any()) />
        }
    };
    let pc_body = move || {
        match state.get() {
        WeekState::Loading => view! {
            <div class="wh-loading">
                {(0..3).map(|_| view! {
                    <div class="wh-skel"><div class="sk wh-skel-picture"></div>
                        <div class="sk wh-skel-line"></div><div class="sk wh-skel-short"></div></div>
                }).collect_view()}
            </div>
        }
        .into_any(),
        WeekState::Error(code) => error(code).into_any(),
        WeekState::Ready(w) => {
            let lang = ui.lang.get();
            let today = Day::parse(&w.today);
            let cols = shown_days(&w)
                .into_iter()
                .map(|d| {
                    let items: Vec<WeekItem> = w
                        .items
                        .iter()
                        .filter(|x| Day::parse(&x.day) == Some(d))
                        .cloned()
                        .collect();
                    let mut name = short_day(lang, d).to_string();
                    if today == Some(d) {
                        name = format!("{name}{}", t(lang, "wh-today", None));
                    }
                    let body = if items.is_empty() {
                        view! { <p class="t-body wh-nothing">{t(lang, "wh-nothing", None)}</p> }.into_any()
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
            view! { <div class="wh-days">{cols}</div> }.into_any()
        }
    }
    };
    // The phone's chosen day: the one picked, else today when it's in the week, else the
    // first day with something, else the first day shown.
    let chosen_day = move || {
        let w = week()?;
        let days = shown_days(&w);
        chosen
            .get()
            .and_then(|c| Day::parse(&c))
            .filter(|d| days.contains(d))
            .or_else(|| Day::parse(&w.today).filter(|d| days.contains(d)))
            .or_else(|| {
                days.iter()
                    .copied()
                    .find(|d| w.items.iter().any(|x| Day::parse(&x.day) == Some(*d)))
            })
            .or_else(|| days.first().copied())
    };
    let phone_body = move || match state.get() {
        WeekState::Loading => view! {
            <div class="wh-loading">
                {(0..4).map(|_| view! { <crate::controls::SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
        WeekState::Error(code) => error(code).into_any(),
        WeekState::Ready(w) => {
            let lang = ui.lang.get();
            let Some(on) = chosen_day() else {
                return ().into_any();
            };
            let strip = shown_days(&w)
                .into_iter()
                .map(|d| {
                    let has = w.items.iter().any(|x| Day::parse(&x.day) == Some(d));
                    view! {
                        <button type="button" class="wh-strip-day" class:wh-strip-on=d == on
                            aria-pressed=if d == on { "true" } else { "false" }
                            on:click=move |_| chosen.set(Some(d.iso()))>
                            <span class="t-caption">{short_day(lang, d)}</span>
                            <span class="t-headline wh-strip-number">{d.day}</span>
                            <span class="wh-dot" class:wh-dot-on=has></span>
                        </button>
                    }
                })
                .collect_view();
            let items: Vec<WeekItem> = w
                .items
                .iter()
                .filter(|x| Day::parse(&x.day) == Some(on))
                .cloned()
                .collect();
            let body = if items.is_empty() {
                let mut a = FluentArgs::new();
                a.set("day", t(lang, &format!("wh-day-{}", on.weekday()), None));
                let title = t(lang, "wh-nothing-on", Some(&a));
                view! {
                    <StateBlock icon=Icon::Workshop title=title
                        body=next_line(lang, &w, on).unwrap_or_default() />
                }
                .into_any()
            } else {
                // One group per start time.
                let mut groups: Vec<(Option<String>, Vec<WeekItem>)> = Vec::new();
                for x in items {
                    match groups.last_mut() {
                        Some((s, g)) if *s == x.starts => g.push(x),
                        _ => groups.push((x.starts.clone(), vec![x])),
                    }
                }
                groups
                    .into_iter()
                    .map(|(s, g)| {
                        view! {
                            <div class="wh-slot">
                                <span class="t-label-regular wh-slot-time">{s}</span>
                                <div class="wh-slot-items">
                                    {g.into_iter().map(|x| {
                                        let title = item_title(lang, &x);
                                        let caption = item_caption(lang, &x);
                                        let mine = x.status == "in";
                                        view! {
                                            <div class="wh-item" class:wh-item-in=mine>
                                                <span class="t-body-strong wh-name">{title}</span>
                                                <span class="t-caption wh-caption">{caption}</span>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        }
                    })
                    .collect_view()
                    .into_any()
            };
            view! {
                <div class="wh-strip">{strip}</div>
                <div class="wh-list">{body}</div>
            }
            .into_any()
        }
    };
    view! {
        <div class="wh" class:wh-phone=phone>
            {head}
            {offline_note}
            {move || if phone { phone_body().into_any() } else { pc_body().into_any() }}
        </div>
    }
}

/// Debug page: `#wh-{full,visitor,nothing,loading,offline,error,long}`, Figma's week of 6
/// Dec 2026 (73:27439, 73:26936).
#[cfg(debug_assertions)]
#[component]
pub fn WorkshopsHomePreview(state: String) -> impl IntoView {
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
    let week: Week = serde_json::from_value(serde_json::json!({
        "first": "2026-12-05", "today": "2026-12-07",
        "items": [
            item(first_name, if long { None } else { Some(1) }, "2026-12-08", "14:00", "A103", you),
            item("Git and the terminal", None, "2026-12-08", "14:00", "Lab B12", "open"),
            item("Robotics team meeting", None, "2026-12-08", "16:00", "Lab B12", "members"),
            item("Arduino first steps", None, "2026-12-09", "10:00", "A103", "open"),
            item("PCB design in KiCad", None, "2026-12-10", "14:00", "Lab B12", "tonight"),
            item("Embedded Systems", Some(2), "2026-12-10", "14:00", "A103", you),
        ]
    }))
    .unwrap();
    let st = match state.as_str() {
        "loading" => WeekState::Loading,
        "error" => WeekState::Error("D-503".into()),
        _ => WeekState::Ready(Box::new(week)),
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
    let offline = state == "offline";
    let pc = use_pc();
    let page = move |phone: bool| {
        view! {
            <WorkshopsHome state=Signal::stored(st.get_value()) phone=phone offline=offline
                loaded_at=Some("09:40".to_string()) chosen=chosen around="2026-12-08"
                on_week=Callback::new(|_| ()) on_retry=Callback::new(|_| ()) />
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
