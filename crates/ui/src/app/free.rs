//! Who's free (P7.11), opened from Timetables: the club's titles, who is busy at a time,
//! someone's week, and the busy times a common time and the week's map are reckoned from.

use super::{Nav, finder, tasks};
use crate::screens::free::{Answers, Free, Look, View};
use crate::screens::schedule::ScheduleState;
use crate::shared::kept::time_now;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::availability::{AtATime, BusyTimes, Club};
use wameedh_supa::schedule::ScheduleWeek;

/// What Timetables uses of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// It is shown in place of the timetables.
    pub open: RwSignal<bool>,
    pub screen: Callback<bool, AnyView>,
}

/// How many people one question can be about.
const MOST: usize = 500;

/// What is being asked, so that a late answer to an earlier question is dropped.
#[derive(Clone, PartialEq)]
enum Asked {
    Then(Vec<String>, String, String, String),
    Week(String, Day),
    Times(Vec<String>, Day, Day),
}

pub fn start(nav: Nav, today: Day, tasks: tasks::Section) -> Section {
    let Nav { account, .. } = nav;
    let open = RwSignal::new(false);
    let look = Look::new(today, &time_now());
    let club = RwSignal::new(Load::<Club>::Loading);
    let then = RwSignal::new(Load::<Vec<AtATime>>::Loading);
    let week = RwSignal::new(ScheduleState::Loading);
    let times = RwSignal::new(Load::<BusyTimes>::Loading);
    let now = RwSignal::new(time_now());
    if let Ok(every) = set_interval_with_handle(
        move || now.set(time_now()),
        std::time::Duration::from_secs(20),
    ) {
        on_cleanup(move || every.clear());
    }
    let user = Memo::new(move |_| {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    });
    let here = move || open.get() && user.with(Option::is_some);
    finder::answer(account, look.finder, move || open.get());
    finder::answer(account, look.adder, move || open.get());

    // Goes up to ask again after an error.
    let again = RwSignal::new(0_u32);
    let last = StoredValue::new(None::<Asked>);
    let ask = move |what: Asked| {
        last.set_value(Some(what.clone()));
        leptos::task::spawn_local(async move {
            let who = user.get_untracked();
            // Another question was asked meanwhile, or another account signed in.
            let late = {
                let what = what.clone();
                move || {
                    user.get_untracked() != who || last.with_value(|l| l.as_ref() != Some(&what))
                }
            };
            match what {
                Asked::Then(people, day, from, to) => {
                    let got = async {
                        let (supa, s) = account.server()?;
                        let mut all = Vec::new();
                        for some in people.chunks(MOST) {
                            all.extend(supa.who_is_busy(&s, some, &day, &from, &to).await?);
                        }
                        Ok::<_, ErrorCode>(all)
                    };
                    let got = got.await;
                    if !late() {
                        then.set(got.into());
                    }
                }
                Asked::Week(person, day) => {
                    let got: Result<ScheduleWeek, ErrorCode> = match account.server() {
                        Ok((supa, s)) => supa.schedule_week(&s, &day.iso(), Some(&person)).await,
                        Err(code) => Err(code),
                    };
                    if !late() {
                        week.set(got.into());
                    }
                }
                Asked::Times(people, from, to) => {
                    let got = async {
                        let (supa, s) = account.server()?;
                        let mut all = BusyTimes::default();
                        for some in people.chunks(MOST) {
                            let t = supa.busy_times(&s, some, &from.iso(), &to.iso()).await?;
                            all.busy.extend(t.busy);
                            all.unknown.extend(t.unknown);
                            for e in t.exams {
                                if !all.exams.contains(&e) {
                                    all.exams.push(e);
                                }
                            }
                        }
                        Ok::<_, ErrorCode>(all)
                    };
                    let got = got.await;
                    if !late() {
                        times.set(got.into());
                    }
                }
            }
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user.get();
        if was.is_some_and(|w| w != who) {
            look.clear(today);
            club.set(Load::Loading);
        }
        who
    });
    Effect::new(move |_| {
        again.track();
        if here() {
            if !club.with_untracked(|c| matches!(c, Load::Ready(_))) {
                club.set(Load::Loading);
            }
            account.read(club, async move |supa, s| supa.schedule_people(&s).await);
        }
    });
    let question = Memo::new(move |_| {
        if !here() {
            return None;
        }
        let who = || {
            club.with(|c| match c {
                Load::Ready(c) => Some(look.people(c)),
                _ => None,
            })
        };
        match look.view.get() {
            View::Time => Some(Asked::Then(
                who()?,
                look.day.get(),
                look.from.get(),
                look.to.get(),
            )),
            View::Person => {
                let p = look.person.get()?;
                Some(Asked::Week(p.id, look.person_week.get()))
            }
            View::Find => {
                let (a, b) = look.between_days()?;
                let all: Vec<_> = look
                    .chosen
                    .with(|c| c.iter().map(|p| p.id.clone()).collect());
                (!all.is_empty()).then_some(Asked::Times(all, a, b))
            }
            View::Week => {
                let first = Day::parse(&look.week.get())?;
                Some(Asked::Times(who()?, first, first.add_days(5)))
            }
        }
    });
    Effect::new(move |_| {
        again.track();
        let Some(q) = question.get() else { return };
        // What was shown answered something else.
        match &q {
            Asked::Then(..) => then.set(Load::Loading),
            Asked::Week(..) => week.set(ScheduleState::Loading),
            Asked::Times(..) => times.set(Load::Loading),
        }
        ask(q);
    });
    let answers = Answers {
        club: club.into(),
        then: then.into(),
        week: week.into(),
        times: times.into(),
    };
    let screen = move |phone: bool| {
        view! {
            <Free look=look answers=answers today=today now=now phone=phone on_ticket=tasks.for_a_time
                on_retry=Callback::new(move |_| again.update(|n| *n += 1))
                on_back=Callback::new(move |_| open.set(false)) />
        }
        .into_any()
    };
    Section {
        open,
        screen: Callback::new(screen),
    }
}
