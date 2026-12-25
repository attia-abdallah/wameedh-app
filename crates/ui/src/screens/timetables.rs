//! P7.09 Timetables (293:40327): the default week of each level and group, and the university
//! year's calendar. PC: the groups with the picked one's week beside them, drawn as a week or
//! typed like a sheet (`timetable_table`), under the year in one strip; phone: the groups, and
//! the picked one a day at a time. What the buttons open is in `timetable_sheets`.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::timetables::{
    Class, Group, GroupWeek, Kind, Period, PeriodKind, Timetables as Book, Weeks,
};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    SkeletonCard, SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::contacts::{capital, day, joined, not_loaded, offline_line, whole};
use crate::screens::past_years::years_label;
use crate::screens::shell::{Inspector, on_empty};
use crate::screens::timetable_groups::{
    self, GroupSheets, LevelRows, changed_line, group_name, level_line, real,
};
use crate::screens::timetable_sheets::{Acts, DRAFT, Doing, Gone, TimetableSheets, show_sample};
use crate::screens::timetable_table::Table;
use crate::shared::export::{self, Chosen, ExportForm, ExportRow, ExportWindow};
use crate::shared::load::Load;

pub type TimetablesState = Load<Book>;

/// What is looked at; it stays while another page is open.
#[derive(Clone, Copy)]
pub struct Look {
    /// The year's calendar, not the groups.
    pub calendar: RwSignal<bool>,
    pub picked: RwSignal<Option<Group>>,
    /// The level open: its groups show under it, and beside the list while none is picked.
    pub level: RwSignal<Option<String>>,
    /// The year it starts, "2026" for 2026–2027.
    pub year: RwSignal<String>,
    /// The picked week as a sheet, not as a week.
    pub sheet: RwSignal<bool>,
    /// The day a phone shows: 0 is Saturday.
    pub day: RwSignal<u8>,
}

impl Look {
    pub fn new(today: Day) -> Self {
        Self {
            calendar: RwSignal::new(false),
            picked: RwSignal::new(None),
            level: RwSignal::new(None),
            year: RwSignal::new(year_of(today).to_string()),
            sheet: RwSignal::new(false),
            day: RwSignal::new(0),
        }
    }
    pub fn clear(&self, today: Day) {
        self.calendar.set(false);
        self.picked.set(None);
        self.level.set(None);
        self.year.set(year_of(today).to_string());
        self.sheet.set(false);
    }
    /// Opens a group's week, on its first day with something.
    pub fn pick(&self, g: &GroupWeek) {
        self.day.set(g.sessions.first().map_or(0, |c| c.day));
        self.calendar.set(false);
        self.level.set(Some(g.of.level.clone()));
        self.picked.set(Some(g.of.clone()));
    }
    /// Opens a level: its groups, and how far each is filled.
    pub fn open(&self, level: &str) {
        self.calendar.set(false);
        self.picked.set(None);
        self.level.set(Some(level.to_string()));
    }
}

/// The university year a day is in, September to August.
pub fn year_of(d: Day) -> i32 {
    if d.month >= 9 { d.year } else { d.year - 1 }
}

/// The school days: Saturday to Thursday (R98); Friday only when something is on it.
pub fn week_days(sessions: &[Class]) -> Vec<u8> {
    (0..=6)
        .filter(|d| *d < 6 || sessions.iter().any(|c| c.day == 6))
        .collect()
}

/// "Sat" for 0, "Sam.", "السبت".
pub fn day_name(lang: Lang, day: u8) -> String {
    // 29 August 2026 is a Saturday.
    let d = Day {
        year: 2026,
        month: 8,
        day: 29,
    }
    .add_days(i32::from(day));
    let said = d.short_with_weekday(lang);
    let name = capital(said.split(' ').next().unwrap_or_default());
    // The week's own names, as Figma writes them.
    if name == "الاثنين" {
        "الإثنين".into()
    } else {
        name
    }
}

/// "L3, group 2"; "M1, automation" for a group with a name; "M2" for a level without groups.
pub fn place(lang: Lang, g: &Group) -> String {
    match &g.group {
        Some(n) if n.chars().all(|c| c.is_ascii_digit()) => {
            let mut a = FluentArgs::new();
            a.set("level", g.level.clone());
            a.set("group", n.clone());
            t(lang, "me-level-group", Some(&a))
        }
        n => joined(lang, &[Some(&g.level), n.as_deref()]),
    }
}

/// Its address's end: "l3-2"; "m2-all" for a level without groups.
pub fn slug(g: &Group) -> String {
    slugged(&match &g.group {
        Some(n) => format!("{}-{n}", g.level),
        None => format!("{}-all", g.level),
    })
}

/// A level's: "l3".
pub fn slugged(said: &str) -> String {
    said.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '-' })
        .collect()
}

pub fn kind_word(lang: Lang, k: Kind) -> String {
    let key = match k {
        Kind::Lecture => "tt-lecture",
        Kind::Tutorial => "tt-tutorial",
        Kind::Lab => "tt-lab",
    };
    t(lang, key, None)
}

/// "Lecture, Amphi B"; "Lab 3, odd weeks": a room that says what it is isn't said twice.
pub fn class_line(lang: Lang, c: &Class) -> String {
    let room = c.room.as_deref();
    let says_lab = room.is_some_and(|r| {
        let r = r.to_lowercase();
        ["lab", "tp ", "مخبر", "المخبر"]
            .iter()
            .any(|w| r.starts_with(w))
    });
    let kind = c
        .kind
        .filter(|k| !(*k == Kind::Lab && says_lab))
        .map(|k| kind_word(lang, k));
    let weeks = match c.weeks {
        Weeks::Every => None,
        Weeks::Odd => Some(t(lang, "tt-in-odd", None)),
        Weeks::Even => Some(t(lang, "tt-in-even", None)),
    };
    joined(lang, &[kind.as_deref(), room, weeks.as_deref()])
}

/// Minutes from midnight of "09:40".
pub fn minutes(t: &str) -> i32 {
    let mut p = t.split(':').map(|x| x.parse::<i32>().unwrap_or(0));
    p.next().unwrap_or(0) * 60 + p.next().unwrap_or(0)
}

/// "Sun 3 to Thu 7 Jan", "Fri 18 Dec to Sat 2 Jan", "About Mon 8 Feb to Tue 9 Mar".
fn dates(lang: Lang, p: &Period) -> String {
    let (Some(a), Some(b)) = (Day::parse(&p.from), Day::parse(&p.to)) else {
        return String::new();
    };
    // Read under its school year, which already says the year.
    let to = day(lang, &p.to, b.year);
    let mut from = day(lang, &p.from, a.year);
    if a == b {
        let mut x = FluentArgs::new();
        x.set("day", to.clone());
        return if p.about {
            t(lang, "tt-about-day", Some(&x))
        } else {
            capital(&to)
        };
    }
    if (a.year, a.month) == (b.year, b.month) {
        // The month is said once.
        from = from.split(' ').take(2).collect::<Vec<_>>().join(" ");
    }
    if !p.about {
        from = capital(&from);
    }
    let mut x = FluentArgs::new();
    x.set("from", from);
    x.set("to", to);
    let key = if p.about { "tt-about" } else { "tt-from-to" };
    capital(&t(lang, key, Some(&x)))
}

/// Who a period is for, when it isn't everyone.
fn for_whom(lang: Lang, p: &Period) -> Option<String> {
    p.level.as_ref().map(|l| {
        place(
            lang,
            &Group {
                level: l.clone(),
                group: p.group.clone(),
            },
        )
    })
}

/// Whether this week is an odd one, counted from an odd week's Saturday.
pub fn odd_week(odd_from: &str, today: Day) -> bool {
    Day::parse(odd_from).is_none_or(|o| {
        let saturday = |d: Day| d.add_days(-((d.weekday() as i32 + 2) % 7));
        (saturday(today).days_since(saturday(o)) / 7) % 2 == 0
    })
}

/// The years there are dates in and this one, the latest first.
fn years(book: &Book, today: Day) -> Vec<i32> {
    let days = book.periods.iter().filter_map(|p| Day::parse(&p.from));
    let mut all: Vec<_> = days.chain([today]).map(year_of).collect();
    all.sort_unstable_by(|a, b| b.cmp(a));
    all.dedup();
    all
}

fn in_year(book: &Book, year: &str) -> Vec<Period> {
    let its = |p: &&Period| Day::parse(&p.from).is_some_and(|d| year_of(d).to_string() == year);
    book.periods.iter().filter(its).cloned().collect()
}

