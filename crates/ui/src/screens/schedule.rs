//! P7.10 My schedule (294:41822): someone's own week, their group's timetable with what they
//! changed over it. Phone: now and next over a day at a time, or the week small; PC: the week,
//! where dragging on an empty time adds one. What a time is called is only for its person.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::schedule::{ClubSession, OutSubject, OwnTime, Piece, ScheduleWeek, State};
use wameedh_supa::timetables::{Class, Group, PeriodKind};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, Select, SelectOption, Sheet, SkeletonRow,
    StateBlock, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{capital, day as said_day, not_loaded, offline_line, whole};
use crate::screens::own_subjects::{SubjectActs, SubjectSheets, SubjectsForm, Took};
use crate::screens::sessions::{DateTimeSheet, PickBox, clean_time, ends_after};
use crate::screens::timetable_sheets::{Choose, Saving, end_before, failure};
use crate::screens::timetables::{
    DayWords, beside, class_line, day_name, minutes, place, whole_words,
};
use crate::shared::load::Load;

pub type ScheduleState = Load<ScheduleWeek>;

/// The Saturday this day's week starts on.
pub fn saturday(d: Day) -> Day {
    d.add_days(-i32::from(day_of(d)))
}

/// Where a day is in its week: 0 is Saturday.
pub fn day_of(d: Day) -> u8 {
    ((d.weekday() + 2) % 7) as u8
}

/// "09:05" for 545.
pub fn clock(m: i32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

/// What is looked at.
#[derive(Clone, Copy)]
pub struct Look {
    /// The Saturday of the week shown.
    pub week: RwSignal<Day>,
    /// The day a phone shows: 0 is Saturday.
    pub day: RwSignal<u8>,
    /// A phone shows the whole week, small.
    pub grid: RwSignal<bool>,
}

impl Look {
    pub fn new(today: Day) -> Self {
        Self {
            week: RwSignal::new(saturday(today)),
            day: RwSignal::new(day_of(today)),
            grid: RwSignal::new(false),
        }
    }
    pub fn today(&self, today: Day) {
        self.week.set(saturday(today));
        self.day.set(day_of(today));
    }
}

fn state_word(lang: Lang, s: State) -> String {
    let key = match s {
        State::Away => "sch-away",
        State::Class => "sch-in-class",
        State::Free => "sch-free",
    };
    t(lang, key, None)
}

/// The class, what they called it, or "Not available".
fn title(lang: Lang, p: &Piece) -> String {
    p.subject
        .clone()
        .or_else(|| p.label.clone())
        .unwrap_or_else(|| state_word(lang, p.state))
}

/// "Lecture, Amphi A"; "Every week, your change"; with a name of their own, what it is first.
fn line(lang: Lang, p: &Piece) -> String {
    if p.own.is_none() {
        let what = class_line(lang, &as_class(p));
        // Taken with another group: which one.
        let Some(level) = p.level.clone() else {
            return what;
        };
        let mut a = FluentArgs::new();
        a.set(
            "name",
            place(
                lang,
                &Group {
                    level,
                    group: p.group.clone(),
                },
            ),
        );
        let with = t(lang, "sch-with", Some(&a));
        return [what, with]
            .into_iter()
            .filter(|x| !x.is_empty())
            .collect::<Vec<_>>()
            .sentences();
    }
    let key = if p.every {
        "sch-your-every"
    } else {
        "sch-your-week"
    };
    let yours = t(lang, key, None);
    match p.label {
        Some(_) => [state_word(lang, p.state), yours].sentences(),
        None => yours,
    }
}

fn as_class(p: &Piece) -> Class {
    Class {
        day: p.day,
        from: p.from.clone(),
        to: p.to.clone(),
        subject: p.subject.clone().unwrap_or_default(),
        kind: p.kind,
        room: p.room.clone(),
        ..Class::default()
    }
}

/// A stretch of today: something, or free.
#[derive(Debug, Clone, PartialEq)]
struct Slot {
    from: i32,
    /// None: nothing else today.
    to: Option<i32>,
    piece: Option<Piece>,
}

/// What there is now and what comes after it. A break of a quarter of an hour isn't free time.
fn now_and_next(today: &[Piece], now: i32) -> (Slot, Option<Slot>) {
    let mut busy: Vec<_> = today.iter().filter(|p| p.state != State::Free).collect();
    busy.sort_by_key(|p| minutes(&p.from));
    let slot = |p: &Piece| Slot {
        from: minutes(&p.from),
        to: Some(minutes(&p.to)),
        piece: Some(p.clone()),
    };
    let after = |m: i32| busy.iter().find(|p| minutes(&p.from) >= m).copied();
    let free = |m: i32| Slot {
        from: m,
        to: after(m).map(|p| minutes(&p.from)),
        piece: None,
    };
    let here = busy
        .iter()
        .find(|p| minutes(&p.from) <= now && now < minutes(&p.to));
    let first = here.map_or_else(|| free(now), |p| slot(p));
    let next = first.to.map(|end| match after(end) {
        Some(p) if minutes(&p.from) - end <= 15 => slot(p),
        _ => free(end),
    });
    (first, next)
}

/// The sessions at the club take time like a class does, when they say until when.
fn at_the_club(sessions: &[ClubSession]) -> impl Iterator<Item = Piece> + '_ {
    sessions.iter().filter_map(|c| {
        Some(Piece {
            day: c.day,
            from: c.from.clone(),
            to: c.to.clone()?,
            state: State::Class,
            subject: Some(c.name.clone()),
            room: c.room.clone(),
            ..Piece::default()
        })
    })
}

/// The days shown: Saturday to Thursday, and Friday when something is on it or it is today.
fn days(w: &ScheduleWeek, week: Day, today: Day) -> Vec<u8> {
    let friday = w.pieces.iter().any(|p| p.day == 6) || week.add_days(6) == today;
    (0..=6).filter(|d| *d < 6 || friday).collect()
}

/// "Tue 15 Dec".
fn dated(lang: Lang, d: Day, today: Day) -> String {
    capital(&said_day(lang, &d.iso(), today.year))
}

/// The letter a small column has room for; the other languages' short names fit.
fn small_name(lang: Lang, d: u8) -> String {
    match lang {
        Lang::Ar => ["س", "ح", "ن", "ث", "ر", "خ", "ج"][usize::from(d.min(6))].into(),
        _ => day_name(lang, d),
    }
}

/// Where a form opens on PC: beside what was pressed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    left: f64,
    right: f64,
    top: f64,
}

impl At {
    fn of(el: &web_sys::Element) -> Self {
        let r = el.get_bounding_client_rect();
        Self {
            left: r.left(),
            right: r.right(),
            top: r.top(),
        }
    }
}

/// How wide the form is on PC, and the room around it.
const WIDE: f64 = 320.0;
const ROOM: f64 = 8.0;

