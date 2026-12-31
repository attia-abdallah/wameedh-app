//! P7.11 Who's free (294:41823): everyone at a time, one person's week, a time when some are
//! all free, and how many are in each part of a week. Who isn't free shows what they are in,
//! so whoever plans can judge; never why someone is away (R105).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use std::collections::HashMap;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::availability::{AtATime, Busy, BusyTimes, Club, Then};
use wameedh_supa::contacts::{GroupTitle, Reader};
use wameedh_supa::people::FoundPerson;
use wameedh_supa::schedule::{Piece, ScheduleWeek, State};
use wameedh_supa::timetables::{Group, Kind};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Select, SelectOption, Sheet, SkeletonRow, TextField,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::contact_form::{Picker, ShareSheet};
use crate::screens::contacts::{Avatar, capital, comma, day as said_day, joined, ltr, not_loaded};
use crate::screens::free_times::{CLOSE, Common, OPEN, away_then, common};
use crate::screens::no_posts::Finder;
use crate::screens::people::title_name;
use crate::screens::schedule::{Grid, ScheduleState, TimeForm, clock, day_of, saturday, year_note};
use crate::screens::search::plain;
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::shell::{Inspector, InspectorEmpty};
use crate::screens::ticket_form::Started;
use crate::screens::timetables::{DayWords, class_line, day_name, kind_word, minutes, place};
use crate::shared::load::Load;
use crate::shared::names::PersonName;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum View {
    #[default]
    Time,
    Person,
    Find,
    Week,
}

/// What is asked for.
#[derive(Clone, Copy)]
pub struct Look {
    pub view: RwSignal<View>,
    /// A title's id; empty: everyone who has one.
    pub who: RwSignal<String>,
    pub day: RwSignal<String>,
    pub from: RwSignal<String>,
    pub to: RwSignal<String>,
    pub finder: Finder,
    pub person: RwSignal<Option<FoundPerson>>,
    /// The Saturday of the week shown of them, and the day a phone shows.
    pub person_week: RwSignal<Day>,
    pub person_day: RwSignal<u8>,
    /// Those a time is looked for.
    pub adder: Finder,
    pub picker: Picker,
    pub chosen: RwSignal<Vec<FoundPerson>>,
    pub long: RwSignal<String>,
    /// "2026-12-12|2026-12-17".
    pub between: RwSignal<String>,
    /// The heat map's Saturday.
    pub week: RwSignal<String>,
    hour: RwSignal<(u8, i32)>,
    hour_open: RwSignal<bool>,
    all_shown: RwSignal<bool>,
}

/// The days a time is looked for in: what is left of this week, the next three, or all of
/// them. Friday is the weekend: a week goes to Thursday.
fn ranges(today: Day) -> Vec<(Day, Day)> {
    let first = saturday(today);
    let mut all: Vec<_> = (0..4)
        .map(|n| (first.add_days(n * 7), first.add_days(n * 7 + 5)))
        .filter(|(_, end)| *end >= today)
        .map(|(start, end)| (if start < today { today } else { start }, end))
        .collect();
    if let (Some(a), Some(b)) = (all.first().copied(), all.last().copied()) {
        all.push((a.0, b.1));
    }
    all
}

fn range_value((a, b): (Day, Day)) -> String {
    format!("{}|{}", a.iso(), b.iso())
}

impl Look {
    pub fn new(today: Day, now: &str) -> Self {
        let look = Self {
            view: RwSignal::new(View::Time),
            who: RwSignal::new(String::new()),
            day: RwSignal::new(today.iso()),
            from: RwSignal::new(String::new()),
            to: RwSignal::new(String::new()),
            finder: Finder::new(),
            person: RwSignal::new(None),
            person_week: RwSignal::new(saturday(today)),
            person_day: RwSignal::new(day_of(today)),
            adder: Finder::new(),
            picker: Picker::new(),
            chosen: RwSignal::new(Vec::new()),
            long: RwSignal::new("60".into()),
            between: RwSignal::new(String::new()),
            week: RwSignal::new(saturday(today).iso()),
            hour: RwSignal::new((0, OPEN)),
            hour_open: RwSignal::new(false),
            all_shown: RwSignal::new(false),
        };
        // The next two whole hours of the working day.
        let from = (minutes(now) / 60 + 1).clamp(8, 18) * 60;
        look.from.set(clock(from));
        look.to.set(clock(from + 120));
        // Two days left of a week are too few to find a time in.
        let all = ranges(today);
        let some = all.iter().find(|(a, b)| b.days_since(*a) >= 2);
        look.between
            .set(some.map(|r| range_value(*r)).unwrap_or_default());
        look
    }
    pub fn clear(&self, today: Day) {
        self.view.set(View::Time);
        self.who.set(String::new());
        self.day.set(today.iso());
        self.person.set(None);
        self.finder.words.set(String::new());
        self.adder.words.set(String::new());
        self.chosen.set(Vec::new());
        self.hour_open.set(false);
    }
    /// Those "Who" names.
    pub fn people(&self, club: &Club) -> Vec<String> {
        self.who.with(|id| {
            if id.is_empty() {
                return club.people.iter().map(|p| p.id.clone()).collect();
            }
            let title = club.titles.iter().find(|t| t.id == *id);
            title.map(|t| t.people.clone()).unwrap_or_default()
        })
    }
    /// The first and the last day a time is looked for in.
    pub fn between_days(&self) -> Option<(Day, Day)> {
        self.between.with(|b| {
            let (a, z) = b.split_once('|')?;
            Some((Day::parse(a)?, Day::parse(z)?))
        })
    }
    fn add(&self, new: Vec<FoundPerson>) {
        self.all_shown.set(false);
        self.chosen.update(|all| {
            for p in new {
                if !all.iter().any(|x| x.id == p.id) {
                    all.push(p);
                }
            }
        });
    }
}

/// What the page shows for each way of asking.
#[derive(Clone, Copy)]
pub struct Answers {
    pub club: Signal<Load<Club>>,
    pub then: Signal<Load<Vec<AtATime>>>,
    pub week: Signal<ScheduleState>,
    pub times: Signal<Load<BusyTimes>>,
}

