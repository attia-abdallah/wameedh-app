//! My schedule (P7.10): reading one's own weeks, the device's copy of this one, and writing,
//! changing and removing the times of one's own.

use super::{Nav, Route, Screen};
use crate::screens::own_subjects::{SubjectActs, SubjectsForm, Took};
use crate::screens::schedule::{Acts, Look, Schedule, ScheduleState, TimeForm, saturday};
use crate::shared::kept::{kept, shown_or_kept, time_now};
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use std::collections::BTreeMap;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::schedule::{OutSubject, OwnTime, ScheduleWeek, Subject};
use wameedh_supa::timetables::Group;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: Callback<()>,
    /// Goes up each time the page asks for the reader's group: the profile opens.
    pub asks_group: RwSignal<u32>,
    pub screen: Screen,
}

pub fn start(nav: Nav, today: Day) -> Section {
    let Nav {
        account,
        offline,
        route,
        to_tabs,
        ..
    } = nav;
    let state = RwSignal::new(ScheduleState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new(today);
    let form = TimeForm::new();
    // What was just removed, and the date it was on.
    let gone = RwSignal::new(None::<(OwnTime, Day)>);
    let remove_failed = RwSignal::new(None::<String>);
    let subjects = SubjectsForm::new();
    // The subject that just left the week.
    let took = RwSignal::new(None::<Took>);
    let asks_group = RwSignal::new(0_u32);
    // The weeks already read show at once, and are read again.
    let weeks = StoredValue::new(BTreeMap::<String, ScheduleWeek>::new());
    let now = RwSignal::new(time_now());
    if let Ok(every) = set_interval_with_handle(
        move || now.set(time_now()),
        std::time::Duration::from_secs(20),
    ) {
        on_cleanup(move || every.clear());
    }
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };

    // The last asked is the one shown.
    let asked = StoredValue::new(0_u32);
    let read = move || async move {
        let Some(id) = untrack(user) else { return };
        let turn = asked.with_value(|n| n + 1);
        asked.set_value(turn);
        let week = look.week.get_untracked();
        let iso = week.iso();
        let had = weeks.with_value(|w| w.get(&iso).cloned());
        let showing =
            state.with_untracked(|s| matches!(s, ScheduleState::Ready(w) if w.week == iso));
        match had {
            Some(w) => state.set(ScheduleState::Ready(w)),
            None if !showing => state.set(ScheduleState::Loading),
            None => {}
        }
        let got = match account.server() {
            Ok((supa, s)) => supa.schedule_week(&s, &iso, None).await,
            Err(code) => Err(code),
        };
        // Another account signed in meanwhile, or another week was asked for.
        if untrack(user).as_ref() != Some(&id) || asked.get_value() != turn {
            return;
        }
        if let Ok(w) = &got {
            weeks.update_value(|all| {
                all.insert(iso.clone(), w.clone());
            });
        }
        let key = format!("wameedh.schedule.{id}");
        let failed = got.is_err();
        // The device keeps this week only: it is the one looked at without a connection.
        let shown: ScheduleState = if week == saturday(today) {
            let shown = shown_or_kept(got, &key);
            match &shown {
                // Kept in another week.
                ScheduleState::Ready(w) if w.week != iso => Err(ErrorCode::D503).into(),
                _ => shown,
            }
        } else {
            got.into()
        };
        let still = weeks.with_value(|w| w.contains_key(&iso));
        if failed && still && matches!(shown, ScheduleState::Error(_)) {
            return;
        }
        loaded_at.set(
            failed
                .then(|| kept::<ScheduleWeek>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
    };
    let load = move || {
        leptos::task::spawn_local(read());
    };
    Effect::new(move |was: Option<(Option<String>, bool)>| {
        let who = user();
        let here = route.with(|r| *r == Route::MySchedule);
        look.week.track();
        if was.as_ref().is_some_and(|w| w.0 != who) {
            state.set(ScheduleState::Loading);
            weeks.set_value(BTreeMap::new());
            form.saving.done(None);
            gone.set(None);
            took.set(None);
            subjects.clear();
            remove_failed.set(None);
        }
        if here && who.is_some() {
            load();
        }
        (who, here)
    });
    let open = Callback::new(move |_: ()| {
        look.today(today);
        look.grid.set(false);
        remove_failed.set(None);
        route.set(Route::MySchedule);
    });
    let say = |code: ErrorCode| code.as_str().to_string();
    // What is on every week shows in all of them.
    let forget = move || weeks.set_value(BTreeMap::new());

    let write = move |day: Day, o: OwnTime| async move {
        let (supa, s) = account.server()?;
        supa.save_own_time(&s, &day.iso(), &o).await?;
        forget();
        read().await;
        Ok::<(), ErrorCode>(())
    };
    let on_save = Callback::new(move |_: ()| {
        if form.saving.going.get_untracked() {
            return;
        }
        form.saving.going.set(true);
        form.saving.failed.set(None);
        remove_failed.set(None);
        gone.set(None);
        let o = form.written();
        let day = look.week.get_untracked().add_days(i32::from(o.day));
        leptos::task::spawn_local(async move {
            let got = write(day, o.clone()).await;
            if got.is_ok() {
                // A phone goes to its day.
                look.day.set(o.day);
            }
            form.saving.done(got.err().map(say));
        });
    });
    // It goes at once, so the class under it shows again; Undo writes it back.
    let on_remove = Callback::new(move |o: OwnTime| {
        remove_failed.set(None);
        gone.set(None);
        let day = look.week.get_untracked().add_days(i32::from(o.day));
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_own_time(&s, &o.id).await,
                Err(code) => Err(code),
            };
            match got {
                // Already gone is what was wanted.
                Ok(()) | Err(ErrorCode::W404) => {
                    forget();
                    read().await;
                    let this = (o, day);
                    gone.set(Some(this.clone()));
                    after_undo(
                        move || gone.with_untracked(|g| g.as_ref() == Some(&this)),
                        move || gone.set(None),
                    );
                }
                Err(code) => remove_failed.set(Some(say(code))),
            }
        });
    });
    let on_undo = Callback::new(move |_: ()| {
        let Some((o, day)) = gone.get_untracked() else {
            return;
        };
        gone.set(None);
        let back = OwnTime {
            id: String::new(),
            ..o
        };
        leptos::task::spawn_local(async move {
            if let Err(code) = write(day, back).await {
                remove_failed.set(Some(say(code)));
            }
        });
    });
    let on_open = Callback::new(move |_: ()| {
        subjects.start();
        // What was read stays; a timetable may have changed since.
        if !subjects
            .groups
            .with_untracked(|g| matches!(g, Load::Ready(_)))
        {
            subjects.groups.set(Load::Loading);
        }
        leptos::task::spawn_local(async move {
            let who = untrack(user);
            let got = match account.server() {
                Ok((supa, s)) => supa.group_subjects(&s).await,
                Err(code) => Err(code),
            };
            if untrack(user) == who {
                subjects.groups.set(got.into());
            }
        });
    });
    let on_add = Callback::new(move |_: ()| {
        let form = subjects.saving;
        if form.going.get_untracked() {
            return;
        }
        form.going.set(true);
        form.failed.set(None);
        let (of, picked) = subjects.written();
        leptos::task::spawn_local(async move {
            let sent = async {
                let (supa, s) = account.server()?;
                supa.add_subjects(&s, &of, &picked).await?;
                forget();
                read().await;
                Ok::<(), ErrorCode>(())
            };
            form.done(sent.await.err().map(say));
        });
    });
    // Out of the week, or back into it: `Took::Out` without an id is one of their group's.
    let leave = move |what: Took| async move {
        let (supa, s) = account.server()?;
        let now = match what {
            Took::Out(o) => Took::Out(OutSubject {
                id: supa.take_out_subject(&s, &o.subject).await?,
                ..o
            }),
            Took::Added(a) => {
                // Already gone is what was wanted.
                match supa.undo_own_subject(&s, &a.id).await {
                    Ok(()) | Err(ErrorCode::W404) => Took::Added(a),
                    Err(code) => return Err(code),
                }
            }
        };
        forget();
        read().await;
        Ok::<Took, ErrorCode>(now)
    };
    let come_back = move |what: Took| async move {
        let (supa, s) = account.server()?;
        let got = match what {
            Took::Out(o) => supa.undo_own_subject(&s, &o.id).await,
            Took::Added(a) => {
                let of = Group {
                    level: a.level,
                    group: a.group,
                };
                let one = Subject {
                    subject: a.subject,
                    kind: a.kind,
                };
                supa.add_subjects(&s, &of, &[one]).await
            }
        };
        match got {
            Ok(()) | Err(ErrorCode::W404) => {}
            Err(code) => return Err(code),
        }
        forget();
        read().await;
        Ok::<(), ErrorCode>(())
    };
    let on_take = Callback::new(move |what: Took| {
        remove_failed.set(None);
        gone.set(None);
        took.set(None);
        leptos::task::spawn_local(async move {
            match leave(what).await {
                Ok(now) => {
                    took.set(Some(now.clone()));
                    after_undo(
                        move || took.with_untracked(|t| t.as_ref() == Some(&now)),
                        move || took.set(None),
                    );
                }
                Err(code) => remove_failed.set(Some(say(code))),
            }
        });
    });
    let on_back_in = Callback::new(move |what: Took| {
        took.set(None);
        leptos::task::spawn_local(async move {
            if let Err(code) = come_back(what).await {
                remove_failed.set(Some(say(code)));
            }
        });
    });
    // From the list of what they changed.
    let on_undo_one = Callback::new(move |what: Took| {
        if subjects.going.with_untracked(Option::is_some) {
            return;
        }
        let id = match &what {
            Took::Out(o) => o.id.clone(),
            Took::Added(a) => a.id.clone(),
        };
        subjects.going.set(Some(id));
        subjects.failed.set(None);
        took.set(None);
        leptos::task::spawn_local(async move {
            let got = match what {
                Took::Out(_) => come_back(what).await,
                Took::Added(_) => leave(what).await.map(|_| ()),
            };
            subjects.going.set(None);
            subjects.failed.set(got.err().map(say));
        });
    });
    let subject_acts = SubjectActs {
        on_open,
        on_add,
        on_take,
        on_undo: on_undo_one,
        on_back: on_back_in,
    };
    let acts = Acts {
        on_save,
        on_remove,
        on_undo,
        on_group: Callback::new(move |_| asks_group.update(|n| *n += 1)),
    };
    let screen = move |phone: bool| {
        view! {
            <Schedule state=state look=look today=today now=now phone=phone offline=offline loaded_at=loaded_at
                form=form acts=acts subjects=subjects subject_acts=subject_acts took=took
                gone=Signal::derive(move || gone.get().map(|g| g.0)) remove_failed=remove_failed
                on_retry=Callback::new(move |_| load()) on_back=to_tabs />
        }
        .into_any()
    };
    Section {
        open,
        asks_group,
        screen: Callback::new(screen),
    }
}