/// Beside it, where there is room; `rtl` tries the left first.
fn beside_it(at: At, window: f64, rtl: bool) -> f64 {
    let (after, before) = (at.right + ROOM, at.left - ROOM - WIDE);
    let fits = |x: f64| x >= ROOM && x + WIDE + ROOM <= window;
    let order = if rtl {
        [before, after]
    } else {
        [after, before]
    };
    order
        .into_iter()
        .find(|x| fits(*x))
        .unwrap_or((window - WIDE - 2.0 * ROOM).max(0.0))
}

/// A time of one's own, as it is being written.
#[derive(Clone, Copy)]
pub struct TimeForm {
    pub saving: Saving,
    base: RwSignal<Option<OwnTime>>,
    /// The day is chosen here: nothing said which.
    ask_day: RwSignal<bool>,
    day: RwSignal<String>,
    from: RwSignal<String>,
    to: RwSignal<String>,
    kind: RwSignal<State>,
    every: RwSignal<bool>,
    label: RwSignal<String>,
    /// The class pressed: its subject can leave the week for good.
    class: RwSignal<Option<Piece>>,
    at: RwSignal<Option<At>>,
}

impl TimeForm {
    pub fn new() -> Self {
        Self {
            saving: Saving::new(),
            base: RwSignal::new(None),
            ask_day: RwSignal::new(false),
            day: RwSignal::new("0".into()),
            from: RwSignal::new(String::new()),
            to: RwSignal::new(String::new()),
            kind: RwSignal::new(State::Away),
            every: RwSignal::new(false),
            label: RwSignal::new(String::new()),
            class: RwSignal::new(None),
            at: RwSignal::new(None),
        }
    }
    fn fill(&self, o: &OwnTime, ask_day: bool, at: Option<At>) {
        self.base.set((!o.id.is_empty()).then(|| o.clone()));
        self.ask_day.set(ask_day);
        self.day.set(o.day.to_string());
        self.from.set(o.from.clone());
        self.to.set(o.to.clone());
        self.kind.set(o.kind);
        self.every.set(o.every);
        self.label.set(o.label.clone().unwrap_or_default());
        self.class.set(None);
        self.at.set(at);
        self.saving.show();
    }
    /// The day it is on: 0 is Saturday.
    pub fn on(&self) -> u8 {
        self.day.get_untracked().parse().unwrap_or_default()
    }
    pub fn written(&self) -> OwnTime {
        untrack(|| OwnTime {
            id: self
                .base
                .with(|b| b.as_ref().map(|b| b.id.clone()))
                .unwrap_or_default(),
            day: self.on(),
            from: self.from.get(),
            to: self.to.get(),
            kind: self.kind.get(),
            every: self.every.get(),
            label: Some(self.label.get().trim().to_string()).filter(|l| !l.is_empty()),
        })
    }
    /// As it would stand in the week, while its form is open.
    fn draft(&self) -> Option<Piece> {
        self.saving.open.get().then(|| Piece {
            day: self.day.get().parse().unwrap_or_default(),
            from: self.from.get(),
            to: self.to.get(),
            state: self.kind.get(),
            label: Some(self.label.get().trim().to_string()).filter(|l| !l.is_empty()),
            own: Some(
                self.base
                    .with(|b| b.as_ref().map(|b| b.id.clone()))
                    .unwrap_or_default(),
            ),
            ..Piece::default()
        })
    }
}

impl Default for TimeForm {
    fn default() -> Self {
        Self::new()
    }
}

/// What the section does when it is asked.
#[derive(Clone, Copy)]
pub struct Acts {
    /// The form, as written.
    pub on_save: Callback<()>,
    pub on_remove: Callback<OwnTime>,
    /// Puts back what was just removed.
    pub on_undo: Callback<()>,
    /// Opens the profile, to say which group.
    pub on_group: Callback<()>,
}

/// The pixels an hour takes in the week, on PC and on a phone.
const HOUR: f64 = 52.0;
const SMALL: f64 = 36.0;

/// The hours shown: 8 to `end`, or as long as something lasts.
fn hours(pieces: &[Piece], end: i32) -> (i32, i32) {
    let first = pieces.iter().map(|p| minutes(&p.from) / 60).min();
    let last = pieces.iter().map(|p| (minutes(&p.to) + 59) / 60).max();
    (first.unwrap_or(8).min(8), last.unwrap_or(end).max(end))
}