/// The book without what was deleted and can still be undone.
pub fn without(book: &Book, gone: &[Gone]) -> Book {
    let mut b = book.clone();
    for g in gone {
        match g {
            Gone::Class(c, _) => {
                for w in &mut b.groups {
                    w.sessions.retain(|s| s.id != c.id);
                }
            }
            Gone::Period(p) => b.periods.retain(|x| x.id != p.id),
            Gone::Week(of) => {
                if let Some(w) = b.groups.iter_mut().find(|w| w.of == *of) {
                    w.sessions.clear();
                }
            }
        }
    }
    for w in &mut b.groups {
        if w.sessions.is_empty() {
            w.changed = None;
        }
    }
    b
}

/// The levels in order, each with its groups.
fn levels(book: &Book) -> Vec<(String, Vec<GroupWeek>)> {
    let mut all: Vec<(String, Vec<GroupWeek>)> = Vec::new();
    for g in &book.groups {
        match all.iter_mut().find(|(l, _)| *l == g.of.level) {
            Some((_, its)) => its.push(g.clone()),
            None => all.push((g.of.level.clone(), vec![g.clone()])),
        }
    }
    all
}

/// Where a day is in the strip, September to July: 0 at its start, 1 at its end.
fn along(d: Day, year: i32) -> f64 {
    let month = (d.year - year) * 12 + i32::from(d.month) - 9;
    let days = f64::from(wameedh_core::date::days_in_month(d.year, d.month));
    ((f64::from(month) + f64::from(d.day - 1) / days) / 11.0).clamp(0.0, 1.0)
}

/// A period in the strip: where it starts and how long it is, and its line.
#[derive(Debug, Clone, PartialEq)]
struct Bar {
    name: String,
    start: f64,
    wide: f64,
    line: usize,
}

/// Each period on the first line with room for its name, in a strip this many pixels wide.
fn bars(periods: &[Period], year: i32, width: f64) -> Vec<Bar> {
    let mut ends: Vec<f64> = Vec::new();
    periods
        .iter()
        .filter_map(|p| {
            let (a, b) = (Day::parse(&p.from)?, Day::parse(&p.to)?);
            let (a, b) = (along(a, year), along(b.add_days(1), year));
            if a >= 1.0 {
                return None;
            }
            // A name takes about 6.8 a letter, and 8 around it.
            let words = p.name.chars().count() as f64 * 6.8 + 8.0;
            let wide = ((b - a) * width).max(words).min(width);
            let start = (a * width).min(width - wide);
            let line = ends.iter().position(|e| *e <= start).unwrap_or(ends.len());
            if line == ends.len() {
                ends.push(0.0);
            }
            ends[line] = start + wide + 4.0;
            Some(Bar {
                name: p.name.clone(),
                start: start / width,
                wide: (b - a).max(0.0),
                line,
            })
        })
        .collect()
}

/// The year in one strip (R107): its months, what is on, and where today is.
#[component]
fn Strip(periods: Vec<Period>, today: Day) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let year = year_of(today);
    let el = NodeRef::<leptos::html::Div>::new();
    let width = RwSignal::new(756.0_f64);
    let measure = move || {
        // The frame it waits for may come after the page is left.
        if let Some(d) = el.try_get_untracked().flatten()
            && d.offset_width() > 0
        {
            let _ = width.try_set(f64::from(d.offset_width()));
        }
    };
    Effect::new(move |_| {
        el.track();
        request_animation_frame(measure);
    });
    let handle = window_event_listener(leptos::ev::resize, move |_| measure());
    on_cleanup(move || handle.remove());
    let months = (0..11)
        .map(|m| {
            let d = Day { year, month: 9, day: 1 }.month_shift(m);
            let short = d.short_with_weekday(lang);
            let name = capital(short.split(' ').next_back().unwrap_or_default());
            view! {
                <span class="tt-month t-caption" style:inset-inline-start=format!("{:.4}%", f64::from(m) * 100.0 / 11.0)>
                    <span>{name}</span>
                </span>
            }
        })
        .collect_view();
    let all = Memo::new(move |_| bars(&periods, year, width.get()));
    let lines = move || all.with(|a| a.iter().map(|b| b.line + 1).max().unwrap_or(0));
    let now = along(today, year);
    view! {
        <div class="tt-strip" node_ref=el
            style:block-size=move || (lines() > 0).then(|| format!("{}px", 20 + lines() * 32))>
            {months}
            {move || all.get().into_iter().map(|b| view! {
                <span class="tt-bar t-caption" title=b.name.clone()
                    style:inset-inline-start=format!("{:.3}%", b.start * 100.0)
                    style:min-inline-size=format!("{:.3}%", b.wide * 100.0)
                    style:inset-block-start=format!("{}px", 22 + b.line * 32)>{b.name.clone()}</span>
            }).collect_view()}
            {(today.month != 8).then(|| view! {
                <span class="tt-today" style:inset-inline-start=format!("{:.3}%", now * 100.0)></span>
            })}
        </div>
    }
}

/// How many are beside each other at the same time, and which of them each one is.
pub fn beside(of_day: &[Class]) -> Vec<(usize, usize)> {
    let over = |a: &Class, b: &Class| a.from < b.to && b.from < a.to;
    let mut at: Vec<usize> = Vec::new();
    for (i, c) in of_day.iter().enumerate() {
        let taken: Vec<_> = (0..i)
            .filter(|j| over(&of_day[*j], c))
            .map(|j| at[j])
            .collect();
        at.push((0..).find(|n| !taken.contains(n)).unwrap_or(0));
    }
    of_day
        .iter()
        .enumerate()
        .map(|(i, c)| {
            let n = of_day
                .iter()
                .zip(&at)
                .filter(|(o, _)| over(o, c))
                .map(|(_, n)| n + 1)
                .max()
                .unwrap_or(1);
            (at[i], n)
        })
        .collect()
}

/// The pixels an hour takes in the week.
const HOUR: f64 = 44.0;

/// Where a long word may be cut, with a hyphen: before the consonant that opens a syllable
/// ("Microcontrol-lers"), as English and French both do. Arabic never cuts a word.
pub fn hyphened(text: &str) -> String {
    let vowel = |c: char| {
        "aeiouyàâäéèêëîïôöùûüœ".contains(c.to_ascii_lowercase()) || "ÀÂÉÈÊËÎÏÔÙÛŒ".contains(c)
    };
    let latin = |c: char| c.is_alphabetic() && u32::from(c) < 0x250;
    text.split_inclusive(|c: char| !c.is_alphabetic())
        .map(|word| {
            let w: Vec<char> = word.chars().collect();
            let long = w.iter().filter(|c| c.is_alphabetic()).count();
            if long < 10 || !w.iter().all(|c| latin(*c) || !c.is_alphabetic()) {
                return word.to_string();
            }
            let mut out = String::new();
            for (i, c) in w.iter().enumerate() {
                // A syllable opens on a consonant with a vowel after it, or on a pair said as one.
                let next = w.get(i + 1).copied().unwrap_or(' ');
                let after = w.get(i + 2).copied().unwrap_or(' ');
                let pair = |a: char, b: char| {
                    let (a, b) = (a.to_ascii_lowercase(), b.to_ascii_lowercase());
                    ("bcdfgptv".contains(a) && (b == 'r' || (b == 'l' && !"dtv".contains(a))))
                        || (b == 'h' && "cpst".contains(a))
                        || (a == 'g' && b == 'n')
                };
                let opens = !vowel(*c)
                    && ((vowel(next) && !(i > 0 && pair(w[i - 1], *c)))
                        || (pair(*c, next) && vowel(after)));
                if i >= 3 && i + 4 <= long && opens && w[..i].iter().any(|c| vowel(*c)) {
                    out.push('\u{ad}');
                }
                out.push(*c);
            }
            out
        })
        .collect()
}

/// A subject whose long words go to the next line whole; only one wider than its column is cut.
pub fn whole_words(text: &str) -> impl IntoView + use<> {
    text.split_inclusive(' ')
        .map(|w| {
            let cut = hyphened(w.trim_end());
            if cut.contains('\u{ad}') {
                view! { <span class="tt-word">{cut}</span> " " }.into_any()
            } else {
                w.to_string().into_any()
            }
        })
        .collect_view()
}