fn with(lang: Lang, key: &str, args: &[(&'static str, String)]) -> String {
    let mut a = FluentArgs::new();
    for (k, v) in args {
        a.set(*k, v.clone());
    }
    t(lang, key, Some(&a))
}

fn count(lang: Lang, key: &str, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n as i64);
    t(lang, key, Some(&a))
}

/// "Lab, Microcontrollers, Lab 3".
fn class_words(
    lang: Lang,
    kind: Option<Kind>,
    subject: Option<&str>,
    room: Option<&str>,
) -> String {
    let kind = kind.map(|k| kind_word(lang, k));
    let all = joined(lang, &[kind.as_deref(), subject, room]);
    if all.is_empty() {
        return t(lang, "free-in-a-class", None);
    }
    all
}

/// What is in someone's way: the class, or "not available".
fn why(lang: Lang, b: &Busy) -> String {
    match b.state {
        State::Class => class_words(lang, b.kind, b.subject.as_deref(), b.room.as_deref()),
        _ => t(lang, "free-not-available", None),
    }
}

/// "Lina": the first word of a name, unless another of them has the same.
fn short_name<'a>(name: &'a str, all: &[&str]) -> &'a str {
    let first = crate::shared::names::first_name(name);
    let same = all
        .iter()
        .filter(|n| crate::shared::names::first_name(n) == first)
        .count();
    if same > 1 { name } else { first }
}

/// Everyone's name, by their id.
fn names(club: &Club) -> HashMap<String, String> {
    let all = club.people.iter();
    all.map(|p| (p.id.clone(), p.name.clone())).collect()
}

/// The first of a person's titles, as the club orders them.
fn title_of(lang: Lang, club: &Club, person: &str) -> Option<String> {
    let t = club
        .titles
        .iter()
        .find(|t| t.people.iter().any(|p| p == person))?;
    Some(title_name(lang, t.builtin.as_deref(), &t.name))
}

fn who_name(lang: Lang, club: &Club, id: &str) -> String {
    match club.titles.iter().find(|t| t.id == id) {
        Some(t) => title_name(lang, t.builtin.as_deref(), &t.name),
        None => t(lang, "free-everyone", None),
    }
}

fn person_row(id: String, name: String, line: Option<String>) -> impl IntoView {
    view! {
        <div class="fr-person">
            <Avatar name=name.clone() />
            <span class="row-text">
                <span class="t-body" dir="auto"><PersonName id=id name=name /></span>
                {line.map(|l| view! { <span class="t-caption fr-line">{l}</span> })}
            </span>
        </div>
    }
}

/// Those whose timetable nobody added, under what was found: they never count as free.
fn without_timetable(lang: Lang, people: Vec<(String, String)>) -> Option<impl IntoView> {
    (!people.is_empty()).then(|| {
        view! {
            <section class="fr-part">
                <h2 class="t-label">{count(lang, "free-unknown", people.len())}</h2>
                <div>{people.into_iter().map(|(id, n)| person_row(id, n, None)).collect_view()}</div>
            </section>
        }
    })
}

/// Free, In class, Not available, and those whose timetable nobody added.
fn everyone_then(lang: Lang, club: &Club, list: &[AtATime]) -> impl IntoView + use<> {
    let names = names(club);
    let name = |a: &AtATime| names.get(&a.person).cloned().unwrap_or_default();
    let mut list: Vec<_> = list
        .iter()
        .filter(|a| names.contains_key(&a.person))
        .collect();
    list.sort_by_key(|a| name(a).to_lowercase());
    let part = |state: Then, key: &'static str| {
        let its: Vec<_> = list.iter().filter(|a| a.state == state).collect();
        (!its.is_empty()).then(|| {
            let rows = its
                .iter()
                .map(|a| {
                    let line = match state {
                        Then::Class => {
                            let what =
                                class_words(lang, a.kind, a.subject.as_deref(), a.room.as_deref());
                            let until = a
                                .until
                                .clone()
                                .map(|to| with(lang, "free-until", &[("to", to)]));
                            Some(
                                [Some(what), until]
                                    .into_iter()
                                    .flatten()
                                    .collect::<Vec<_>>()
                                    .sentences(),
                            )
                        }
                        Then::Away => None,
                        _ => title_of(lang, club, &a.person),
                    };
                    person_row(a.person.clone(), name(a), line)
                })
                .collect_view();
            view! {
                <section class="fr-part">
                    <h2 class="t-label">{count(lang, key, its.len())}</h2>
                    <div>{rows}</div>
                </section>
            }
        })
    };
    let exams = list.iter().find_map(|a| a.exams.clone()).map(|name| {
        let away = list.iter().filter(|a| a.state == Then::Away).count();
        let key = if away * 2 > list.len() {
            "free-exams-away"
        } else {
            "free-exams"
        };
        note(with(lang, key, &[("name", name)]))
    });
    view! {
        {exams}
        {part(Then::Free, "free-free")}
        {part(Then::Class, "free-in-class")}
        {part(Then::Away, "free-away")}
        {part(Then::Unknown, "free-unknown")}
    }
}

fn note(words: String) -> impl IntoView {
    view! {
        <p class="form-message t-label-regular" role="status">
            <IconView icon=Icon::Alert size=18 />
            <span>{words}</span>
        </p>
    }
}