/// The week on PC: pressing something changes it, dragging on an empty time adds one.
#[component]
pub fn Grid(
    week: ScheduleWeek,
    first_day: Day,
    today: Day,
    form: TimeForm,
    /// None: it only reads.
    on_open: Option<Callback<(Piece, At)>>,
    on_drag: Option<Callback<(u8, i32, i32, At)>>,
    /// Someone else's: what they changed only says its state.
    #[prop(optional)]
    another: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let days = days(&week, first_day, today);
    let (first, last) = hours(&week.pieces, 17);
    let top = move |m: i32| 34.0 + f64::from(m - first * 60) / 60.0 * HOUR;
    let tall = |from: i32, to: i32| (f64::from(to - from) / 60.0 * HOUR - 4.0).max(20.0);
    // The day being dragged on, where it began and where it is.
    let drag = RwSignal::new(None::<(u8, i32, i32)>);
    let span = |a: i32, b: i32| {
        let (from, to) = (a.min(b) / 15 * 15, (a.max(b) + 14) / 15 * 15);
        // A press alone is an hour.
        if to - from <= 15 {
            (from, (from + 60).min(23 * 60 + 45))
        } else {
            (from, to)
        }
    };
    let lines = (first..=last)
        .map(|h| {
            let y = 32.0 + f64::from(h - first) * HOUR;
            view! {
                <span class="tt-hour t-caption" style:inset-block-start=format!("{y}px")><span>{format!("{h:02}:00")}</span></span>
            }
        })
        .collect_view();
    let columns = days
        .iter()
        .map(|&d| {
            let of_day: Vec<_> = week.pieces.iter().filter(|p| p.day == d).cloned().collect();
            let classes: Vec<_> = of_day.iter().map(as_class).collect();
            let blocks = beside(&classes)
                .into_iter()
                .zip(of_day)
                .map(|((n, of), p)| {
                    let style = format!(
                        "inset-block-start:{:.1}px;block-size:{:.1}px;inset-inline-start:calc({n} * (100% - 3px) / {of} + 3px);inline-size:calc((100% - 3px) / {of} - 3px)",
                        top(minutes(&p.from)),
                        tall(minutes(&p.from), minutes(&p.to))
                    );
                    let name = title(lang, &p);
                    let what = match another && p.own.is_some() {
                        true => String::new(),
                        false => line(lang, &p),
                    };
                    let time = format!("\u{2066}{}\u{2013}{}\u{2069}", p.from, p.to);
                    let said = [name.clone(), time, what.clone()]
                        .into_iter()
                        .filter(|x| !x.is_empty())
                        .collect::<Vec<_>>()
                        .sentences();
                    let own = p.own.clone();
                    // The one being changed is drawn as it is written.
                    let changing = move || {
                        own.is_some() && form.saving.open.get()
                            && form.base.with(|b| b.as_ref().map(|b| &b.id) == own.as_ref())
                    };
                    let mine = p.own.is_some();
                    let inside = view! {
                        <span class="t-label tt-subject" dir="auto">{whole_words(&name)}</span>
                        <span class="t-caption tt-what">{what}</span>
                    };
                    match on_open {
                        Some(open) => view! {
                            <button type="button" class="tt-block" class:sch-own=mine class:sch-hidden=changing
                                style=style title=said.clone() aria-label=said
                                on:click=move |ev| {
                                    let el = event_target::<web_sys::Element>(&ev);
                                    let el = el.closest(".tt-block").ok().flatten().unwrap_or(el);
                                    open.run((p.clone(), At::of(&el)));
                                }>{inside}</button>
                        }
                        .into_any(),
                        None => view! { <div class="tt-block" class:sch-own=mine style=style title=said>{inside}</div> }.into_any(),
                    }
                })
                .collect_view();
            let minute = move |ev: &leptos::ev::PointerEvent| {
                let el = event_target::<web_sys::Element>(ev);
                let el = el.closest(".tt-col").ok().flatten().unwrap_or(el);
                let y = f64::from(ev.client_y()) - el.get_bounding_client_rect().top();
                let m = first * 60 + ((y - 34.0) / HOUR * 60.0) as i32;
                (m.clamp(first * 60, (last * 60).min(23 * 60 + 45)), el)
            };
            let down = move |ev: leptos::ev::PointerEvent| {
                let el = event_target::<web_sys::Element>(&ev);
                if on_drag.is_none() || ev.button() != 0 || !el.class_list().contains("tt-col") {
                    return;
                }
                let (m, el) = minute(&ev);
                // A finger scrolls the page: only its press counts, when it is lifted.
                if ev.pointer_type() == "mouse" {
                    let _ = el.set_pointer_capture(ev.pointer_id());
                    ev.prevent_default();
                }
                drag.set(Some((d, m, m)));
            };
            let moved = move |ev: leptos::ev::PointerEvent| {
                if ev.pointer_type() == "mouse" && drag.with_untracked(Option::is_some) {
                    let (m, _) = minute(&ev);
                    drag.update(|x| if let Some(x) = x { x.2 = m });
                }
            };
            let up = move |ev: leptos::ev::PointerEvent| {
                let Some((d, a, b)) = drag.get_untracked() else { return };
                drag.set(None);
                let (_, el) = minute(&ev);
                let (from, to) = span(a, b);
                if let Some(run) = on_drag {
                    let at = At { top: el.get_bounding_client_rect().top() + top(from), ..At::of(&el) };
                    run.run((d, from, to, at));
                }
            };
            let new = move || {
                let (from, to, name) = match (drag.get(), form.draft()) {
                    (Some((x, a, b)), _) if x == d => {
                        let (from, to) = span(a, b);
                        (from, to, format!("\u{2066}{}\u{2013}{}\u{2069}", clock(from), clock(to)))
                    }
                    (None, Some(p)) if p.day == d && minutes(&p.from) < minutes(&p.to) => {
                        (minutes(&p.from), minutes(&p.to), title(lang, &p))
                    }
                    _ => return None,
                };
                let style = format!("inset-block-start:{:.1}px;block-size:{:.1}px;inset-inline:3px", top(from), tall(from, to));
                Some(view! {
                    <div class="tt-block tt-new" style=style><span class="t-label tt-subject" dir="auto">{name}</span></div>
                })
            };
            let date = first_day.add_days(i32::from(d));
            view! {
                <div class="tt-col" class:sch-adds=on_drag.is_some() role="group" aria-label=dated(lang, date, today)
                    on:pointerdown=down on:pointermove=moved on:pointerup=up on:pointercancel=move |_| drag.set(None)>
                    <span class="tt-head t-label" aria-current=(date == today).then_some("date")>{format!("{} {}", day_name(lang, d), date.day)}</span>
                    {blocks}
                    {new}
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="tt-week sch-week" style:block-size=format!("{}px", 40.0 + f64::from(last - first) * HOUR)>
            {lines}
            <div class="tt-cols">{columns}</div>
        </div>
    }
}

/// The whole week on a phone: when, not what. A day opens when it is pressed.
#[component]
fn SmallWeek(
    week: ScheduleWeek,
    first_day: Day,
    today: Day,
    /// The time now, when it is this week.
    now: Option<i32>,
    on_day: Callback<u8>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let (first, last) = hours(&week.pieces, 18);
    let first = first / 2 * 2;
    let y = move |m: i32| 32.0 + f64::from(m - first * 60) / 60.0 * SMALL;
    let away = week
        .pieces
        .iter()
        .any(|p| p.own.is_some() && p.state == State::Away);
    let lines = (first..=last)
        .step_by(2)
        .map(|h| view! {
            <span class="tt-hour t-caption" style:inset-block-start=format!("{}px", y(h * 60))><span>{h}</span></span>
        })
        .collect_view();
    let columns = days(&week, first_day, today)
        .into_iter()
        .map(|d| {
            let date = first_day.add_days(i32::from(d));
            let of_day: Vec<_> = week.pieces.iter().filter(|p| p.day == d && p.state != State::Free).collect();
            let said = std::iter::once(dated(lang, date, today))
                .chain(of_day.iter().map(|p| format!("{} \u{2066}{}\u{2013}{}\u{2069}", title(lang, p), p.from, p.to)))
                .collect::<Vec<_>>()
                .sentences();
            let blocks = of_day
                .iter()
                .map(|p| {
                    let (a, b) = (minutes(&p.from), minutes(&p.to));
                    view! {
                        <span class="sch-bit" class:sch-own=p.own.is_some()
                            style:inset-block-start=format!("{:.1}px", y(a) + 1.0)
                            style:block-size=format!("{:.1}px", (f64::from(b - a) / 60.0 * SMALL - 3.0).max(6.0))></span>
                    }
                })
                .collect_view();
            let here = date == today;
            let line = now
                .filter(|m| here && (first * 60..=last * 60).contains(m))
                .map(|m| view! { <span class="sch-line" style:inset-block-start=format!("{:.1}px", y(m))></span> });
            view! {
                <button type="button" class="tt-col sch-small-day" aria-label=said on:click=move |_| on_day.run(d)>
                    <span class="tt-head t-caption" class:sch-today=here>{small_name(lang, d)}</span>
                    {blocks}
                    {line}
                </button>
            }
        })
        .collect_view();
    view! {
        <div class="tt-week sch-small" style:block-size=format!("{}px", y(last * 60) + 8.0)>
            {lines}
            <div class="tt-cols">{columns}</div>
        </div>
        {away.then(|| view! { <p class="sch-note t-caption">{t(lang, "sch-dashed", None)}</p> })}
    }
}

/// The form of a time of one's own: a sheet on a phone, beside the time on PC.
#[component]
fn TimeSheet(
    form: TimeForm,
    acts: Acts,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] week: Signal<Day>,
    today: Day,
    /// The class pressed leaves the week for good.
    on_take: Callback<Piece>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let open = form.saving.open;
    let take = move || {
        form.class.get().filter(|p| p.subject.is_some()).map(|p| {
            let mut a = FluentArgs::new();
            a.set("name", p.subject.clone().unwrap_or_default());
            let word = t(ui.lang.get(), "sch-take-for-good", Some(&a));
            let kind = if phone {
                ButtonKind::Quiet
            } else {
                ButtonKind::Secondary
            };
            view! {
                <Button label=word kind=kind disabled=offline on_click=Callback::new(move |_| {
                    open.set(false);
                    on_take.run(p.clone());
                }) />
            }
        })
    };
    let sheet_title = Signal::derive(move || {
        let d = form.day.get().parse().unwrap_or(0);
        dated(ui.lang.get(), week.get().add_days(d), today)
    });
    let days = Signal::derive(move || {
        let lang = ui.lang.get();
        (0..=6_u8)
            .map(|d| SelectOption {
                value: d.to_string(),
                label: dated(lang, week.get().add_days(i32::from(d)), today),
            })
            .collect::<Vec<_>>()
    });
    let wrong =
        move || !ends_after(&form.from.get(), &form.to.get()) || form.from.get() == form.to.get();
    let go = Callback::new(move |_: ()| {
        let o = form.written();
        if clean_time(&o.from).is_none() || o.from >= o.to {
            return;
        }
        if form.base.with_untracked(|b| b.as_ref() == Some(&o)) {
            open.set(false);
            return;
        }
        acts.on_save.run(());
    });
    let old = Signal::derive(move || form.base.with(Option::is_some));
    let remove = Callback::new(move |_: ()| {
        if let Some(b) = form.base.get_untracked() {
            open.set(false);
            acts.on_remove.run(b);
        }
    });
    let clock_open = RwSignal::new(false);
    let clock_on = RwSignal::new("start");
    let no_day = RwSignal::new(String::new());
    let pick_time = move |on: &'static str| {
        Callback::new(move |_| {
            clock_on.set(on);
            clock_open.set(true);
        })
    };
    let el = NodeRef::<leptos::html::Div>::new();
    if !phone {
        // Beside what was pressed, and whole in the window.
        Effect::new(move |_| {
            let (Some(at), true) = (form.at.get(), open.get()) else {
                return;
            };
            request_animation_frame(move || {
                let Some(d) = el
                    .try_get_untracked()
                    .flatten()
                    .and_then(|e| e.closest("dialog").ok().flatten())
                    .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                else {
                    return;
                };
                let size = |v: Result<wasm_bindgen::JsValue, _>| {
                    v.ok().and_then(|v| v.as_f64()).unwrap_or(0.0)
                };
                let (w, h) = (size(window().inner_width()), size(window().inner_height()));
                let rtl = ui.lang.get_untracked() == Lang::Ar;
                let y = at
                    .top
                    .min(h - f64::from(d.offset_height()) - 16.0)
                    .max(16.0);
                let _ = d
                    .style()
                    .set_property("--sch-x", &format!("{:.0}px", beside_it(at, w, rtl)));
                let _ = d.style().set_property("--sch-y", &format!("{y:.0}px"));
            });
        });
    }
    let kinds = vec![
        (State::Away, "sch-away"),
        (State::Class, "sch-in-class"),
        (State::Free, "sch-free"),
    ];
    let weeks = vec![(false, "sch-this-week"), (true, "tt-every-week")];
    let actions = move || {
        let save = view! { <Button label=tr("profile-save") busy=form.saving.going disabled=offline on_click=go /> };
        let off = view! {
            <Show when=move || old.get()>
                <Button label=tr("sch-remove") kind=ButtonKind::Quiet disabled=offline on_click=remove />
            </Show>
        };
        if phone {
            view! { <span class="ct-wide-action tt-ends">{save} {off} {take}</span> }.into_any()
        } else {
            view! { {off} {save} }.into_any()
        }
    };
    view! {
        <Sheet open=open title=sheet_title form=true actions=Box::new(move || actions().into_any())>
            <div class="ct-sheet tt-form sch-form" node_ref=el>
                {move || failure(ui.lang.get(), form.saving.failed.get())}
                <Show when=move || form.ask_day.get()>
                    <Select label=tr("tt-day") options=days value=form.day />
                </Show>
                <div class="tt-two">
                    <PickBox label=tr("tt-from") shown=form.from on_click=pick_time("start") />
                    <PickBox label=tr("tt-to") shown=form.to on_click=pick_time("end") />
                </div>
                {move || wrong().then(|| end_before(ui.lang.get(), form.from.get()))}
                <Choose label=tr("sch-you-are") value=form.kind options=kinds />
                <TextField label=tr("sch-label") value=form.label autocomplete="off" />
                <Choose label=tr("tt-weeks") value=form.every options=weeks />
                {(!phone).then(|| view! { <span class="sch-take">{take}</span> })}
            </div>
        </Sheet>
        <DateTimeSheet open=clock_open day=no_day starts=form.from ends=form.to
            marked=Signal::stored(Vec::new()) focus=clock_on times_only=true />
    }
}