/// The week: a column a day, each session as long as it lasts.
#[component]
pub fn Week(
    sessions: Vec<Class>,
    /// Pressing one opens it; without it they only read.
    #[prop(optional_no_strip)]
    on_open: Option<Callback<Class>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let days = week_days(&sessions);
    // 8 to 17, or as long as something lasts.
    let first = sessions.iter().map(|c| minutes(&c.from) / 60).min();
    let last = sessions.iter().map(|c| (minutes(&c.to) + 59) / 60).max();
    let (first, last) = (first.unwrap_or(8).min(8), last.unwrap_or(17).max(17));
    let hours = (first..=last)
        .map(|h| {
            let top = 32.0 + f64::from(h - first) * HOUR;
            view! {
                <span class="tt-hour t-caption" style:inset-block-start=format!("{top}px")><span>{format!("{h:02}:00")}</span></span>
            }
        })
        .collect_view();
    let columns = days
        .iter()
        .map(|d| {
            let of_day: Vec<_> = sessions.iter().filter(|c| c.day == *d).cloned().collect();
            let blocks = beside(&of_day)
                .into_iter()
                .zip(of_day)
                .map(|((at, n), c)| {
                    let top = 34.0 + f64::from(minutes(&c.from) - first * 60) / 60.0 * HOUR;
                    let tall = f64::from(minutes(&c.to) - minutes(&c.from)) / 60.0 * HOUR - 4.0;
                    let style = format!(
                        "inset-block-start:{top:.1}px;block-size:{:.1}px;inset-inline-start:calc({at} * (100% - 3px) / {n} + 3px);inline-size:calc((100% - 3px) / {n} - 3px)",
                        tall.max(20.0)
                    );
                    let time = format!("\u{2066}{}\u{2013}{}\u{2069}", c.from, c.to);
                    let said = joined(lang, &[Some(&c.subject), Some(&time), Some(&class_line(lang, &c)).filter(|l| !l.is_empty()).map(|x| x.as_str())]);
                    let inside = view! {
                        <span class="t-label tt-subject" dir="auto">{whole_words(&c.subject)}</span>
                        <span class="t-caption tt-what">{class_line(lang, &c)}</span>
                    };
                    match on_open {
                        _ if c.id == DRAFT => view! { <div class="tt-block tt-new" style=style>{inside}</div> }.into_any(),
                        Some(open) => view! {
                            <button type="button" class="tt-block" style=style title=said.clone() aria-label=said
                                on:click=move |_| open.run(c.clone())>{inside}</button>
                        }.into_any(),
                        None => view! { <div class="tt-block" style=style title=said>{inside}</div> }.into_any(),
                    }
                })
                .collect_view();
            view! {
                <div class="tt-col" role="group" aria-label=day_name(lang, *d)>
                    <span class="tt-head t-label">{day_name(lang, *d)}</span>
                    {blocks}
                </div>
            }
        })
        .collect_view();
    view! {
        <div class="tt-week" style:block-size=format!("{}px", 40.0 + f64::from(last - first) * HOUR)>
            {hours}
            <div class="tt-cols">{columns}</div>
        </div>
    }
}

/// The days side by side; the one shown has the line under it (a phone).
#[component]
pub fn DayWords(value: RwSignal<u8>, days: Vec<u8>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let words = days
        .into_iter()
        .map(|d| {
            let on = move || value.get() == d;
            view! {
                <button type="button" class="view t-label"
                    aria-pressed=move || on().to_string() on:click=move |_| value.set(d)>{day_name(lang, d)}</button>
            }
        })
        .collect_view();
    view! { <div class="views tt-days" role="group" aria-label=move || t(ui.lang.get(), "tt-day", None)>{words}</div> }
}

/// A day's sessions, one under the other (a phone).
#[component]
fn DayList(sessions: Vec<Class>, on_open: Option<Callback<Class>>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    if sessions.is_empty() {
        return view! { <p class="tt-none t-body">{t(lang, "tt-none-day", None)}</p> }.into_any();
    }
    let all = sessions
        .into_iter()
        .map(|c| {
            let line = class_line(lang, &c);
            let inside = view! {
                <span class="tt-times t-label-regular"><span>{c.from.clone()}</span><span>{c.to.clone()}</span></span>
                <span class="row-text">
                    <span class="t-body-strong" dir="auto">{c.subject.clone()}</span>
                    {(!line.is_empty()).then(|| view! { <span class="tt-line t-caption">{line}</span> })}
                </span>
            };
            match on_open {
                Some(open) => view! {
                    <button type="button" class="tt-slot" on:click=move |_| open.run(c.clone())>{inside}</button>
                }
                .into_any(),
                None => view! { <div class="tt-slot">{inside}</div> }.into_any(),
            }
        })
        .collect_view();
    view! { <div class="tt-slots">{all}</div> }.into_any()
}

/// What can be left out of a week's file, and of the year's.
const WEEK_PARTS: [&str; 3] = ["tt-kind", "tt-room", "tt-weeks"];
const YEAR_PARTS: [&str; 2] = ["tt-what", "tt-who"];

fn found(row: &ExportRow, words: &str) -> bool {
    let text = format!("{} {}", row.title, row.line).to_lowercase();
    words
        .to_lowercase()
        .split_whitespace()
        .all(|w| text.contains(w))
}

/// "Sun 08:00 to 09:30, lecture, Amphi B".
fn session_row(lang: Lang, c: &Class) -> ExportRow {
    let mut a = FluentArgs::new();
    a.set("from", c.from.clone());
    a.set("to", c.to.clone());
    let when = format!(
        "{} {}",
        day_name(lang, c.day),
        t(lang, "tt-from-to", Some(&a))
    );
    let line = class_line(lang, c);
    ExportRow {
        id: c.id.clone(),
        title: c.subject.clone(),
        line: joined(
            lang,
            &[
                Some(&when),
                Some(&line).filter(|l| !l.is_empty()).map(|l| l.as_str()),
            ],
        ),
    }
}

fn week_table(g: &GroupWeek, chosen: &Chosen) -> pdf::Table {
    let lang = chosen.lang;
    let its = chosen.of(&g.sessions, |c| c.id.as_str());
    // Odd or even only where a class is one of them.
    let odd = chosen.has("tt-weeks") && its.iter().any(|c| c.weeks != Weeks::Every);
    type Cell = fn(Lang, &Class) -> String;
    let all: [(bool, &str, f64, Cell); 7] = [
        (true, "tt-day", 0.9, |l, c| day_name(l, c.day)),
        (true, "tt-from", 0.7, |_, c| c.from.clone()),
        (true, "tt-to", 0.7, |_, c| c.to.clone()),
        (true, "tt-subject", 2.2, |_, c| c.subject.clone()),
        (chosen.has("tt-kind"), "tt-kind", 1.1, |l, c| {
            c.kind.map(|k| kind_word(l, k)).unwrap_or_default()
        }),
        (chosen.has("tt-room"), "tt-room", 1.1, |_, c| {
            c.room.clone().unwrap_or_default()
        }),
        (odd, "tt-weeks", 1.0, |l, c| weeks_word(l, c.weeks)),
    ];
    let on: Vec<_> = all.into_iter().filter(|c| c.0).collect();
    pdf::Table {
        title: t(lang, "tool-timetables", None),
        line: place(lang, &g.of),
        heads: on.iter().map(|c| (t(lang, c.1, None), c.2)).collect(),
        rows: its
            .iter()
            .map(|c| on.iter().map(|h| h.3(lang, c)).collect())
            .collect(),
        rtl: lang == Lang::Ar,
        ..Default::default()
    }
}

/// "Odd" in the sheet; nothing for every week.
pub fn weeks_word(lang: Lang, w: Weeks) -> String {
    match w {
        Weeks::Every => String::new(),
        Weeks::Odd => t(lang, "tt-odd-short", None),
        Weeks::Even => t(lang, "tt-even-short", None),
    }
}

fn kind_key(k: PeriodKind) -> &'static str {
    match k {
        PeriodKind::None => "tt-no-classes",
        PeriodKind::Exams => "tt-exams",
        PeriodKind::Mark => "tt-mark",
    }
}

fn period_row(lang: Lang, p: &Period, today: Day) -> ExportRow {
    let when = match p.to == p.from {
        true => day(lang, &p.from, today.year),
        false => {
            let mut a = FluentArgs::new();
            a.set("from", day(lang, &p.from, today.year));
            a.set("to", day(lang, &p.to, today.year));
            t(lang, "tt-from-to", Some(&a))
        }
    };
    ExportRow {
        id: p.id.clone(),
        title: p.name.clone(),
        line: joined(lang, &[Some(&when), for_whom(lang, p).as_deref()]),
    }
}