fn loading(lang: Lang) -> AnyView {
    view! {
        <div class="ct-loading" role="status" aria-label=t(lang, "free-loading", None)>
            {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
        </div>
    }
    .into_any()
}

/// Something, or what stands for it until it is there.
fn waiting<T: Clone>(lang: Lang, got: Load<T>, retry: Callback<()>) -> Result<T, AnyView> {
    match got {
        Load::Ready(v) => Ok(v),
        Load::Loading => Err(loading(lang)),
        Load::Error(code) => Err(not_loaded(lang, "free-error", code, retry)),
    }
}

/// "Tue 15 Dec".
fn dated(lang: Lang, d: Day, today: Day) -> String {
    capital(&said_day(lang, &d.iso(), today.year))
}

/// What they typed, and the people it finds under it.
#[component]
fn Search(
    #[prop(into)] label: Signal<String>,
    finder: Finder,
    /// Rows before the people: the titles that match.
    #[prop(optional, into)]
    before: Signal<Vec<(String, String)>>,
    #[prop(optional)] on_before: Option<Callback<String>>,
    /// The one already picked: the field keeps their name, without a list under it.
    #[prop(optional, into)]
    picked: Signal<Option<String>>,
    on_pick: Callback<FoundPerson>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let there = Memo::new(move |_| {
        picked.with(|p| p.as_ref().is_some_and(|p| finder.words.with(|w| w == p)))
    });
    let row = |name: String, under: Option<String>, go: Callback<()>| {
        view! {
            <button type="button" class="np-found" on:click=move |_| go.run(())>
                <span class="t-body-strong" dir="auto">{name}</span>
                {under.map(|u| view! { <span class="t-caption np-found-user">{u}</span> })}
            </button>
        }
    };
    let found = move || {
        let lang = ui.lang.get();
        if there.get() {
            return None;
        }
        let titles = before.get();
        let people = finder.found.get();
        if titles.is_empty() && people.is_empty() {
            return finder.none.get().then(|| {
                view! { <p class="t-body ct-nobody" role="status">{t(lang, "tg-none", None)}</p> }.into_any()
            });
        }
        let titles = titles
            .into_iter()
            .map(|(id, name)| {
                let go = Callback::new(move |_| {
                    if let Some(run) = on_before {
                        run.run(id.clone());
                    }
                });
                row(name, Some(t(lang, "ct-everyone", None)), go)
            })
            .collect_view();
        let people = people
            .into_iter()
            .map(|p| {
                let under = p.username.as_ref().map(|u| ltr(&format!("@{u}")));
                row(
                    p.name.clone(),
                    under,
                    Callback::new(move |_| on_pick.run(p.clone())),
                )
            })
            .collect_view();
        Some(view! { <div class="np-results">{titles}{people}</div> }.into_any())
    };
    view! {
        <div class="fr-search">
            <TextField label=label value=finder.words autocomplete="off" />
            {found}
        </div>
    }
}

/// The free stretches between what a day holds, from 8:00 to 20:00.
fn day_whole(pieces: &[Piece]) -> Vec<(i32, i32, Option<Piece>)> {
    let mut all = Vec::new();
    let mut at = OPEN;
    let mut its: Vec<_> = pieces.iter().filter(|p| p.state != State::Free).collect();
    its.sort_by_key(|p| minutes(&p.from));
    for p in its {
        let (a, b) = (minutes(&p.from), minutes(&p.to));
        // A quarter of an hour between two classes isn't free time.
        if a - at > 15 {
            all.push((at, a, None));
        }
        all.push((a, b, Some(p.clone())));
        at = at.max(b);
    }
    if CLOSE - at > 15 {
        all.push((at, CLOSE, None));
    }
    all
}

#[component]
pub fn Free(
    look: Look,
    answers: Answers,
    today: Day,
    /// "13:20".
    #[prop(into)]
    now: Signal<String>,
    phone: bool,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// Opens a ticket to those chosen, for a time found.
    on_ticket: Callback<Started>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let club = Memo::new(move |_| match answers.club.get() {
        Load::Ready(c) => c,
        _ => Club::default(),
    });
    let words = move || {
        let one = move |v: View, key: &'static str| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (look.view.get() == v).to_string()
                    on:click=move |_| look.view.set(v)>{tr(key)}</button>
            }
        };
        view! {
            <div class="views fr-views" role="group" aria-label=tr("free-title")>
                {one(View::Time, "free-time")}
                {one(View::Person, "free-person")}
                {one(View::Find, "free-find")}
                {one(View::Week, "free-week")}
            </div>
        }
    };
    let who_options = Signal::derive(move || {
        let lang = ui.lang.get();
        club.with(|c| {
            let every = SelectOption {
                value: String::new(),
                label: t(lang, "free-everyone", None),
            };
            let titles = c.titles.iter().map(|t| SelectOption {
                value: t.id.clone(),
                label: title_name(lang, t.builtin.as_deref(), &t.name),
            });
            std::iter::once(every).chain(titles).collect::<Vec<_>>()
        })
    });
    let who_shown = Signal::derive(move || {
        let lang = ui.lang.get();
        Some(look.who.with(|id| club.with(|c| who_name(lang, c, id))))
    });
    let who = move || {
        view! { <Select label=tr("free-who") options=who_options value=look.who shown=who_shown /> }
    };

    // A time.
    let picking = RwSignal::new(false);
    let focus = RwSignal::new("date");
    let pick = move |on: &'static str| {
        Callback::new(move |_| {
            focus.set(on);
            picking.set(true);
        })
    };
    let set_now = Callback::new(move |_: ()| {
        let at = minutes(&now.get_untracked()).min(23 * 60);
        look.day.set(today.iso());
        look.from.set(clock(at));
        look.to.set(clock((at + 60).min(23 * 60 + 59)));
    });
    let day_shown = Signal::derive(move || {
        let lang = ui.lang.get();
        Day::parse(&look.day.get()).map_or_else(String::new, |d| dated(lang, d, today))
    });
    let time_form = move || {
        view! {
            <div class="fr-day">
                <PickBox label=tr("tt-day") shown=day_shown on_click=pick("date") />
                <Button label=tr("free-now") kind=ButtonKind::Secondary on_click=set_now />
            </div>
            <div class=if phone { "tt-two" } else { "fr-form" }>
                <PickBox label=tr("tt-from") shown=look.from on_click=pick("start") />
                <PickBox label=tr("tt-to") shown=look.to on_click=pick("end") />
            </div>
            {who()}
        }
        .into_any()
    };
    let time_body = move || {
        let lang = ui.lang.get();
        match waiting(lang, answers.then.get(), on_retry) {
            Ok(list) if list.is_empty() => {
                view! { <p class="t-body fr-none">{t(lang, "free-nobody", None)}</p> }.into_any()
            }
            Ok(list) => club.with(|c| everyone_then(lang, c, &list).into_any()),
            Err(wait) => wait,
        }
    };

    // A person.
    let found = Callback::new(move |p: FoundPerson| {
        look.finder.words.set(p.name.clone());
        look.finder.found.set(Vec::new());
        look.person_week.set(saturday(today));
        look.person_day.set(day_of(today).min(5));
        look.person.set(Some(p));
    });
    let step = move |by: i32| {
        Callback::new(move |_: ()| look.person_week.update(|w| *w = w.add_days(by * 7)))
    };
    let person_line = move || {
        let lang = ui.lang.get();
        let week = look.person_week.get();
        let when = with(
            lang,
            "sch-week-of",
            &[("day", said_day(lang, &week.iso(), today.year))],
        );
        let group = match answers.week.get() {
            ScheduleState::Ready(w) => w.level.map(|level| {
                let group = w.group;
                place(lang, &Group { level, group })
            }),
            _ => None,
        };
        group
            .into_iter()
            .chain([when])
            .collect::<Vec<_>>()
            .sentences()
    };
    let person_row_line = move || {
        view! {
            <div class="sch-week-row">
                <p class="sch-week-line t-caption">{person_line}</p>
                <IconButton icon=Icon::ChevronStart label=tr("wh-previous") on_click=step(-1) />
                <IconButton icon=Icon::Chevron label=tr("wh-next-week") on_click=step(1) />
            </div>
        }
    };
    let person_day = move |w: &ScheduleWeek| {
        let lang = ui.lang.get();
        let d = look.person_day.get();
        let its: Vec<_> = w.pieces.iter().filter(|p| p.day == d).cloned().collect();
        let known = w.known || !w.pieces.is_empty();
        if !known {
            return ().into_any();
        }
        let rows = day_whole(&its)
            .into_iter()
            .map(|(a, b, p)| {
                let (name, line) = match p {
                    None => (t(lang, "sch-free", None), String::new()),
                    Some(p) if p.subject.is_some() => {
                        let class = wameedh_supa::timetables::Class {
                            kind: p.kind,
                            room: p.room.clone(),
                            ..Default::default()
                        };
                        (p.subject.unwrap_or_default(), class_line(lang, &class))
                    }
                    Some(p) if p.state == State::Class => (t(lang, "sch-in-class", None), String::new()),
                    Some(_) => (t(lang, "sch-away", None), String::new()),
                };
                view! {
                    <div class="tt-slot">
                        <span class="tt-times t-label-regular"><span>{clock(a)}</span><span>{clock(b)}</span></span>
                        <span class="row-text">
                            <span class="t-body-strong" dir="auto">{name}</span>
                            {(!line.is_empty()).then(|| view! { <span class="tt-line t-caption">{line}</span> })}
                        </span>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="tt-slots">{rows}</div> }.into_any()
    };
    let nothing = TimeForm::new();
    let person_body = move || {
        let Some(p) = look.person.get() else {
            return if phone {
                ().into_any()
            } else {
                view! { <InspectorEmpty icon=Icon::Calendar text=tr("free-pick-person") /> }
                    .into_any()
            };
        };
        let week = move || {
            let lang = ui.lang.get();
            match waiting(lang, answers.week.get(), on_retry) {
                Err(wait) => wait,
                Ok(mut w) => {
                    // What they took out of their week is free, like the rest.
                    w.pieces.retain(|p| p.state != State::Free);
                    let no_group = w.level.is_none() && w.pieces.is_empty();
                    let unknown = no_group.then(|| note(t(lang, "free-no-group", None)));
                    let year = year_note(lang, &w, today.year);
                    let body = if phone {
                        person_day(&w)
                    } else {
                        let first = look.person_week.get_untracked();
                        view! { <Grid week=w first_day=first today=today form=nothing on_open=None on_drag=None another=true /> }.into_any()
                    };
                    view! { {unknown} {year} {body} }.into_any()
                }
            }
        };
        if phone {
            return view! {
                {move || {
                    let name = p.name.clone();
                    // The field says it, until something else is typed there.
                    let said = look.finder.words.with(|w| *w == name);
                    (!said).then(|| view! { <h2 class="t-title" dir="auto">{name}</h2> })
                }}
                {person_row_line()}
                <DayWords value=look.person_day days=(0..6).collect() />
                {week}
            }
            .into_any();
        }
        view! {
            <h2 class="t-title" dir="auto">{p.name}</h2>
            {person_row_line()}
            {week}
        }
        .into_any()
    };

    // A time for some.
    let titles = Signal::derive(move || {
        let lang = ui.lang.get();
        let typed = plain(&look.adder.words.get());
        let typed = typed.trim().to_string();
        if typed.is_empty() {
            return Vec::new();
        }
        club.with(|c| {
            let all = c.titles.iter().map(|t| {
                (
                    t.id.clone(),
                    title_name(lang, t.builtin.as_deref(), &t.name),
                )
            });
            all.filter(|(_, n)| plain(n).contains(&typed))
                .collect::<Vec<_>>()
        })
    });
    let holders = move |id: &str| {
        club.with_untracked(|c| {
            let of = c.titles.iter().find(|t| t.id == id);
            let of = of.map(|t| t.people.clone()).unwrap_or_default();
            c.people
                .iter()
                .filter(|p| of.contains(&p.id))
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let typed_away = move || {
        look.adder.words.set(String::new());
        look.adder.found.set(Vec::new());
    };
    let add_title = Callback::new(move |id: String| {
        look.add(holders(&id));
        typed_away();
    });
    let add_person = Callback::new(move |p: FoundPerson| {
        look.add(vec![p]);
        typed_away();
    });
    let group_titles = Signal::derive(move || {
        club.with(|c| {
            let all = c.titles.iter().map(|t| GroupTitle {
                id: t.id.clone(),
                name: t.name.clone(),
                builtin: t.builtin.clone(),
            });
            all.collect::<Vec<_>>()
        })
    });
    let picked = Callback::new(move |all: Vec<Reader>| {
        look.chosen.set(Vec::new());
        for r in all {
            look.add(match r.everyone {
                true => holders(&r.id),
                false => vec![FoundPerson {
                    id: r.id,
                    name: r.name,
                    username: None,
                    ..Default::default()
                }],
            });
        }
        look.picker.open.set(false);
    });
    let open_picker = Callback::new(move |_: ()| {
        let now = look.chosen.get_untracked().into_iter().map(|p| Reader {
            id: p.id,
            name: p.name,
            ..Reader::default()
        });
        look.picker.start(now.collect());
    });
    let chosen_shown = Signal::derive(move || {
        let lang = ui.lang.get();
        look.chosen.with(|all| match all.len() {
            0 => String::new(),
            1 | 2 => all
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>()
                .join(comma(lang)),
            n => count(lang, "free-people", n),
        })
    });
    let longs = Signal::derive(move || {
        let lang = ui.lang.get();
        [30, 60, 90, 120, 180, 240]
            .map(|m| SelectOption {
                value: m.to_string(),
                label: t(lang, &format!("free-long-{m}"), None),
            })
            .to_vec()
    });
    let betweens = Signal::derive(move || {
        let lang = ui.lang.get();
        let short = |d: Day| said_day(lang, &d.iso(), today.year);
        ranges(today)
            .into_iter()
            .map(|r| SelectOption {
                value: range_value(r),
                label: match r.0 == r.1 {
                    true => capital(&short(r.0)),
                    false => capital(&with(
                        lang,
                        "free-and",
                        &[("from", short(r.0)), ("to", short(r.1))],
                    )),
                },
            })
            .collect::<Vec<_>>()
    });
    let find_form = move || {
        let rows = move || {
            let lang = ui.lang.get();
            look.chosen
                .get()
                .into_iter()
                .map(|p| {
                    let id = p.id.clone();
                    let off = Callback::new(move |_| look.chosen.update(|all| all.retain(|x| x.id != id)));
                    view! {
                        <div class="fr-chosen">
                            <Avatar name=p.name.clone() />
                            <span class="t-body" dir="auto">{p.name.clone()}</span>
                            <IconButton icon=Icon::Close label=with(lang, "free-remove", &[("name", p.name)]) on_click=off />
                        </div>
                    }
                })
                .collect_view()
        };
        let who = if phone {
            view! { <PickBox label=tr("free-add") shown=chosen_shown on_click=open_picker /> }
                .into_any()
        } else {
            view! {
                <Search label=tr("free-add") finder=look.adder before=titles on_before=add_title on_pick=add_person />
                {move || (!look.chosen.with(Vec::is_empty)).then(|| view! { <div class="fr-all">{rows}</div> })}
            }
            .into_any()
        };
        view! {
            {who}
            <div class="fr-form">
                <Select label=tr("free-long") options=longs value=look.long />
                <Select label=tr("free-between") options=betweens value=look.between />
            </div>
        }
        .into_any()
    };
    let find_body = move || {
        let lang = ui.lang.get();
        let chosen = look.chosen.get();
        if chosen.is_empty() {
            return if phone {
                ().into_any()
            } else {
                view! { <InspectorEmpty icon=Icon::People text=tr("free-pick-people") /> }
                    .into_any()
            };
        }
        let times = match waiting(lang, answers.times.get(), on_retry) {
            Ok(t) => t,
            Err(wait) => return wait,
        };
        let Some((first, last)) = look.between_days() else {
            return ().into_any();
        };
        // Whose times nobody knows can't be promised.
        let (unknown, known): (Vec<_>, Vec<_>) =
            chosen.iter().partition(|p| times.unknown.contains(&p.id));
        let unknown = without_timetable(
            lang,
            unknown
                .iter()
                .map(|p| (p.id.clone(), p.name.clone()))
                .collect(),
        );
        let exams = times
            .exams
            .iter()
            .find(|e| e.from <= last.iso() && first.iso() <= e.to)
            .map(|e| note(with(lang, "free-exams", &[("name", e.name.clone())])));
        let n = known.len();
        if n == 0 {
            return unknown.into_any();
        }
        let days: Vec<Day> = (0..=last.days_since(first))
            .map(|i| first.add_days(i))
            .filter(|d| day_of(*d) != 6)
            .collect();
        let long = look.long.get().parse().unwrap_or(60);
        let at = (today, minutes(&now.get()));
        let (all, most) = common(&times, n, &days, at, long);
        let none = all.is_empty();
        let title = match (none, n) {
            (false, 1) => with(lang, "free-one-when", &[("name", known[0].name.clone())]),
            (true, 1) => with(lang, "free-one-none", &[("name", known[0].name.clone())]),
            (false, n) => count(lang, "free-all-when", n),
            (true, n) => count(lang, "free-all-none", n),
        };
        let named: Vec<&str> = known.iter().map(|p| p.name.as_str()).collect();
        let line = |c: &Common| {
            if c.missing.is_empty() {
                return (n > 1).then(|| count(lang, "free-all", n));
            }
            let mut a = FluentArgs::new();
            a.set("k", (n - c.missing.len()) as i64);
            a.set("n", n as i64);
            let some = t(lang, "free-some", Some(&a));
            let reasons = c.missing.iter().take(3).map(|b| {
                let name = known
                    .iter()
                    .find(|p| p.id == b.person)
                    .map_or("", |p| p.name.as_str());
                let name = short_name(name, &named).to_string();
                with(
                    lang,
                    "free-reason",
                    &[("name", name), ("why", why(lang, b))],
                )
            });
            let more = c.missing.len().saturating_sub(3);
            let more = (more > 0).then(|| capital(&count(lang, "free-others", more)));
            Some(
                std::iter::once(some)
                    .chain(reasons)
                    .chain(more)
                    .collect::<Vec<_>>()
                    .sentences(),
            )
        };
        let total = all.len() + most.len();
        // The first of each kind, until all are asked for.
        let few = !look.all_shown.get() && total > 12;
        let (a, b) = if few { (9, 3) } else { (total, total) };
        let rows = all
            .iter()
            .take(a)
            .chain(most.iter().take(b))
            .map(|c| {
                let when = with(
                    lang,
                    "free-when",
                    &[
                        ("day", dated(lang, c.day, today)),
                        ("from", clock(c.from)),
                        ("to", clock(c.to)),
                    ],
                );
                let time = Started {
                    title: String::new(),
                    people: chosen.clone(),
                    said: when.clone(),
                    day: c.day.iso(),
                    from: clock(c.from),
                };
                let ticket = Callback::new(move |_| on_ticket.run(time.clone()));
                view! {
                    <li class="fr-found">
                        <div class="fr-found-said">
                            <span class="t-body-strong">{when}</span>
                            {line(c).map(|l| view! { <span class="t-caption fr-line">{l}</span> })}
                        </div>
                        {if phone {
                            view! { <IconButton icon=Icon::Chevron label=tr("free-ticket") on_click=ticket /> }.into_any()
                        } else {
                            view! { <Button label=tr("free-ticket") kind=ButtonKind::Secondary on_click=ticket /> }.into_any()
                        }}
                    </li>
                }
            })
            .collect_view();
        let closest = (none && !most.is_empty())
            .then(|| view! { <p class="t-body fr-line">{t(lang, "free-closest", None)}</p> });
        view! {
            <h2 class="t-title">{title}</h2>
            {closest}
            {exams}
            <ul class="fr-times">{rows}</ul>
            {few.then(|| view! {
                <Button label=tr("free-show-all") kind=ButtonKind::Secondary
                    on_click=Callback::new(move |_| look.all_shown.set(true)) />
            })}
            {unknown}
        }
        .into_any()
    };

    // The week.
    let weeks = Signal::derive(move || {
        let lang = ui.lang.get();
        (0..5)
            .map(|n| {
                let d = saturday(today).add_days(n * 7);
                SelectOption {
                    value: d.iso(),
                    label: with(
                        lang,
                        "sch-week-of",
                        &[("day", said_day(lang, &d.iso(), today.year))],
                    ),
                }
            })
            .collect::<Vec<_>>()
    });
    let week_form = move || {
        view! {
            {who()}
            <Select label=tr("free-week-field") options=weeks value=look.week />
        }
        .into_any()
    };
    // The people counted: those whose times are known.
    let counted = Memo::new(move |_| {
        let all = club.with(|c| look.people(c));
        match answers.times.get() {
            Load::Ready(t) => all.into_iter().filter(|p| !t.unknown.contains(p)).collect(),
            _ => all,
        }
    });
    let week_body = move || {
        let lang = ui.lang.get();
        let Some(first) = Day::parse(&look.week.get()) else {
            return ().into_any();
        };
        let people = club.with(|c| look.people(c).len());
        let name = look.who.with(|id| club.with(|c| who_name(lang, c, id)));
        let head = [
            with(
                lang,
                "free-who-count",
                &[
                    ("who", name),
                    ("people", count(lang, "free-people", people)),
                ],
            ),
            with(
                lang,
                "sch-week-of",
                &[("day", said_day(lang, &first.iso(), today.year))],
            ),
        ]
        .sentences();
        let head = view! { <p class="t-body fr-line">{head}</p> };
        let times = match waiting(lang, answers.times.get(), on_retry) {
            Ok(t) => t,
            Err(wait) => return view! { {head} {wait} }.into_any(),
        };
        let n = counted.with(Vec::len);
        let exams = times
            .exams
            .first()
            .map(|e| note(with(lang, "free-exams", &[("name", e.name.clone())])));
        let heads = (0..6_u8)
            .map(|d| view! { <th scope="col" class="t-label">{day_name(lang, d)}</th> })
            .collect_view();
        let rows = (OPEN / 60..CLOSE / 60)
            .step_by(2)
            .map(|h| {
                let cells = (0..6_u8)
                    .map(|d| {
                        let date = first.add_days(i32::from(d));
                        let free = n - away_then(&times, date, h * 60, h * 60 + 120).len().min(n);
                        let strength = if n == 0 { 3.0 } else { free as f64 / n as f64 * 36.0 + 3.0 };
                        let said = [
                            with(lang, "free-when", &[("day", dated(lang, date, today)), ("from", clock(h * 60)), ("to", clock(h * 60 + 120))]),
                            count(lang, "free-free", free),
                        ]
                        .sentences();
                        view! {
                            <td><button type="button" class="fr-cell t-caption" aria-label=said
                                style=format!("--fr-n:{strength:.0}%")
                                class:fr-cell-on=move || look.hour_open.get() && look.hour.get() == (d, h * 60)
                                on:click=move |_| { look.hour.set((d, h * 60)); look.hour_open.set(true); }>{free}</button></td>
                        }
                    })
                    .collect_view();
                view! { <tr><th scope="row" class="t-caption">{clock(h * 60)}</th>{cells}</tr> }
            })
            .collect_view();
        let left = people.saturating_sub(n);
        view! {
            {head}
            {exams}
            <table class="fr-heat"><thead><tr><td></td>{heads}</tr></thead><tbody>{rows}</tbody></table>
            <p class="t-caption fr-line">{t(lang, "free-number", None)}</p>
            {(left > 0).then(|| view! { <p class="t-caption fr-line">{count(lang, "free-uncounted", left)}</p> })}
        }
        .into_any()
    };
    let hour_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let (d, m) = look.hour.get();
        let day = Day::parse(&look.week.get()).map_or_else(String::new, |f| {
            dated(lang, f.add_days(i32::from(d)), today)
        });
        with(
            lang,
            "free-when",
            &[("day", day), ("from", clock(m)), ("to", clock(m + 120))],
        )
    });
    let hour_body = move || {
        let lang = ui.lang.get();
        let Load::Ready(times) = answers.times.get() else {
            return ().into_any();
        };
        let (d, m) = look.hour.get();
        let Some(first) = Day::parse(&look.week.get()) else {
            return ().into_any();
        };
        let names = club.with(names);
        let name = |id: &str| names.get(id).cloned().unwrap_or_default();
        let busy = away_then(&times, first.add_days(i32::from(d)), m, m + 120);
        let mut free: Vec<_> = counted
            .get()
            .into_iter()
            .filter(|p| !busy.iter().any(|b| b.person == *p))
            .map(|p| name(&p))
            .collect();
        free.sort_by_key(|n| n.to_lowercase());
        let mut unknown: Vec<_> = club
            .with(|c| look.people(c))
            .iter()
            .filter(|p| times.unknown.contains(p))
            .map(|p| name(p))
            .collect();
        unknown.sort_by_key(|n| n.to_lowercase());
        let of = |s: State| {
            let mut all: Vec<_> = busy
                .iter()
                .filter(|b| b.state == s)
                .map(|b| (name(&b.person), *b))
                .collect();
            all.sort_by_key(|(n, _)| n.to_lowercase());
            all
        };
        let part = |key: &'static str, lines: Vec<String>, n: usize| {
            (n > 0).then(|| {
                let lines = lines.into_iter().map(|l| view! { <p class="t-body">{l}</p> }).collect_view();
                view! { <section class="fr-hour"><h3 class="t-label">{count(lang, key, n)}</h3>{lines}</section> }
            })
        };
        let (class, away) = (of(State::Class), of(State::Away));
        let classes = class
            .iter()
            .map(|(n, b)| [n.clone(), why(lang, b)].sentences())
            .collect();
        let aways = vec![
            away.iter()
                .map(|(n, _)| n.as_str())
                .collect::<Vec<_>>()
                .join(comma(lang)),
        ];
        view! {
            {part("free-free", vec![free.join(comma(lang))], free.len())}
            {part("free-in-class", classes, class.len())}
            {part("free-away", aways, away.len())}
            {part("free-unknown", vec![unknown.join(comma(lang))], unknown.len())}
        }
        .into_any()
    };

    let no_club = move || match answers.club.get() {
        Load::Error(code) => Some(not_loaded(ui.lang.get(), "free-error", code, on_retry)),
        Load::Loading => Some(loading(ui.lang.get())),
        Load::Ready(_) => None,
    };
    let club_there = Memo::new(move |_| answers.club.with(|c| matches!(c, Load::Ready(_))));
    let picked_name =
        Signal::derive(move || look.person.with(|p| p.as_ref().map(|p| p.name.clone())));
    let form = move || {
        match look.view.get() {
        View::Time => time_form(),
        View::Person => {
            view! { <Search label=tr("free-name") finder=look.finder picked=picked_name on_pick=found /> }.into_any()
        }
        View::Find => find_form(),
        View::Week => week_form(),
    }
    };
    let body = move || {
        // One person is read without the club's titles.
        if look.view.get() != View::Person && !club_there.get() {
            return no_club().into_any();
        }
        match look.view.get() {
            View::Time => view! { {time_body} }.into_any(),
            View::Person => view! { {person_body} }.into_any(),
            View::Find => view! { {find_body} }.into_any(),
            View::Week => view! { {week_body} }.into_any(),
        }
    };
    let ready = move || look.view.get() == View::Person || club_there.get();
    let sheets = move || {
        view! {
            <DateTimeSheet open=picking day=look.day starts=look.from ends=look.to
                marked=Signal::stored(Vec::new()) focus=focus />
            <Sheet open=look.hour_open title=hour_title form=true wide=true
                actions=Box::new(move || view! {
                    <Button label=tr("card-close") on_click=Callback::new(move |_| look.hour_open.set(false)) />
                }.into_any())>
                <div class="fr-names">{hour_body}</div>
            </Sheet>
            {phone.then(|| view! {
                <ShareSheet picker=look.picker titles=group_titles on_done=picked heading="free-add" />
            })}
        }
    };
    if phone {
        return view! {
            <div class="ct ct-phone fr">
                <div class="auth-nav give-nav ct-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </div>
                <div class="ct-page fr-page">
                    <h1 class="t-large-title">{tr("free-title")}</h1>
                    {words()}
                    <Show when=ready>{form}</Show>
                    {body}
                </div>
                {sheets()}
            </div>
        }
        .into_any();
    }
    view! {
        <div class="ct fr pc-main">
            <section class="list-pane ct-list fr-list">
                <nav class="auth-nav give-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></nav>
                <h1 class="t-title">{tr("free-title")}</h1>
                {words()}
                <Show when=ready><div class="fr-form">{form}</div></Show>
            </section>
            <Inspector><div class="ct-pane fr-pane">{body}</div></Inspector>
            {sheets()}
        </div>
    }
    .into_any()
}

/// Figma's people and their week (294:43567), in their language.
#[cfg(debug_assertions)]
mod sample {
    use super::*;
    use wameedh_supa::availability::{Exams, Holders};

    pub const PEOPLE: [(&str, &str); 15] = [
        ("Amina Belkacem", "أمينة بلقاسم"),
        ("Rami Ziani", "رامي زياني"),
        ("Sofiane Amrani", "سفيان عمراني"),
        ("Yasmine Kaci", "ياسمين قاسي"),
        ("Meriem Djebbar", "مريم جبار"),
        ("Omar Benali", "عمر بن علي"),
        ("Nour Hamidi", "نور حميدي"),
        ("Lina Saadi", "لينا سعدي"),
        ("Karim Bouzid", "كريم بوزيد"),
        ("Yanis Belhadj", "يانيس بلحاج"),
        ("Hana Mansouri", "هناء منصوري"),
        ("Amir Tounsi", "أمير تونسي"),
        ("Sara Meziane", "سارة مزيان"),
        ("Ilyes Cherif", "إلياس شريف"),
        ("Rania Haddad", "رانيا حداد"),
    ];

    pub fn person(lang: Lang, n: usize) -> FoundPerson {
        let (en, ar) = PEOPLE[n];
        FoundPerson {
            id: n.to_string(),
            name: if lang == Lang::Ar { ar } else { en }.into(),
            username: Some(en.to_lowercase().replace(' ', ".")),
            ..Default::default()
        }
    }

    pub fn club(lang: Lang) -> Club {
        let title = |id: &str, name: &str, its: Vec<usize>| Holders {
            id: id.into(),
            name: name.into(),
            builtin: Some(id.into()),
            people: its.iter().map(usize::to_string).collect(),
        };
        Club {
            titles: vec![
                title("events", "Events department", vec![2]),
                title("external_relations", "External relations", vec![3]),
                title("media_team", "Media team", (0..14).collect()),
            ],
            people: (0..15).map(|n| person(lang, n)).collect(),
        }
    }

    fn subjects(lang: Lang) -> [&'static str; 4] {
        match lang {
            Lang::En => [
                "Microcontrollers",
                "Maths 3",
                "Signals",
                "Digital electronics",
            ],
            Lang::Fr => [
                "Microcontrôleurs",
                "Maths 3",
                "Signaux",
                "Électronique numérique",
            ],
            Lang::Ar => [
                "المتحكمات الدقيقة",
                "رياضيات 3",
                "الإشارات",
                "الإلكترونيك الرقمي",
            ],
        }
    }
    fn room(lang: Lang, lab: bool) -> String {
        match (lang, lab) {
            (Lang::En, true) => "Lab 3",
            (Lang::Fr, true) => "TP 3",
            (Lang::Ar, true) => "المخبر 3",
            (Lang::Ar, false) => "المدرج A",
            (_, false) => "Amphi A",
        }
        .into()
    }

    pub fn then(lang: Lang, state: &str) -> Vec<AtATime> {
        let [micro, maths, signals, _] = subjects(lang);
        let one = |n: usize, state: Then| AtATime {
            person: n.to_string(),
            state,
            ..AtATime::default()
        };
        let class = |n: usize, kind: Kind, subject: &str, room: String, until: &str| AtATime {
            subject: Some(subject.into()),
            kind: Some(kind),
            room: Some(room),
            until: Some(until.into()),
            ..one(n, Then::Class)
        };
        let classes = |all: [usize; 4]| {
            vec![
                class(all[0], Kind::Lab, micro, room(lang, true), "18:30"),
                class(all[1], Kind::Lecture, maths, room(lang, false), "19:00"),
                class(all[2], Kind::Tutorial, signals, "A12".into(), "18:30"),
                class(all[3], Kind::Lecture, maths, room(lang, false), "19:00"),
            ]
        };
        match state {
            "nobody" => {
                let mut all = classes([0, 1, 4, 5]);
                all.extend([6, 7, 8].map(|n| one(n, Then::Away)));
                all
            }
            "exams" => {
                let mut all: Vec<_> = (0..15).map(|n| one(n, Then::Away)).collect();
                all[2].state = Then::Free;
                let name = match lang {
                    Lang::En => "Exams, semester 1",
                    Lang::Fr => "Examens, semestre 1",
                    Lang::Ar => "امتحانات السداسي 1",
                };
                all.iter_mut().for_each(|a| a.exams = Some(name.into()));
                all
            }
            _ => {
                let mut all = classes([4, 5, 8, 9]);
                all.extend([0, 1, 2, 3, 10, 11, 12, 13, 14].map(|n| one(n, Then::Free)));
                all.extend([6, 7].map(|n| one(n, Then::Away)));
                if state == "unknown" {
                    all[12].state = Then::Unknown;
                }
                all
            }
        }
    }

    /// Everyone's week for the map, or the five of Team Volt.
    pub fn times(lang: Lang, state: &str) -> BusyTimes {
        let [_, maths, signals, digital] = subjects(lang);
        let busy =
            |n: usize, day: &str, from: &str, to: &str, what: Option<(Kind, &str, String)>| {
                let state = if what.is_some() {
                    State::Class
                } else {
                    State::Away
                };
                let (kind, subject, room) = match what {
                    Some((k, s, r)) => (Some(k), Some(s.to_string()), Some(r)),
                    None => (None, None, None),
                };
                Busy {
                    person: n.to_string(),
                    day: day.into(),
                    from: from.into(),
                    to: to.into(),
                    state,
                    subject,
                    kind,
                    room,
                }
            };
        let maths = || Some((Kind::Lecture, maths, room(lang, false)));
        let tutorial = || Some((Kind::Tutorial, signals, "A12".to_string()));
        let practical = || Some((Kind::Lab, digital, room(lang, true)));
        let mut all = BusyTimes::default();
        if state.starts_with("week") || state.starts_with("hour") {
            let free = [
                [14, 13, 14, 12, 13, 14],
                [9, 3, 4, 6, 2, 8],
                [11, 5, 7, 4, 6, 10],
                [12, 9, 8, 10, 9, 12],
                [13, 11, 12, 13, 11, 13],
                [14, 12, 13, 13, 12, 14],
            ];
            for (h, row) in free.iter().enumerate() {
                for (d, n) in row.iter().enumerate() {
                    let day = format!("2026-12-{}", 12 + d);
                    let (from, to) = (clock(480 + h as i32 * 120), clock(570 + h as i32 * 120));
                    for k in 0..14 - n {
                        // The last to be busy are away, the others are in class.
                        let what = match k {
                            0 => None,
                            1 => practical(),
                            2 => maths(),
                            _ => tutorial(),
                        };
                        all.busy.push(busy(
                            [7, 4, 5, 6, 8, 9, 10, 11, 12, 13, 0, 1][k],
                            &day,
                            &from,
                            &to,
                            what,
                        ));
                    }
                }
            }
            if matches!(state, "weekunknown" | "hourunknown") {
                all.unknown.push("12".into());
            }
            return all;
        }
        let week = |d: u8| format!("2026-12-{}", 12 + d);
        if state == "findnone" {
            for d in 0..6 {
                all.busy.push(busy(1, &week(d), "08:00", "20:00", None));
                all.busy.push(busy(
                    9,
                    &week(d),
                    if d == 2 { "16:00" } else { "08:00" },
                    "20:00",
                    maths(),
                ));
            }
            all.busy
                .retain(|b| !(b.person == "1" && (b.day.ends_with("14") || b.day.ends_with("17"))));
            all.busy
                .retain(|b| !(b.person == "9" && b.day.ends_with("17")));
            all.busy
                .push(busy(8, &week(2), "08:00", "16:00", practical()));
            all.busy.push(busy(10, &week(5), "08:00", "20:00", None));
            return all;
        }
        all.busy = vec![
            busy(8, &week(3), "08:00", "14:30", maths()),
            busy(1, &week(3), "18:00", "20:00", None),
            busy(9, &week(4), "08:00", "12:50", practical()),
            busy(10, &week(4), "18:00", "20:00", None),
            busy(1, &week(5), "08:00", "14:00", None),
            busy(8, &week(5), "14:00", "20:00", None),
        ];
        if state == "findunknown" {
            all.unknown.push("7".into());
        }
        if state == "findexams" {
            all.exams.push(Exams {
                name: "Exams, semester 1".into(),
                from: "2026-12-12".into(),
                to: "2026-12-20".into(),
            });
        }
        all
    }
}

/// The debug page's states.
#[cfg(debug_assertions)]
#[component]
pub fn FreePreview(#[prop(into)] state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let pc = use_pc().get_untracked();
    let today = Day {
        year: 2026,
        month: 12,
        day: 15,
    };
    let look = Look::new(today, "17:20");
    look.who.set("media_team".into());
    let error = Load::Error("D-503".to_string());
    let week = match state.as_str() {
        "personloading" => ScheduleState::Loading,
        _ => {
            let mut w = crate::screens::schedule::sample(
                lang,
                if state == "personexams" {
                    "exams"
                } else {
                    "full"
                },
            );
            w.edit = false;
            // What someone called a time is only theirs.
            w.pieces.iter_mut().for_each(|p| p.label = None);
            if state == "persononly" {
                w = ScheduleWeek {
                    week: w.week,
                    ..ScheduleWeek::default()
                };
            }
            ScheduleState::Ready(w)
        }
    };
    match state.as_str() {
        s if s.starts_with("person") => {
            look.view.set(View::Person);
            look.person
                .set((s != "personnone").then(|| sample::person(lang, 1)));
            if s != "personnone" {
                look.finder.words.set(sample::person(lang, 1).name);
            }
            look.person_day.set(if s == "personexams" { 1 } else { 3 });
            if s == "personexams" {
                look.person_week.set(today.add_days(32));
            }
            if s == "personsearch" {
                look.finder
                    .words
                    .set(if lang == Lang::Ar { "رام" } else { "Ram" }.into());
                look.finder.found.set(vec![sample::person(lang, 1)]);
                look.person.set(None);
            }
        }
        s if s.starts_with("find") => {
            look.view.set(View::Find);
            look.long.set("90".into());
            if s != "findempty" {
                look.chosen
                    .set([8, 1, 7, 9, 10].map(|n| sample::person(lang, n)).to_vec());
            }
            if s == "findadd" {
                look.adder.words.set(
                    if lang == Lang::Ar {
                        "الإعلام"
                    } else {
                        "Med"
                    }
                    .into(),
                );
            }
            if s == "findpick" {
                look.picker.start(vec![Reader {
                    id: "8".into(),
                    name: sample::person(lang, 8).name,
                    ..Reader::default()
                }]);
            }
        }
        "week" | "weekunknown" => look.view.set(View::Week),
        "hour" | "hourunknown" => {
            look.view.set(View::Week);
            look.hour.set((3, 14 * 60));
            look.hour_open.set(true);
        }
        "exams" => look.day.set("2027-01-19".into()),
        _ => {}
    }
    let then = match state.as_str() {
        "empty" => Vec::new(),
        s => sample::then(lang, s),
    };
    let answers = Answers {
        club: Signal::stored(match state.as_str() {
            "loading" => Load::Loading,
            "error" => error,
            _ => Load::Ready(sample::club(lang)),
        }),
        then: Signal::stored(match state.as_str() {
            "asking" => Load::Loading,
            _ => Load::Ready(then),
        }),
        week: Signal::stored(week),
        times: Signal::stored(Load::Ready(sample::times(lang, &state))),
    };
    let nothing = Callback::new(|_: ()| ());
    let screen = view! {
        <Free look=look answers=answers today=today now=Signal::stored("17:20".to_string()) phone=!pc on_ticket=Callback::new(|_| ())
            on_retry=nothing on_back=nothing />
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
    fn a_time_is_looked_for_from_today_to_thursdays() {
        let says = |s: &str| {
            ranges(d(s))
                .into_iter()
                .map(range_value)
                .collect::<Vec<_>>()
        };
        let all = says("2026-12-15");
        assert_eq!(all[0], "2026-12-15|2026-12-17");
        assert_eq!(all[1], "2026-12-19|2026-12-24");
        assert_eq!(all[4], "2026-12-15|2027-01-07");
        // On a Friday the week is over.
        assert_eq!(says("2026-12-18")[0], "2026-12-19|2026-12-24");
    }

    #[test]
    fn a_day_shows_its_free_time() {
        let piece = |from: &str, to: &str, state| Piece {
            from: from.into(),
            to: to.into(),
            state,
            ..Piece::default()
        };
        let day = [
            piece("09:40", "11:10", State::Class),
            piece("08:00", "09:30", State::Class),
            piece("13:00", "14:00", State::Free),
            piece("19:00", "20:00", State::Away),
        ];
        let said: Vec<_> = day_whole(&day)
            .iter()
            .map(|(a, b, p)| format!("{}-{} {}", clock(*a), clock(*b), p.is_some()))
            .collect();
        assert_eq!(
            said,
            [
                "08:00-09:30 true",
                "09:40-11:10 true",
                "11:10-19:00 false",
                "19:00-20:00 true"
            ]
        );
        assert_eq!(day_whole(&[]).len(), 1);
    }

    #[test]
    fn a_first_name_unless_two_share_it() {
        let all = ["Lina Saadi", "Karim Bouzid", "Lina Amrani"];
        assert_eq!(short_name("Karim Bouzid", &all), "Karim");
        assert_eq!(short_name("Lina Saadi", &all), "Lina Saadi");
    }
}