/// Holidays and exams, and what they stop; a group whose timetable isn't there yet.
pub fn year_note(lang: Lang, w: &ScheduleWeek, this_year: i32) -> Option<impl IntoView + use<>> {
    let mut lines: Vec<String> = w
        .periods
        .iter()
        .filter(|p| p.kind != PeriodKind::Mark)
        .map(|p| {
            let mut a = FluentArgs::new();
            a.set("name", p.name.clone());
            a.set("day", said_day(lang, &p.to, this_year));
            t(lang, "sch-until", Some(&a))
        })
        .collect();
    if lines.is_empty()
        && !w.known
        && let Some(level) = w.level.clone().filter(|l| l != "Other")
    {
        let mut a = FluentArgs::new();
        let group = w.group.clone();
        a.set("name", place(lang, &Group { level, group }));
        lines.push(t(lang, "sch-not-yet", Some(&a)));
    }
    (!lines.is_empty()).then(|| {
        view! {
            <p class="form-message t-label-regular" role="status">
                <IconView icon=Icon::Alert size=18 />
                <span>{lines.sentences()}</span>
            </p>
        }
    })
}

#[component]
pub fn Schedule(
    #[prop(into)] state: Signal<ScheduleState>,
    look: Look,
    today: Day,
    /// "13:20".
    #[prop(into)]
    now: Signal<String>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    form: TimeForm,
    acts: Acts,
    /// What was just removed, while it can come back.
    #[prop(into)]
    gone: Signal<Option<OwnTime>>,
    subjects: SubjectsForm,
    subject_acts: SubjectActs,
    /// The subject that just left their week.
    #[prop(into)]
    took: Signal<Option<Took>>,
    /// The debug page: the menu open.
    #[prop(optional)]
    menu_open: bool,
    #[prop(into)] remove_failed: Signal<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let Look { week, day, grid } = look;
    let ready = Memo::new(move |_| match state.get() {
        ScheduleState::Ready(w) => Some(w),
        _ => None,
    });
    let writes = Signal::derive(move || {
        ready.with(|w| w.as_ref().is_some_and(|w| w.edit)) && !offline.get()
    });
    let this_week = Signal::derive(move || week.get() == saturday(today));
    // Without a group and with nothing of their own, there is no week to show.
    let empty = Memo::new(move |_| {
        ready.with(|w| {
            w.as_ref()
                .is_some_and(|w| w.level.is_none() && w.times.is_empty() && w.pieces.is_empty())
        })
    });
    let step = move |by: i32| Callback::new(move |_: ()| week.update(|w| *w = w.add_days(by * 7)));

    let new_time = move |d: u8, from: i32, to: i32, ask: bool, at: Option<At>| {
        form.fill(
            &OwnTime {
                day: d,
                from: clock(from),
                to: clock(to),
                ..OwnTime::default()
            },
            ask,
            at,
        );
    };
    let on_open = Callback::new(move |(p, at): (Piece, At)| {
        let at = Some(at);
        let own = p.own.as_ref().and_then(|id| {
            ready.with_untracked(|w| w.as_ref()?.times.iter().find(|o| o.id == *id).cloned())
        });
        match own {
            Some(o) => form.fill(&o, false, at),
            // A class: what changes is mostly that they won't be in it.
            None => {
                form.fill(
                    &OwnTime {
                        day: p.day,
                        from: p.from.clone(),
                        to: p.to.clone(),
                        kind: State::Free,
                        ..OwnTime::default()
                    },
                    false,
                    at,
                );
                form.class.set(Some(p));
            }
        }
    });
    let on_drag = Callback::new(move |(d, from, to, at): (u8, i32, i32, At)| {
        new_time(d, from, to, false, Some(at));
    });
    // Nothing says when: the day shown, at the next whole hour of the working day.
    let change = Callback::new(move |_: ()| {
        let hour = (minutes(&now.get_untracked()) / 60 + 1).clamp(8, 20);
        let from = if this_week.get_untracked() {
            hour * 60
        } else {
            8 * 60
        };
        let at = document()
            .query_selector(".sch-change")
            .ok()
            .flatten()
            .map(|e| {
                let r = e.get_bounding_client_rect();
                At {
                    left: r.right() + ROOM,
                    right: r.right() - WIDE - ROOM,
                    top: r.bottom() + 4.0,
                }
            });
        let ask = !phone || grid.get_untracked();
        new_time(day.get_untracked(), from, from + 60, ask, at);
    });

    let week_line = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("day", said_day(lang, &week.get().iso(), today.year));
        let when = t(lang, "sch-week-of", Some(&a));
        let who = ready.with(|w| {
            let w = w.as_ref()?;
            Some(place(
                lang,
                &Group {
                    level: w.level.clone()?,
                    group: w.group.clone(),
                },
            ))
        });
        let mut all: Vec<String> = who.into_iter().chain([when]).collect();
        if !phone && writes.get() {
            all.push(t(lang, "sch-drag", None));
        }
        all.sentences()
    };
    let banner = move || year_note(ui.lang.get(), &ready.get()?, today.year);
    let offline_note = move || {
        offline
            .get()
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    let notes = move || {
        let lang = ui.lang.get();
        let bad = |words: AnyView| {
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{words}</span>
                </p>
            }
            .into_any()
        };
        let coded = |code: &str| {
            let mut a = FluentArgs::new();
            a.set("code", whole(code));
            a
        };
        // Closed before it was saved: what was written is still there.
        if let Some(code) = form.saving.failed.get().filter(|_| !form.saving.open.get()) {
            return Some(bad(view! {
                {t(lang, "sch-not-saved", None)} " "
                <button type="button" class="link-button t-label" disabled=offline
                    on:click=move |_| form.saving.open.set(true)>{t(lang, "sch-again", None)}</button>
                ". " {t(lang, "tt-code", Some(&coded(&code)))}
            }.into_any()));
        }
        if let Some(code) = remove_failed.get() {
            return Some(bad(
                t(lang, "ct-not-deleted", Some(&coded(&code))).into_any()
            ));
        }
        if let Some(what) = took.get() {
            let mut a = FluentArgs::new();
            a.set("name", what.name(lang));
            return Some(view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>
                        {t(lang, "sch-taken", Some(&a))} " "
                        <button type="button" class="link-button t-label"
                            on:click=move |_| subject_acts.on_back.run(what.clone())>{t(lang, "settings-undo", None)}</button>
                    </span>
                </p>
            }.into_any());
        }
        let o = gone.get()?;
        let mut a = FluentArgs::new();
        a.set(
            "name",
            o.label.clone().unwrap_or_else(|| state_word(lang, o.kind)),
        );
        Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>
                        {t(lang, "sch-removed", Some(&a))} " "
                        <button type="button" class="link-button t-label"
                            on:click=move |_| acts.on_undo.run(())>{t(lang, "settings-undo", None)}</button>
                    </span>
                </p>
            }
            .into_any(),
        )
    };
    let no_group = move || {
        view! {
            <StateBlock icon=Icon::Workshop title=tr("sch-no-group") body=t(ui.lang.get(), "sch-no-group-body", None)
                action=Box::new(move || view! {
                    <Button label=tr("sch-add-group") kind=ButtonKind::Secondary on_click=acts.on_group />
                }.into_any()) />
        }
    };
    let waiting = move || match state.get() {
        ScheduleState::Error(code) => not_loaded(ui.lang.get(), "sch-error", code, on_retry),
        _ => view! {
            <div class="ct-loading" role="status" aria-label=tr("sch-loading")>
                {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
            </div>
        }
        .into_any(),
    };
    // One of their group's, or one they added.
    let on_take = Callback::new(move |p: Piece| {
        let Some(subject) = p.subject.clone() else {
            return;
        };
        let what = match &p.level {
            None => Some(Took::Out(OutSubject {
                id: String::new(),
                subject,
            })),
            Some(level) => ready.with_untracked(|w| {
                let all = &w.as_ref()?.added;
                all.iter()
                    .find(|a| {
                        a.level == *level
                            && a.group == p.group
                            && a.subject == subject
                            && a.kind == p.kind
                    })
                    .cloned()
                    .map(Took::Added)
            }),
        };
        if let Some(what) = what {
            subject_acts.on_take.run(what);
        }
    });
    let sheet = move || {
        view! {
            <TimeSheet form=form acts=acts phone=phone offline=offline week=week today=today on_take=on_take />
            <SubjectSheets form=subjects acts=subject_acts week=ready phone=phone offline=offline />
        }
    };
    let menu = RwSignal::new(menu_open);
    let choices = Signal::derive(move || {
        let lang = ui.lang.get();
        let changed = ready.with(|w| {
            w.as_ref()
                .is_some_and(|w| !w.out.is_empty() || !w.added.is_empty())
        });
        ["sch-my-time", "sch-add-subject", "sch-changed"]
            .into_iter()
            .filter(|k| *k != "sch-changed" || changed)
            .map(|k| (k.to_string(), t(lang, k, None)))
            .collect::<Vec<_>>()
    });
    let choose = Callback::new(move |v: String| match v.as_str() {
        "sch-my-time" => change.run(()),
        "sch-add-subject" => subject_acts.on_open.run(()),
        _ => {
            subjects.failed.set(None);
            subjects.list.set(true);
        }
    });
    let changes = move || {
        view! {
            <span class="sch-change menu-anchor">
                <Button label=tr("sch-change") kind=ButtonKind::Quiet
                    disabled=Signal::derive(move || !writes.get())
                    on_click=Callback::new(move |_| menu.update(|m| *m = !*m)) />
                <ChoiceMenu title=tr("sch-change") value=RwSignal::new(String::new()) open=menu
                    phone=Signal::stored(phone) options=choices on_pick=choose />
            </span>
        }
    };
    let arrows = move || {
        view! {
            <IconButton icon=Icon::ChevronStart label=tr("wh-previous") on_click=step(-1) />
            <IconButton icon=Icon::Chevron label=tr("wh-next-week") on_click=step(1) />
        }
    };

    if !phone {
        return view! {
            <div class="sch">
                <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
                <header class="sch-head">
                    <h1 class="t-large-title">{tr("sch-title")}</h1>
                    {changes}
                    <IconButton icon=Icon::ChevronStart label=tr("wh-previous") on_click=step(-1) />
                    <Button label=tr("sch-now-week") kind=ButtonKind::Quiet disabled=this_week
                        on_click=Callback::new(move |_| look.today(today)) />
                    <IconButton icon=Icon::Chevron label=tr("wh-next-week") on_click=step(1) />
                </header>
                {offline_note}
                {notes}
                {move || if empty.get() {
                    no_group().into_any()
                } else {
                    view! {
                        <p class="sch-week-line t-caption">{week_line}</p>
                        {banner}
                        {move || match ready.get() {
                            Some(w) => {
                                ui.lang.track();
                                let can = writes.get();
                                view! {
                                    <Grid week=w first_day=week.get_untracked() today=today form=form
                                        on_open=can.then_some(on_open) on_drag=can.then_some(on_drag) />
                                }.into_any()
                            }
                            None => waiting(),
                        }}
                    }.into_any()
                }}
                {sheet()}
            </div>
        }
        .into_any();
    }

    let today_pieces = move || {
        ready.with(|w| {
            let w = w.as_ref()?;
            let d = day_of(today);
            // Exams take the classes' place, and nobody typed their times.
            let iso = today.iso();
            let exams = w
                .periods
                .iter()
                .any(|p| p.kind == PeriodKind::Exams && p.from <= iso && iso <= p.to);
            let its: Vec<_> = w.pieces.iter().filter(|p| p.day == d).cloned().collect();
            ((w.known && !exams) || !its.is_empty()).then_some(its)
        })
    };
    let now_card = move || {
        if !this_week.get() || day.get() != day_of(today) {
            return None;
        }
        let lang = ui.lang.get();
        let club: Vec<ClubSession> = ready.with(|w| {
            let its = w.iter().flat_map(|w| w.club.iter());
            its.filter(|c| c.day == day_of(today)).cloned().collect()
        });
        let mut on = today_pieces()?;
        on.extend(at_the_club(&club));
        let (first, next) = now_and_next(&on, minutes(&now.get()));
        let part = |s: &Slot, is_next: bool| {
            let mut a = FluentArgs::new();
            a.set("from", clock(s.from));
            if let Some(to) = s.to {
                a.set("to", clock(to));
            }
            let when = match (is_next, s.to) {
                (false, Some(_)) => "sch-now-until",
                (false, None) => "sch-now",
                (true, Some(_)) => "sch-next",
                (true, None) => "sch-next-from",
            };
            let (name, what) = match &s.piece {
                Some(p) => (title(lang, p), line(lang, p)),
                None => {
                    let then = club.iter().find(|c| minutes(&c.from) >= s.from);
                    let rest = if let Some(c) = then {
                        let mut a = FluentArgs::new();
                        a.set("name", c.name.clone());
                        a.set("time", c.from.clone());
                        t(lang, "sch-at-club", Some(&a))
                    } else if s.to.is_none() {
                        t(lang, "sch-rest", None)
                    } else {
                        String::new()
                    };
                    (t(lang, "sch-free", None), rest)
                }
            };
            view! {
                <div class="sch-part">
                    <span class="t-label sch-when">{t(lang, when, Some(&a))}</span>
                    <span class=if is_next { "t-headline" } else { "t-title" } dir="auto">{name}</span>
                    {(!what.is_empty()).then(|| view! { <span class="t-caption sch-what">{what}</span> })}
                </div>
            }
        };
        Some(view! {
            <div class="sch-now">
                {part(&first, false)}
                {next.map(|n| part(&n, true))}
            </div>
        })
    };
    let day_words = move || {
        ui.lang.track();
        let its = ready
            .with(|w| w.as_ref().map(|w| days(w, week.get(), today)))
            .unwrap_or_else(|| (0..6).collect());
        view! { <DayWords value=day days=its /> }
    };
    let day_list = move |w: &ScheduleWeek| {
        let lang = ui.lang.get();
        let its: Vec<_> = w
            .pieces
            .iter()
            .filter(|p| p.day == day.get())
            .cloned()
            .collect();
        if its.is_empty() {
            return view! { <p class="tt-none t-body">{t(lang, "tt-none-day", None)}</p> }
                .into_any();
        }
        let can = writes.get();
        let all = its
            .into_iter()
            .map(|p| {
                let (name, what) = (title(lang, &p), line(lang, &p));
                let inside = view! {
                    <span class="tt-times t-label-regular"><span>{p.from.clone()}</span><span>{p.to.clone()}</span></span>
                    <span class="row-text">
                        <span class="t-body-strong" dir="auto">{name}</span>
                        {(!what.is_empty()).then(|| view! { <span class="tt-line t-caption">{what}</span> })}
                    </span>
                };
                if can {
                    view! {
                        <button type="button" class="tt-slot" on:click=move |ev| {
                            on_open.run((p.clone(), At::of(&event_target::<web_sys::Element>(&ev))));
                        }>{inside}</button>
                    }
                    .into_any()
                } else {
                    view! { <div class="tt-slot">{inside}</div> }.into_any()
                }
            })
            .collect_view();
        view! { <div class="tt-slots">{all}</div> }.into_any()
    };
    let other = Signal::derive(move || {
        t(
            ui.lang.get(),
            if grid.get() { "sch-day" } else { "sch-week" },
            None,
        )
    });
    view! {
        <div class="ct tt sch-phone ct-phone">
            <div class="auth-nav give-nav ct-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                <span class="ct-nav-end">
                    <Show when=move || !empty.get()>
                        <Button label=other kind=ButtonKind::Quiet on_click=Callback::new(move |_| grid.update(|g| *g = !*g)) />
                    </Show>
                    {changes}
                </span>
            </div>
            <div class="ct-page">
                <h1 class="t-large-title">{tr("sch-title")}</h1>
                {offline_note}
                {notes}
                {move || if empty.get() {
                    no_group().into_any()
                } else {
                    view! {
                        <div class="sch-week-row">
                            <p class="sch-week-line t-caption">{week_line}</p>
                            {arrows}
                        </div>
                        {banner}
                        {move || {
                            if grid.get() {
                                return match ready.get() {
                                    Some(w) => {
                                        ui.lang.track();
                                        let here = this_week.get().then(|| minutes(&now.get()));
                                        view! {
                                            <SmallWeek week=w first_day=week.get_untracked() today=today now=here
                                                on_day=Callback::new(move |d| { day.set(d); grid.set(false); }) />
                                        }.into_any()
                                    }
                                    None => waiting(),
                                };
                            }
                            view! {
                                {now_card}
                                {day_words}
                                {move || match ready.get() {
                                    Some(w) => day_list(&w),
                                    None => waiting(),
                                }}
                            }.into_any()
                        }}
                    }.into_any()
                }}
            </div>
            {sheet()}
        </div>
    }
    .into_any()
}