fn year_table(year: &str, periods: &[Period], today: Day, chosen: &Chosen) -> pdf::Table {
    let lang = chosen.lang;
    let (what, who) = (chosen.has("tt-what"), chosen.has("tt-who"));
    let on = |iso: &str| match chosen.pdf {
        true => day(lang, iso, today.year),
        false => iso.to_string(),
    };
    let rows = chosen.of(periods, |p| p.id.as_str()).into_iter().map(|p| {
        let kind = what.then(|| t(lang, kind_key(p.kind), None));
        let of = who.then(|| for_whom(lang, p).unwrap_or_else(|| t(lang, "tt-everyone", None)));
        [
            Some(p.name.clone()),
            Some(on(&p.from)),
            Some(on(&p.to)),
            kind,
            of,
        ]
        .into_iter()
        .flatten()
        .collect()
    });
    let heads = [
        (true, "tt-name", 2.0),
        (true, "tt-from", 1.0),
        (true, "tt-to", 1.0),
        (what, "tt-what", 1.2),
        (who, "tt-who", 1.0),
    ];
    pdf::Table {
        title: t(lang, "tt-calendar", None),
        line: year.parse().map(years_label).unwrap_or_default(),
        heads: heads
            .iter()
            .filter(|h| h.0)
            .map(|h| (t(lang, h.1, None), h.2))
            .collect(),
        rows: rows.collect(),
        rtl: lang == Lang::Ar,
        ..Default::default()
    }
}