/// Figma's week (294:42208), and what its states need.
#[cfg(debug_assertions)]
pub fn sample(lang: Lang, state: &str) -> ScheduleWeek {
    use wameedh_supa::schedule::WeekPeriod;
    use wameedh_supa::timetables::Kind;
    let own = |label: Option<&str>| OwnTime {
        id: "own".into(),
        day: 3,
        from: "15:00".into(),
        to: "17:00".into(),
        kind: State::Away,
        every: true,
        label: label.map(str::to_string),
    };
    let piece = |o: &OwnTime| Piece {
        day: o.day,
        from: o.from.clone(),
        to: o.to.clone(),
        state: o.kind,
        label: o.label.clone(),
        own: Some(o.id.clone()),
        every: o.every,
        ..Piece::default()
    };
    let mut w = ScheduleWeek {
        week: "2026-12-12".into(),
        level: Some("L3".into()),
        group: Some("2".into()),
        edit: true,
        known: true,
        ..ScheduleWeek::default()
    };
    match state {
        "nogroup" => {
            w.level = None;
            w.group = None;
            w.known = false;
            return w;
        }
        "notyet" => {
            w.known = false;
            return w;
        }
        "exams" => {
            let (name, label) = match lang {
                Lang::En => ("Exams, semester 1", "Exam: Analog electronics"),
                Lang::Fr => ("Examens, semestre 1", "Examen : électronique analogique"),
                Lang::Ar => ("امتحانات السداسي 1", "امتحان: الإلكترونيك التماثلي"),
            };
            let exam = OwnTime {
                day: 1,
                from: "09:00".into(),
                to: "11:00".into(),
                kind: State::Class,
                every: false,
                ..own(Some(label))
            };
            w.week = "2027-01-16".into();
            w.periods = vec![WeekPeriod {
                name: name.into(),
                kind: PeriodKind::Exams,
                from: "2027-01-17".into(),
                to: "2027-01-28".into(),
                ..WeekPeriod::default()
            }];
            w.pieces = vec![piece(&exam)];
            w.times = vec![exam];
            return w;
        }
        _ => {}
    }
    let words: [&str; 6] = match lang {
        Lang::En => [
            "Analog electronics",
            "Signals",
            "Digital electronics",
            "Maths 3",
            "Microcontrollers",
            "English",
        ],
        Lang::Fr => [
            "Électronique analogique",
            "Signaux",
            "Électronique numérique",
            "Maths 3",
            "Microcontrôleurs",
            "Anglais",
        ],
        Lang::Ar => [
            "الإلكترونيك التماثلي",
            "الإشارات",
            "الإلكترونيك الرقمي",
            "رياضيات 3",
            "المتحكمات الدقيقة",
            "الإنجليزية",
        ],
    };
    let (amphi, lab) = match lang {
        Lang::En => ("Amphi", "Lab"),
        Lang::Fr => ("Amphi", "TP"),
        Lang::Ar => ("المدرج", "المخبر"),
    };
    let class = |n: usize, day: u8, from: &str, to: &str, kind: Option<Kind>, room: String| Piece {
        day,
        from: from.into(),
        to: to.into(),
        state: State::Class,
        subject: Some(words[n].into()),
        kind,
        room: Some(room),
        ..Piece::default()
    };
    let mine = own(
        matches!(state, "time" | "sheetnotsaved").then_some(match lang {
            Lang::En => "Driving lessons",
            Lang::Fr => "Cours de conduite",
            Lang::Ar => "دروس السياقة",
        }),
    );
    w.pieces = vec![
        class(
            0,
            1,
            "08:00",
            "09:30",
            Some(Kind::Lecture),
            format!("{amphi} B"),
        ),
        class(1, 1, "09:40", "11:10", Some(Kind::Tutorial), "A12".into()),
        class(2, 2, "08:00", "11:00", Some(Kind::Lab), format!("{lab} 3")),
        class(
            3,
            3,
            "13:00",
            "14:30",
            Some(Kind::Lecture),
            format!("{amphi} A"),
        ),
        piece(&mine),
        class(4, 4, "09:40", "12:50", Some(Kind::Lab), format!("{lab} 2")),
        class(5, 5, "08:00", "09:30", None, "B07".into()),
    ];
    w.club = vec![ClubSession {
        day: 3,
        from: "18:00".into(),
        to: Some("20:00".into()),
        name: match lang {
            Lang::En => "Embedded Systems",
            Lang::Fr => "Systèmes embarqués",
            Lang::Ar => "الأنظمة المدمجة",
        }
        .into(),
        room: Some("A103".into()),
    }];
    w.times = vec![mine];
    if state == "removed" {
        w.pieces.remove(4);
        w.times.clear();
    }
    if state == "holiday" {
        w.pieces.retain(|p| p.own.is_some());
        w.periods = vec![WeekPeriod {
            name: match lang {
                Lang::En => "Winter holidays",
                Lang::Fr => "Vacances d’hiver",
                Lang::Ar => "عطلة الشتاء",
            }
            .into(),
            kind: PeriodKind::None,
            from: "2026-12-11".into(),
            to: "2027-01-02".into(),
            ..WeekPeriod::default()
        }];
    }
    w
}

/// The debug page's states.
#[cfg(debug_assertions)]
#[component]
pub fn SchedulePreview(#[prop(into)] state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let pc = use_pc().get_untracked();
    let is = |all: &[&str]| all.contains(&state.as_str());
    let today = Day {
        year: 2026,
        month: 12,
        day: 15,
    };
    let look = Look::new(today);
    let form = TimeForm::new();
    let subjects = SubjectsForm::new();
    let mut week = sample(lang, &state);
    if matches!(state.as_str(), "menu" | "changed" | "notchanged" | "mixed") {
        let first = crate::screens::own_subjects::sample_groups(lang);
        let lecture = first[0].sessions[0].clone();
        week.out = vec![OutSubject {
            id: "o".into(),
            subject: week.pieces[1].subject.clone().unwrap_or_default(),
        }];
        week.added = vec![wameedh_supa::schedule::AddedSubject {
            id: "a".into(),
            level: "L2".into(),
            group: Some("1".into()),
            subject: lecture.subject.clone(),
            kind: lecture.kind,
        }];
        week.pieces[1] = Piece {
            from: lecture.from,
            to: lecture.to,
            level: Some("L2".into()),
            group: Some("1".into()),
            subject: Some(lecture.subject),
            kind: lecture.kind,
            room: None,
            ..week.pieces[1].clone()
        };
    }
    if state == "exams" {
        look.week.set(today.add_days(-3 + 35));
        look.day.set(1);
    }
    if state == "none" {
        look.day.set(0);
    }
    look.grid.set(state == "week");
    // Once the page is drawn: the forms open beside something of it.
    let (asked, one) = (state.clone(), week.clone());
    set_timeout(
        move || {
            let at = |n: usize| {
                let all = document().query_selector_all(".tt-block").ok()?;
                let el = all.item(n as u32)?.dyn_into::<web_sys::Element>().ok()?;
                Some(At::of(&el))
            };
            match asked.as_str() {
                "time" | "sheetnotsaved" => form.fill(&one.times[0], false, at(4)),
                "class" => {
                    form.fill(
                        &OwnTime {
                            day: 1,
                            from: "09:40".into(),
                            to: "11:10".into(),
                            kind: State::Free,
                            ..OwnTime::default()
                        },
                        false,
                        at(1),
                    );
                    form.class.set(one.pieces.get(1).cloned());
                }
                "subject" | "subjectnone" | "subjectloading" | "subjecterror"
                | "subjectnotsaved" => {
                    subjects.show(lang, &asked);
                }
                "changed" => subjects.list.set(true),
                "notchanged" => {
                    subjects.list.set(true);
                    subjects.failed.set(Some("D-500".into()));
                }
                "add" => {
                    if let Some(b) = document()
                        .query_selector(".sch-change .menu-row")
                        .ok()
                        .flatten()
                        .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
                    {
                        b.click();
                    }
                }
                "times" => {
                    form.fill(&one.times[0], false, at(4));
                    form.to.set("14:00".into());
                }
                _ => {}
            }
            if matches!(asked.as_str(), "sheetnotsaved" | "notsaved") {
                form.saving.failed.set(Some("D-500".into()));
            }
        },
        std::time::Duration::from_millis(300),
    );
    let nothing = Callback::new(|_: ()| ());
    let acts = Acts {
        on_save: nothing,
        on_remove: Callback::new(|_| ()),
        on_undo: nothing,
        on_group: nothing,
    };
    let subject_acts = SubjectActs {
        on_open: nothing,
        on_add: nothing,
        on_take: Callback::new(|_| ()),
        on_undo: Callback::new(|_| ()),
        on_back: Callback::new(|_| ()),
    };
    let took = is(&["taken"]).then(|| {
        Took::Out(OutSubject {
            id: "o".into(),
            subject: week.pieces[1].subject.clone().unwrap_or_default(),
        })
    });
    if state == "taken" {
        week.pieces.remove(1);
    }
    let shown = match state.as_str() {
        "loading" => ScheduleState::Loading,
        "error" => ScheduleState::Error("D-500".into()),
        _ => ScheduleState::Ready(week.clone()),
    };
    let offline = is(&["offline"]);
    let gone = is(&["removed"]).then(OwnTime::default);
    let no_code: Option<String> = None;
    let screen = view! {
        <Schedule state=Signal::stored(shown) look=look today=today now=Signal::stored("13:20".to_string()) phone=!pc
            offline=offline loaded_at=Signal::stored(offline.then(|| "09:40".to_string())) form=form acts=acts
            subjects=subjects subject_acts=subject_acts took=Signal::stored(took) menu_open=is(&["menu", "add"])
            gone=Signal::stored(gone) remove_failed=Signal::stored(no_code) on_retry=nothing on_back=nothing />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
            selected=RwSignal::new("me")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn piece(from: &str, to: &str, state: State) -> Piece {
        Piece {
            from: from.into(),
            to: to.into(),
            state,
            ..Piece::default()
        }
    }

    #[test]
    fn a_week_is_the_saturdays() {
        let d = |s: &str| Day::parse(s).unwrap();
        assert_eq!(saturday(d("2026-12-15")), d("2026-12-12"));
        assert_eq!(saturday(d("2026-12-12")), d("2026-12-12"));
        assert_eq!(day_of(d("2026-12-18")), 6);
    }

    #[test]
    fn a_session_at_the_club_ends_the_free_time() {
        let at = |to: Option<&str>| ClubSession {
            from: "18:00".into(),
            to: to.map(Into::into),
            name: "Embedded Systems".into(),
            ..ClubSession::default()
        };
        let next = |c: ClubSession| {
            let mut day = vec![piece("13:00", "14:30", State::Class)];
            day.extend(at_the_club(&[c]));
            now_and_next(&day, minutes("14:00")).1.unwrap().to
        };
        assert_eq!(next(at(Some("20:00"))), Some(18 * 60));
        assert_eq!(next(at(None)), None);
    }

    #[test]
    fn now_and_next_say_the_free_time_between() {
        let day = [
            piece("09:40", "11:10", State::Class),
            piece("08:00", "09:30", State::Class),
            piece("15:00", "17:00", State::Away),
            piece("12:00", "13:00", State::Free),
        ];
        let says = |now: &str| {
            let (a, b) = now_and_next(&day, minutes(now));
            let one = |s: Slot| {
                (
                    s.piece.is_some(),
                    clock(s.from),
                    s.to.map(clock).unwrap_or_default(),
                )
            };
            (one(a), b.map(one))
        };
        let s = |busy: bool, from: &str, to: &str| (busy, from.to_string(), to.to_string());
        // Ten minutes between two classes aren't free time.
        assert_eq!(
            says("08:20"),
            (s(true, "08:00", "09:30"), Some(s(true, "09:40", "11:10")))
        );
        assert_eq!(
            says("10:00"),
            (s(true, "09:40", "11:10"), Some(s(false, "11:10", "15:00")))
        );
        assert_eq!(
            says("13:20"),
            (s(false, "13:20", "15:00"), Some(s(true, "15:00", "17:00")))
        );
        assert_eq!(
            says("16:00"),
            (s(true, "15:00", "17:00"), Some(s(false, "17:00", "")))
        );
        assert_eq!(says("18:00"), (s(false, "18:00", ""), None));
    }

    #[test]
    fn the_form_opens_where_there_is_room() {
        let at = At {
            left: 700.0,
            right: 870.0,
            top: 0.0,
        };
        assert_eq!(beside_it(at, 1440.0, false), 878.0);
        assert_eq!(beside_it(at, 1440.0, true), 372.0);
        // The last day of the week: on its other side.
        let last = At {
            left: 1200.0,
            right: 1370.0,
            top: 0.0,
        };
        assert_eq!(beside_it(last, 1440.0, false), 872.0);
    }

    #[test]
    fn a_time_says_what_it_is_before_whose() {
        let mut p = piece("15:00", "17:00", State::Away);
        p.own = Some("a".into());
        p.every = true;
        assert_eq!(title(Lang::En, &p), "Not available");
        assert_eq!(line(Lang::En, &p), "Every week, your change");
        p.label = Some("Driving lessons".into());
        assert_eq!(title(Lang::En, &p), "Driving lessons");
        assert_eq!(line(Lang::En, &p), "Not available. Every week, your change");
    }
}