#[component]
pub fn Timetables(
    #[prop(into)] state: Signal<TimetablesState>,
    look: Look,
    today: Day,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// When the shown copy was read, "09:40"; none when it is from now.
    #[prop(into)]
    loaded_at: Signal<Option<String>>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// Who's free (P7.11), with the same power.
    #[prop(optional)]
    on_free: Option<Callback<()>>,
    doing: Doing,
    acts: Acts,
    /// The options open, or a cell of the sheet being typed in (debug page only).
    #[prop(optional)]
    options_open: bool,
    #[prop(optional)] typing: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let Look {
        calendar,
        picked,
        level,
        year,
        sheet,
        day: on_day,
    } = look;
    let options = RwSignal::new(options_open);

    let book = Memo::new(move |_| match state.get() {
        TimetablesState::Ready(b) => Some(doing.gone.with(|g| without(&b, g))),
        _ => None,
    });
    let edits = Memo::new(move |_| book.with(|b| b.as_ref().is_some_and(|b| b.edit)));
    let limited = Memo::new(move |_| book.with(|b| b.as_ref().is_some_and(|b| b.limited)));
    let blocked = move || matches!(state.get(), TimetablesState::Error(c) if c == "A-403");
    let open_one = Memo::new(move |_| {
        let of = picked.get()?;
        book.with(|b| b.as_ref()?.groups.iter().find(|g| g.of == of).cloned())
    });
    // This group's week, which someone may have been given alone.
    let its_edit = Memo::new(move |_| open_one.with(|g| g.as_ref().is_some_and(|g| g.edit)));
    let writes = Signal::derive(move || {
        let may = if calendar.get() {
            edits.get()
        } else {
            its_edit.get()
        };
        may && !offline.get()
    });
    let levels_list = Memo::new(move |_| book.with(|b| b.as_ref().map(levels).unwrap_or_default()));
    // The level open, while none of its groups is.
    let open_level = Memo::new(move |_| {
        if picked.with(Option::is_some) || calendar.get() {
            return None;
        }
        let l = level.get()?;
        levels_list.with(|all| all.iter().find(|x| x.0 == l).cloned())
    });
    let periods = Memo::new(move |_| {
        book.with(|b| b.as_ref().map(|b| in_year(b, &year.get())))
            .unwrap_or_default()
    });
    let others = Memo::new(move |_| {
        let of = picked.get();
        book.with(|b| {
            b.as_ref().is_some_and(|b| {
                b.groups
                    .iter()
                    .any(|g| !g.sessions.is_empty() && Some(&g.of) != of.as_ref())
            })
        })
    });
    let add = Callback::new(move |_: ()| {
        if let Some(g) = open_one.get_untracked() {
            doing.class.add(&g, phone.then(|| on_day.get_untracked()));
        }
    });
    let copy = Callback::new(move |_: ()| {
        if let Some(g) = open_one.get_untracked() {
            doing.copy_into(&g.of);
        }
    });
    let open_class = Callback::new(move |c: Class| {
        if let Some(g) = open_one.get_untracked() {
            doing.class.edit(&g.of, &c);
        }
    });
    let opens = move || writes.get().then_some(open_class);
    let add_period = Callback::new(move |_: ()| doing.period.add(today, &year.get_untracked()));

    let choices = Signal::derive(move || {
        let lang = ui.lang.get();
        let has = open_one.with(|g| g.as_ref().is_some_and(|g| !g.sessions.is_empty()));
        let week = !calendar.get();
        let edit = writes.get();
        if open_level.with(Option::is_some) {
            return vec![(
                "tt-who-changes".to_string(),
                t(lang, "tt-who-changes", None),
            )];
        }
        // Only who changes them all gives one to somebody.
        let gives =
            edits.get() && !offline.get() && !open_one.with(|g| g.as_ref().is_none_or(|g| g.gone));
        [
            ("tt-copy", week && edit && others.get()),
            ("tt-who-changes", week && gives),
            (
                "xp-export",
                if week {
                    has
                } else {
                    periods.with(|p| !p.is_empty())
                },
            ),
            ("tt-delete", week && edit && has),
        ]
        .into_iter()
        .filter(|c| c.1)
        .map(|(k, _)| (k.to_string(), t(lang, k, None)))
        .collect::<Vec<_>>()
    });
    let export_classes = ExportForm::new("timetable", &WEEK_PARTS);
    let export_periods = ExportForm::new("year-calendar", &YEAR_PARTS);
    let class_rows = Signal::derive(move || {
        let lang = ui.lang.get();
        let words = export_classes.words.get();
        open_one.with(|g| {
            let all = g
                .iter()
                .flat_map(|g| &g.sessions)
                .map(|c| session_row(lang, c));
            all.filter(|r| found(r, &words)).collect::<Vec<_>>()
        })
    });
    let period_rows = Signal::derive(move || {
        let lang = ui.lang.get();
        let words = export_periods.words.get();
        periods.with(|p| {
            let all = p.iter().map(|p| period_row(lang, p, today));
            all.filter(|r| found(r, &words)).collect::<Vec<_>>()
        })
    });
    let make_week = Callback::new(move |c: Chosen| {
        export::ready(
            open_one.with_untracked(|g| g.as_ref().map(|g| week_table(g, &c)).unwrap_or_default()),
        )
    });
    let make_year = Callback::new(move |c: Chosen| {
        export::ready(periods.with_untracked(|p| year_table(&year.get_untracked(), p, today, &c)))
    });
    let choose = Callback::new(move |v: String| match v.as_str() {
        "tt-copy" => copy.run(()),
        "tt-who-changes" => {
            let of = open_one.with_untracked(|g| g.as_ref().map(|g| g.of.clone()));
            let level = || open_level.with_untracked(|l| l.as_ref().map(|l| l.0.clone()));
            if let Some(of) = of.or_else(|| level().map(|level| Group { level, group: None })) {
                acts.on_who.run(of);
            }
        }
        "tt-delete" => {
            if let Some(g) = open_one.get_untracked() {
                acts.on_gone.run(Gone::Week(g.of));
            }
        }
        _ if calendar.get_untracked() => export_periods.start(String::new()),
        _ => export_classes.start(String::new()),
    });
    let options_title = Signal::derive(move || {
        let lang = ui.lang.get();
        if calendar.get() {
            return year.get().parse().map(years_label).unwrap_or_default();
        }
        if let Some((l, _)) = open_level.get() {
            return l;
        }
        open_one.with(|g| g.as_ref().map(|g| place(lang, &g.of)).unwrap_or_default())
    });
    let more = move || {
        let any = Memo::new(move |_| {
            !choices.with(Vec::is_empty) && !(calendar.get() && periods.with(Vec::is_empty))
        });
        view! {
            <Show when=move || any.get()>
                <span class="menu-anchor wo-more ct-more">
                    <IconButton icon=Icon::More label=tr("tt-options")
                        on_click=Callback::new(move |_| options.update(|o| *o = !*o)) />
                    <ChoiceMenu title=options_title value=RwSignal::new(String::new()) open=options
                        phone=Signal::stored(phone) options=choices on_pick=choose />
                </span>
            </Show>
        }
    };
    let offline_note = move || {
        offline
            .get()
            .then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    // What was just deleted, with Undo; or that it wasn't, or that a row isn't saved.
    let notes = move || {
        let lang = ui.lang.get();
        if let Some(code) = doing.table.failed() {
            let mut a = FluentArgs::new();
            a.set("code", whole(&code));
            let again = move |_| doing.table.again(ui.lang.get_untracked(), acts.on_row);
            return Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>
                            {t(lang, "tt-still-here", None)} " "
                            <button type="button" class="link-button t-label-regular" disabled=offline
                                on:click=again>{t(lang, "tt-again", None)}</button>
                            ". " {t(lang, "tt-code", Some(&a))}
                        </span>
                    </p>
                }
                .into_any(),
            );
        }
        if let Some(code) = doing.delete_failed.get() {
            let mut a = FluentArgs::new();
            a.set("code", whole(&code));
            return Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(lang, "ct-not-deleted", Some(&a))}</span>
                    </p>
                }
                .into_any(),
            );
        }
        if let Some(code) = doing.who_failed.get() {
            let mut a = FluentArgs::new();
            a.set("code", whole(&code));
            return Some(
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>{t(lang, "tt-who-failed", Some(&a))}</span>
                    </p>
                }
                .into_any(),
            );
        }
        let last = doing.gone.with(|g| g.last().cloned())?;
        let mut a = FluentArgs::new();
        a.set(
            "name",
            match &last {
                Gone::Class(c, _) => c.subject.clone(),
                Gone::Period(p) => p.name.clone(),
                Gone::Week(g) => place(lang, g),
            },
        );
        let key = match last {
            Gone::Week(_) => "tt-week-deleted",
            _ => "tt-deleted",
        };
        Some(
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>
                        {t(lang, key, Some(&a))}
                        " "
                        <button type="button" class="link-button t-label"
                            on:click=move |_| doing.undo(&last)>{t(lang, "settings-undo", None)}</button>
                    </span>
                </p>
            }
            .into_any(),
        )
    };

    let switcher = move || {
        let one = move |v: bool, key: &'static str| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (calendar.get() == v).to_string()
                    on:click=move |_| if calendar.get_untracked() != v { calendar.set(v) }>{tr(key)}</button>
            }
        };
        view! {
            <div class="views" role="group" aria-label=tr("tool-timetables")>
                {one(false, "tool-timetables")}
                {one(true, "tt-calendar")}
                {on_free.map(|go| view! {
                    <button type="button" class="view t-label" on:click=move |_| go.run(())>{tr("free-title")}</button>
                })}
            </div>
        }
    };
    let start_groups = Callback::new(move |_: ()| {
        if let Some((l, its)) = open_level.get_untracked() {
            doing.groups.start(&l, &its);
        }
    });
    let pick = Callback::new(move |g: GroupWeek| look.pick(&g));
    let group_rows = move || {
        let lang = ui.lang.get();
        let all = levels_list.get();
        if all.is_empty() {
            return view! {
                <StateBlock icon=Icon::Workshop title=tr("tt-no-groups") body=tr("tt-no-groups-body") />
            }
            .into_any();
        }
        let all = all
            .into_iter()
            .map(|(l, its)| {
                let line = level_line(lang, &its);
                let name = l.clone();
                let on = {
                    let l = l.clone();
                    Signal::derive(move || !phone && open_level.with(|o| o.as_ref().is_some_and(|o| o.0 == l)))
                };
                // A phone opens the level; the PC has room for its groups under it.
                let open = !phone && level.with(|o| o.as_ref() == Some(&l)) && real(&its).next().is_some();
                let under = open.then(|| {
                    its.into_iter()
                        .map(|g| {
                            let of = g.of.clone();
                            let on = Signal::derive(move || picked.with(|p| p.as_ref() == Some(&of)));
                            view! {
                                <div class="tt-under" role="none">
                                    <ListRow title=group_name(lang, &g.of) caption=changed_line(lang, &g, today) selected=on end=RowEnd::Chevron
                                        on_click=Callback::new(move |_| pick.run(g.clone())) />
                                </div>
                            }
                        })
                        .collect_view()
                });
                view! {
                    <ListRow title=name caption=line selected=on end=RowEnd::Chevron
                        on_click=Callback::new(move |_| look.open(&l)) />
                    {under}
                }
            })
            .collect_view();
        view! { <ListCard>{all}</ListCard> }.into_any()
    };
    let level_rows = move |level: String, its: Vec<GroupWeek>| {
        view! {
            <LevelRows level=level its=its today=today edits=edits.get() offline=offline
                on_pick=pick on_groups=start_groups />
        }
    };
    let year_options = Memo::new(move |_| {
        let all = book.with(|b| b.as_ref().map(|b| years(b, today)).unwrap_or_default());
        all.into_iter()
            .map(|y| SelectOption {
                value: y.to_string(),
                label: years_label(y),
            })
            .collect::<Vec<_>>()
    });
    let year_rows = move || {
        let all = year_options
            .get()
            .into_iter()
            .map(|o| {
                let v = o.value.clone();
                let on = Signal::derive(move || year.with(|y| *y == v));
                view! {
                    <ListRow title=o.label selected=on end=RowEnd::Chevron
                        on_click=Callback::new(move |_| year.set(o.value.clone())) />
                }
            })
            .collect_view();
        view! { <ListCard>{all}</ListCard> }
    };
    let ready = Memo::new(move |_| book.with(Option::is_some));
    // While there is nothing to show: loading, or why not.
    let waiting = move || {
        let lang = ui.lang.get();
        match state.get() {
            TimetablesState::Error(c) if c == "A-403" => view! {
                <StateBlock icon=Icon::Lock title=tr("tt-blocked") body=whole(&t(lang, "people-blocked-body", None)) />
            }
            .into_any(),
            TimetablesState::Error(code) => not_loaded(lang, "tt-error", code, on_retry),
            _ => view! {
                <div class="ct-loading" role="status" aria-label=tr("tt-loading")>
                    {(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
        }
    };

    let empty_week = move |g: &Group| {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("name", place(lang, g));
        // How to begin is for whoever can.
        let body = match (its_edit.get(), others.get()) {
            (false, _) => String::new(),
            (true, true) => t(lang, "tt-none-body", None),
            (true, false) => t(lang, "tt-none-first", None),
        };
        view! { <StateBlock icon=Icon::Workshop title=t(lang, "tt-none", Some(&a)) body=body /> }
    };
    // The year's periods, and which weeks are odd.
    let year_body = move || {
        let lang = ui.lang.get();
        let all = periods.get();
        let odd = book.with(|b| b.as_ref().is_some_and(|b| odd_week(&b.odd_from, today)));
        let none = all.is_empty().then(|| {
            let mut a = FluentArgs::new();
            a.set("years", year.get().parse().map(years_label).unwrap_or_default());
            let body = if edits.get() { t(lang, "tt-no-dates-body", None) } else { String::new() };
            view! { <StateBlock icon=Icon::Workshop title=t(lang, "tt-no-dates", Some(&a)) body=body /> }
        });
        let press = writes.get();
        let some = (!all.is_empty()).then(|| {
            let all = all
                .into_iter()
                .map(|p| {
                    let when = dates(lang, &p);
                    let line = match for_whom(lang, &p) {
                        Some(w) => [when, w].sentences(),
                        None => when,
                    };
                    let name = p.name.clone();
                    if press {
                        view! {
                            <ListRow title=name caption=line end=RowEnd::Chevron
                                on_click=Callback::new(move |_| doing.period.edit(&p)) />
                        }
                        .into_any()
                    } else {
                        view! { <ReadRow title=name caption=line /> }.into_any()
                    }
                })
                .collect_view();
            let line = t(lang, if odd { "tt-now-odd" } else { "tt-now-even" }, None);
            let count = if press {
                view! {
                    <ListRow title=tr("tt-odd-even") caption=line end=RowEnd::Chevron
                        on_click=Callback::new(move |_| doing.count_weeks(odd)) />
                }
                .into_any()
            } else {
                view! { <ReadRow title=t(lang, "tt-odd-even", None) caption=line /> }.into_any()
            };
            view! {
                <ListCard>{all}</ListCard>
                <ListCard>{count}</ListCard>
            }
        });
        view! { {none} {some} }
    };
    let sheets = move || {
        view! {
            <TimetableSheets doing=doing acts=acts book=book phone=phone offline=offline today=today />
            <ExportWindow form=export_classes rows=class_rows count="tt-sessions" make=make_week />
            <ExportWindow form=export_periods rows=period_rows count="tt-periods" make=make_year />
            <GroupSheets form=doing.groups editors=doing.editors phone=phone offline=offline
                on_save=acts.on_groups on_editors=acts.on_editors />
        }
    };

    if phone {
        return view! {
            <div class="ct tt ct-phone">
                {move || {
                    let one = open_one.with(|g| g.as_ref().map(|g| g.of.clone())).filter(|_| !calendar.get());
                    if let Some(of) = one {
                        let name = place(ui.lang.get(), &of);
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back")
                                    on_click=Callback::new(move |_| picked.set(None)) />
                                <span class="ct-nav-end">
                                    {move || its_edit.get().then(|| view! {
                                        <Button label=tr("ct-add") kind=ButtonKind::Quiet disabled=offline on_click=add />
                                    })}
                                    {more}
                                </span>
                            </div>
                            <div class="ct-page">
                                <h1 class="t-title tt-name">{name}</h1>
                                {offline_note}
                                {notes}
                                {move || {
                                    let g = open_one.get()?;
                                    if g.sessions.is_empty() {
                                        return Some(empty_week(&g.of).into_any());
                                    }
                                    let days = week_days(&g.sessions);
                                    let d = on_day.get();
                                    let its = g.sessions.into_iter().filter(|c| c.day == d).collect::<Vec<_>>();
                                    Some(view! {
                                        <DayWords value=on_day days=days />
                                        <DayList sessions=its on_open=opens() />
                                    }.into_any())
                                }}
                            </div>
                        }
                        .into_any();
                    }
                    if let Some((l, its)) = open_level.get() {
                        let has = real(&its).next().is_some();
                        return view! {
                            <div class="auth-nav give-nav ct-nav">
                                <IconButton icon=Icon::Back label=tr("go-back")
                                    on_click=Callback::new(move |_| level.set(None)) />
                                <span class="ct-nav-end">
                                    {move || (has && edits.get()).then(|| view! {
                                        <Button label=tr("tt-edit-groups") kind=ButtonKind::Quiet disabled=offline on_click=start_groups />
                                    })}
                                    {move || (edits.get() && !offline.get()).then(more)}
                                </span>
                            </div>
                            <div class="ct-page">
                                <h1 class="t-title tt-name">{l.clone()}</h1>
                                {offline_note}
                                {notes}
                                {level_rows(l, its)}
                            </div>
                        }
                        .into_any();
                    }
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                            <span class="ct-nav-end">
                                {move || (calendar.get() && edits.get()).then(|| view! {
                                    <Button label=tr("ct-add") kind=ButtonKind::Quiet disabled=offline on_click=add_period />
                                })}
                                {move || calendar.get().then(more)}
                            </span>
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{tr("tool-timetables")}</h1>
                            {offline_note}
                            <Show when=move || !blocked() && !limited.get()>{switcher}</Show>
                            {notes}
                            {move || if !ready.get() {
                                waiting().into_any()
                            } else if calendar.get() {
                                view! {
                                    <Show when=move || year_options.with(|y| y.len() > 1)>
                                        <Select label=tr("of-year") options=year_options value=year />
                                    </Show>
                                    {year_body}
                                }.into_any()
                            } else {
                                group_rows().into_any()
                            }}
                        </div>
                    }
                    .into_any()
                }}
                {sheets()}
            </div>
        }
        .into_any();
    }

    let week_of = Memo::new(move |_| {
        open_one.with(|g| g.as_ref().map(|g| (g.of.clone(), g.sessions.is_empty())))
    });
    // Only whether it loads: a saved row must not draw the sheet being typed in again.
    let loading = Memo::new(move |_| state.with(|s| matches!(s, TimetablesState::Loading)));
    let pane = move || {
        ui.lang.track();
        if loading.get() {
            return Some(view! {
                <Inspector><div class="ct-pane tt-pane"><SkeletonCard /><SkeletonCard /></div></Inspector>
            }.into_any());
        }
        if !ready.get() {
            return None;
        }
        if calendar.get() {
            return Some(view! {
                <Inspector>
                    <div class="ct-pane tt-pane">
                        {notes}
                        <div class="tt-top">
                            <h2 class="t-title">{move || year.get().parse().map(years_label).unwrap_or_default()}</h2>
                            {move || edits.get().then(|| view! {
                                <Button label=tr("tt-add-period") kind=ButtonKind::Secondary disabled=offline on_click=add_period />
                            })}
                            {more}
                        </div>
                        {year_body}
                    </div>
                </Inspector>
            }.into_any());
        }
        if let Some((l, its)) = open_level.get() {
            let has = real(&its).next().is_some();
            return Some(view! {
                <Inspector>
                    <div class="ct-pane tt-pane">
                        {notes}
                        <div class="tt-top">
                            <h2 class="t-title">{l.clone()}</h2>
                            {move || (has && edits.get()).then(|| view! {
                                <Button label=tr("tt-edit-groups") kind=ButtonKind::Secondary disabled=offline on_click=start_groups />
                            })}
                            {move || (edits.get() && !offline.get()).then(more)}
                        </div>
                        {level_rows(l, its)}
                    </div>
                </Inspector>
            }.into_any());
        }
        let (of, empty) = week_of.get()?;
        let name = place(ui.lang.get_untracked(), &of);
        let body = if empty && !sheet.get() {
            empty_week(&of).into_any()
        } else {
            let its = Group::clone(&of);
            view! {
                {move || {
                    let mine = |p: &Period| {
                        p.level.as_ref().is_none_or(|l| *l == its.level) && (p.group.is_none() || p.group == its.group)
                    };
                    let now = book.with(|b| b.as_ref().map(|b| in_year(b, &year_of(today).to_string())).unwrap_or_default());
                    let now: Vec<_> = now.into_iter().filter(mine).collect();
                    (!now.is_empty()).then(|| view! { <Strip periods=now today=today /> })
                }}
                <p class="t-caption tt-about">{tr("tt-about-week")}</p>
                {move || if sheet.get() {
                    view! { <Table table=doing.table week=open_one writes=writes acts=acts typing=typing /> }.into_any()
                } else {
                    let sessions = open_one.get().map(|g| {
                        let mut all = g.sessions;
                        doing.table.over(&g.of, &mut all);
                        all.extend(doing.class.draft(ui.lang.get()));
                        all
                    }).unwrap_or_default();
                    view! { <Week sessions=sessions on_open=opens() /> }.into_any()
                }}
            }
            .into_any()
        };
        Some(view! {
            <Inspector>
                <div class="ct-pane tt-pane">
                    {notes}
                    <div class="tt-top">
                        <h2 class="t-title">{name}</h2>
                        // One word that changes the layout to the other one, as in the photo review.
                        <Show when=move || !empty || its_edit.get()>
                            <Button label=Signal::derive(move || t(ui.lang.get(), if sheet.get() { "tt-week" } else { "tt-sheet" }, None))
                                kind=ButtonKind::Quiet on_click=Callback::new(move |_| sheet.update(|s| *s = !*s)) />
                        </Show>
                        {move || its_edit.get().then(|| view! {
                            // With nothing yet, adding is the one thing to do.
                            <Button label=tr("tt-add") disabled=offline on_click=add
                                kind=if empty { ButtonKind::Primary } else { ButtonKind::Secondary } />
                        })}
                        {more}
                    </div>
                    {body}
                </div>
            </Inspector>
        }.into_any())
    };
    view! {
        <div class="ct tt pc-main" on:click=move |ev| if on_empty(&ev) { options.set(false) }>
            <section class="list-pane ct-list tt-list">
                <h1 class="t-title">{tr("tool-timetables")}</h1>
                {offline_note}
                <Show when=move || !blocked() && !limited.get()>{switcher}</Show>
                {move || if !ready.get() {
                    waiting().into_any()
                } else if calendar.get() {
                    year_rows().into_any()
                } else {
                    group_rows().into_any()
                }}
            </section>
            {pane}
            {sheets()}
        </div>
    }
    .into_any()
}

/// A row that only reads: nothing to press.
#[component]
fn ReadRow(title: String, caption: String) -> impl IntoView {
    view! {
        <div class="row">
            <span class="row-text">
                <span class="row-title t-body">{title}</span>
                <span class="row-caption t-caption">{caption}</span>
            </span>
        </div>
    }
}

/// The sample week of the debug page: Figma's.
fn sample(lang: Lang, calendar: bool) -> Book {
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let class = |id: &str, day, from: &str, to: &str, subject, kind, room: String| Class {
        id: id.into(),
        day,
        from: from.into(),
        to: to.into(),
        subject,
        kind: Some(kind),
        room: Some(room),
        weeks: if id == "micro" {
            Weeks::Odd
        } else {
            Weeks::Every
        },
    };
    let amphi = |l: &str| match lang {
        Lang::Ar => format!("المدرج {l}"),
        _ => format!("Amphi {l}"),
    };
    let lab_room = |n: u8| {
        say(
            &format!("Lab {n}"),
            &format!("TP {n}"),
            &format!("المخبر {n}"),
        )
    };
    let week = vec![
        class(
            "analog",
            1,
            "08:00",
            "09:30",
            say(
                "Analog electronics",
                "Électronique analogique",
                "الإلكترونيك التماثلي",
            ),
            Kind::Lecture,
            amphi("B"),
        ),
        class(
            "signals",
            1,
            "09:40",
            "11:10",
            say("Signals", "Signaux", "الإشارات"),
            Kind::Tutorial,
            "A12".into(),
        ),
        class(
            "digital",
            2,
            "08:00",
            "11:00",
            say(
                "Digital electronics",
                "Électronique numérique",
                "الإلكترونيك الرقمي",
            ),
            Kind::Lab,
            lab_room(3),
        ),
        class(
            "maths",
            3,
            "13:00",
            "14:30",
            say("Maths 3", "Maths 3", "رياضيات 3"),
            Kind::Lecture,
            amphi("A"),
        ),
        class(
            "micro",
            4,
            "09:40",
            "12:50",
            say("Microcontrollers", "Microcontrôleurs", "المتحكمات الدقيقة"),
            Kind::Lab,
            lab_room(2),
        ),
        class(
            "english",
            5,
            "08:00",
            "09:30",
            say("English", "Anglais", "الإنجليزية"),
            Kind::Tutorial,
            "B07".into(),
        ),
    ];
    let group = |level: &str, group: &str, changed: Option<&str>| GroupWeek {
        of: Group {
            level: level.into(),
            group: Some(group.into()),
        },
        gone: false,
        edit: true,
        people: Some(23),
        changed: changed.map(String::from),
        sessions: if changed.is_some() {
            week.clone()
        } else {
            Vec::new()
        },
    };
    let mut groups: Vec<_> = (1..=6)
        .map(|n| group("L1", &n.to_string(), Some("2026-10-04")))
        .collect();
    groups.extend([
        group("L2", "1", Some("2026-10-04")),
        group("L2", "2", Some("2026-10-04")),
        group("L3", "2", Some("2026-10-04")),
        group("L3", "1", None),
        group(
            "M1",
            &say("automation", "automatique", "الآلية"),
            Some("2026-10-05"),
        ),
        group(
            "M2",
            &say("electronics", "électronique", "الإلكترونيك"),
            Some("2026-10-05"),
        ),
    ]);
    let period = |id: &str, name: String, from: &str, to: &str, kind| Period {
        id: id.into(),
        name,
        from: from.into(),
        to: to.into(),
        kind,
        about: id == "ramadan",
        ..Period::default()
    };
    let holiday = PeriodKind::None;
    let mut periods = vec![
        period(
            "autumn",
            say("Autumn holiday", "Vacances d’automne", "عطلة الخريف"),
            "2026-10-01",
            "2026-11-12",
            holiday,
        ),
        period(
            "winter",
            say("Winter holidays", "Vacances d’hiver", "عطلة الشتاء"),
            "2026-12-18",
            "2027-01-02",
            holiday,
        ),
        period(
            "tests",
            say(
                "Tests, semester 1",
                "Contrôles, semestre 1",
                "الفروض، السداسي 1",
            ),
            "2027-01-03",
            "2027-01-07",
            PeriodKind::Exams,
        ),
        period(
            "exams",
            say(
                "Exams, semester 1",
                "Examens, semestre 1",
                "امتحانات السداسي 1",
            ),
            "2027-01-17",
            "2027-01-28",
            PeriodKind::Exams,
        ),
        period(
            "break",
            say(
                "Semester break",
                "Vacances de fin de semestre",
                "عطلة ما بين السداسيين",
            ),
            "2027-01-31",
            "2027-02-04",
            holiday,
        ),
        period(
            "ramadan",
            say("Ramadan", "Ramadan", "رمضان"),
            "2027-02-08",
            "2027-03-09",
            PeriodKind::Mark,
        ),
        period(
            "spring",
            say("Spring holidays", "Vacances de printemps", "عطلة الربيع"),
            "2027-03-18",
            "2027-04-03",
            holiday,
        ),
        period(
            "exams2",
            say(
                "Exams, semester 2",
                "Examens, semestre 2",
                "امتحانات السداسي 2",
            ),
            "2027-05-23",
            "2027-06-03",
            PeriodKind::Exams,
        ),
        period(
            "old",
            say("Winter holidays", "Vacances d’hiver", "عطلة الشتاء"),
            "2025-12-18",
            "2026-01-03",
            holiday,
        ),
    ];
    // Figma's strip and its calendar don't list the same ones.
    periods.retain(|p| match calendar {
        true => p.id != "autumn",
        false => p.id != "tests" && p.id != "break",
    });
    Book {
        edit: true,
        limited: false,
        odd_from: "2026-08-29".into(),
        groups,
        periods,
    }
}

/// The debug page `#timetables-…`: every state with samples.
#[component]
pub fn TimetablesPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let pc = use_pc().get_untracked();
    let today = Day {
        year: 2026,
        month: 12,
        day: 12,
    };
    let is = |all: &[&str]| all.contains(&state.as_str());
    let calendar = is(&[
        "year",
        "yearoptions",
        "period",
        "changeperiod",
        "noname",
        "oddeven",
        "nodates",
        "perioddeleted",
    ]);
    let mut book = sample(lang, calendar);
    let look = Look::new(today);
    look.calendar.set(calendar);
    let doing = Doing::new();
    let of = |n: &str| {
        let mut all = book.groups.iter();
        all.find(|g| g.of.level == "L3" && g.of.group.as_deref() == Some(n))
            .cloned()
    };
    let (full, empty) = (of("2"), of("1"));
    if is(&["nodates"]) {
        book.periods.retain(|p| p.id == "old");
    }
    if is(&["readonly", "readonlysheet"]) {
        book.edit = false;
        book.groups.iter_mut().for_each(|g| g.edit = false);
    }
    if is(&["limited"]) {
        book.edit = false;
        book.limited = true;
        book.groups.retain(|g| g.of.level == "L3");
        for g in &mut book.groups {
            g.people = None;
        }
    }
    let levels_shown = is(&[
        "level",
        "leveloptions",
        "nolevelgroups",
        "groups",
        "groupsfirst",
        "groupsremove",
        "groupsnotsaved",
        "groupname",
        "grouptaken",
        "editors",
        "editorslevel",
    ]);
    if levels_shown {
        // Two of L1's six aren't filled, and L2 has no groups (1200:102483, 1200:202424).
        for (i, g) in book
            .groups
            .iter_mut()
            .filter(|g| g.of.level == "L1")
            .enumerate()
        {
            g.people = Some([23, 25, 24, 22, 24, 0][i % 6]);
            if i > 3 {
                g.changed = None;
                g.sessions.clear();
            }
        }
        let mut l2 = book
            .groups
            .iter()
            .position(|g| g.of.level == "L2")
            .map(|i| book.groups[i].clone());
        if let Some(g) = &mut l2 {
            g.of.group = None;
            g.people = Some(48);
        }
        let at = book
            .groups
            .iter()
            .position(|g| g.of.level == "L2")
            .unwrap_or(0);
        book.groups.retain(|g| g.of.level != "L2");
        book.groups.splice(at..at, l2);
    }
    if is(&["nogroups"]) {
        book.groups.clear();
    }
    let list = is(&["full", "offline", "readonly"]) && !pc;
    if levels_shown {
        look.open(if is(&["nolevelgroups", "groupsfirst"]) {
            "L2"
        } else {
            "L1"
        });
    } else if !calendar && !list && !is(&["loading", "error", "blocked", "nogroups"]) {
        let g = if is(&["empty"]) { &empty } else { &full };
        if let Some(g) = g {
            look.pick(g);
        }
    }
    if let Some(g) = &full {
        if is(&["sheet", "typing", "badrow", "readonlysheet"]) {
            look.sheet.set(true);
        }
        match state.as_str() {
            "typing" => doing.table.sample(lang, g, None),
            "badrow" => doing.table.sample_wrong(lang, g),
            "notsaved" => doing.table.sample(lang, g, Some("D-500")),
            "deleted" => {
                if let Some(c) = g.sessions.iter().find(|c| c.id == "signals") {
                    doing.gone.set(vec![Gone::Class(c.clone(), g.of.clone())]);
                }
            }
            "weekdeleted" => doing.gone.set(vec![Gone::Week(g.of.clone())]),
            "notdeleted" => doing.delete_failed.set(Some("D-500".into())),
            _ => {}
        }
    }
    if is(&["perioddeleted"])
        && let Some(p) = book.periods.iter().find(|p| p.id == "ramadan")
    {
        doing.gone.set(vec![Gone::Period(p.clone())]);
    }
    show_sample(lang, doing, &book, &state);
    let l1: Vec<_> = book
        .groups
        .iter()
        .filter(|g| g.of.level == "L1")
        .cloned()
        .collect();
    timetable_groups::show_sample(doing.groups, doing.editors, lang, &l1, &state);
    let offline = is(&["offline"]);
    let shown = match state.as_str() {
        "loading" => TimetablesState::Loading,
        "error" => TimetablesState::Error("D-503".into()),
        "blocked" => TimetablesState::Error("A-403".into()),
        _ => TimetablesState::Ready(book),
    };
    let nothing = Callback::new(|_: ()| ());
    let acts = Acts {
        on_class: nothing,
        on_period: nothing,
        on_groups: nothing,
        on_who: Callback::new(|_| ()),
        on_editors: Callback::new(|_| ()),
        on_copy: Callback::new(|_| ()),
        on_count: Callback::new(|_| ()),
        on_gone: Callback::new(|_| ()),
        on_row: Callback::new(|_| ()),
    };
    let screen = view! {
        <Timetables state=Signal::stored(shown) look=look today=today phone=!pc offline=offline
            loaded_at=Signal::stored(offline.then(|| "09:40".to_string()))
            on_retry=nothing on_back=nothing on_free=nothing doing=doing acts=acts
            options_open=is(&["options", "yearoptions"]) typing=is(&["typing"]) />
    };
    if !pc {
        return screen.into_any();
    }
    view! {
        <PcShell expanded=RwSignal::new(true)
            tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics, Tool::Timetables])
            selected=RwSignal::new("timetables")>
            {screen}
        </PcShell>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> Day {
        Day::parse(s).unwrap()
    }

    #[test]
    fn a_week_starts_on_saturday() {
        assert_eq!(day_name(Lang::En, 0), "Sat");
        assert_eq!(day_name(Lang::En, 6), "Fri");
        assert_eq!(day_name(Lang::Ar, 2), "الإثنين");
        let week = |day| {
            week_days(&[Class {
                day,
                ..Class::default()
            }])
        };
        assert_eq!(week(1), [0, 1, 2, 3, 4, 5]);
        assert_eq!(week(6).len(), 7);
    }

    #[test]
    fn odd_and_even_weeks_change_on_saturday() {
        let odd = |day: &str| odd_week("2026-08-29", d(day));
        assert!(odd("2026-08-29") && odd("2026-09-04"));
        assert!(!odd("2026-09-05") && !odd("2026-12-12"));
        // Before it too.
        assert!(!odd("2026-08-28") && odd("2026-08-21"));
    }

    #[test]
    fn groups_are_under_their_level() {
        let book = sample(Lang::En, false);
        let all = levels(&book);
        let names: Vec<_> = all.iter().map(|l| (l.0.as_str(), l.1.len())).collect();
        assert_eq!(names[0], ("L1", 6));
        assert_eq!(names.iter().map(|l| l.1).sum::<usize>(), book.groups.len());
        assert_eq!(slug(&book.groups[1].of), "l1-2");
        let everyone = Group {
            level: "M2".into(),
            group: None,
        };
        // A level's own page and its one week don't share an address.
        assert_eq!(
            (slugged("M2"), slug(&everyone)),
            ("m2".into(), "m2-all".into())
        );
    }

    #[test]
    fn the_file_has_what_is_ticked() {
        let book = sample(Lang::En, true);
        let g = book.groups.iter().find(|g| !g.sessions.is_empty()).unwrap();
        let mut some = Chosen::sample(&["tt-room", "tt-weeks"]);
        some.ids = g.sessions.iter().map(|c| c.id.clone()).collect();
        let table = week_table(g, &some);
        assert_eq!(table.rows.len(), g.sessions.len());
        let heads: Vec<_> = table.heads.iter().map(|h| h.0.as_str()).collect();
        assert!(!heads.contains(&"Kind") && heads.contains(&"Room"));
        assert!(table.rows.iter().all(|r| r.len() == heads.len()));
        some.ids.truncate(1);
        assert_eq!(week_table(g, &some).rows.len(), 1);
        let mut year = Chosen::sample(&["tt-who"]);
        year.ids = vec!["winter".into()];
        let table = year_table("2026", &book.periods, d("2026-12-15"), &year);
        assert_eq!(
            (table.rows.len(), table.heads.len(), table.rows[0].len()),
            (1, 4, 4)
        );
        let row = session_row(Lang::En, &g.sessions[0]);
        assert!(found(&row, "") && found(&row, &row.title.to_uppercase()) && !found(&row, "zzz"));
    }

    #[test]
    fn dates_say_the_month_once() {
        let book = sample(Lang::En, true);
        let says = |id: &str, lang| {
            let p = book.periods.iter().find(|p| p.id == id).unwrap();
            dates(lang, p).replace(['\u{2068}', '\u{2069}'], "")
        };
        assert_eq!(says("tests", Lang::En), "Sun 3 to Thu 7 Jan");
        assert_eq!(says("winter", Lang::En), "Fri 18 Dec to Sat 2 Jan");
        assert_eq!(says("winter", Lang::Fr), "Ven. 18 déc. à sam. 2 janv.");
        assert_eq!(says("ramadan", Lang::En), "About Mon 8 Feb to Tue 9 Mar");
    }

    #[test]
    fn long_words_are_cut_with_a_hyphen() {
        let cut = |w: &str| hyphened(w).replace('\u{ad}', "-");
        assert_eq!(
            cut("Microcontrollers"),
            "Mic-ro-con-trol-lers".replacen("Mic-ro", "Micro", 1)
        );
        assert_eq!(cut("Électromagnétisme"), "Élec-tro-ma-gné-tisme");
        assert_eq!(cut("Analog electronics"), "Analog elec-tro-nics");
        assert_eq!(cut("Maths 3"), "Maths 3");
        assert_eq!(cut("المتحكمات الدقيقة"), "المتحكمات الدقيقة");
    }

    #[test]
    fn sessions_at_the_same_time_share_the_day() {
        let c = |from: &str, to: &str| Class {
            from: from.into(),
            to: to.into(),
            ..Class::default()
        };
        let day = [
            c("08:00", "09:30"),
            c("08:00", "11:00"),
            c("09:40", "11:10"),
            c("13:00", "14:30"),
        ];
        assert_eq!(beside(&day), [(0, 2), (1, 2), (0, 2), (0, 1)]);
    }

    #[test]
    fn periods_go_on_the_first_line_with_room() {
        let book = sample(Lang::En, false);
        let all = bars(&in_year(&book, "2026"), 2026, 756.0);
        let lines: Vec<_> = all.iter().map(|b| b.line).collect();
        assert_eq!(lines, [0, 0, 1, 0, 0, 0]);
        assert!(all.iter().all(|b| b.start >= 0.0 && b.start < 1.0));
    }

    #[test]
    fn a_room_that_says_it_isn_t_said_twice() {
        let mut c = Class {
            kind: Some(Kind::Lab),
            room: Some("Lab 3".into()),
            ..Class::default()
        };
        assert_eq!(class_line(Lang::En, &c), "Lab 3");
        c.room = Some("A12".into());
        c.weeks = Weeks::Odd;
        assert_eq!(class_line(Lang::En, &c), "Lab, A12, odd weeks");
        assert_eq!(
            slug(&Group {
                level: "L3".into(),
                group: Some("2".into())
            }),
            "l3-2"
        );
    }
}
