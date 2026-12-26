//! Timetables (P7.09): reading each group's default week and the university year, the
//! device's copy of them, and adding, changing, copying and deleting.

use super::{Nav, Screen, free};
use crate::addresses::Place;
use crate::screens::shell::Tool;
use crate::screens::timetable_sheets::{Acts, Doing, Gone, Saving};
use crate::screens::timetable_table::RowSent;
use crate::screens::timetables::{Look, Timetables, TimetablesState, slug, slugged};
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;
use wameedh_supa::contacts::Reader;
use wameedh_supa::timetables::{Class, Group, Timetables as Book};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The group or the calendar open now, for its address.
    pub place: Signal<Option<Place>>,
    /// Opens what an address says, or closes what is open.
    pub go: Callback<Place>,
    pub screen: Screen,
}

pub fn start(nav: Nav, today: Day, free: free::Section) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let state = RwSignal::new(TimetablesState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new(today);
    let doing = Doing::new();
    // An address's group, until the timetables are read.
    let coming = RwSignal::new(None::<String>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };

    super::finder::answer(account, doing.editors.picker.finder, move || {
        doing.editors.picker.open.get()
    });

    // The last asked is the one shown: rows are saved one after the other.
    let asked = StoredValue::new(0_u32);
    let read = move || async move {
        let Some(id) = untrack(user) else {
            return false;
        };
        let turn = asked.with_value(|n| n + 1);
        asked.set_value(turn);
        // What is shown stays while a newer copy is read.
        if !state.with_untracked(|b| matches!(b, TimetablesState::Ready(_))) {
            state.set(TimetablesState::Loading);
        }
        let got = match account.server() {
            Ok((supa, s)) => supa.timetables(&s).await,
            Err(code) => Err(code),
        };
        // Another account signed in meanwhile, or it was asked again.
        if untrack(user).as_ref() != Some(&id) || asked.get_value() != turn {
            return true;
        }
        let key = format!("wameedh.timetables.{id}");
        let from_device = got.is_err();
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Book>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
        !from_device
    };
    let load = move || {
        leptos::task::spawn_local(async move {
            read().await;
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            state.set(TimetablesState::Loading);
            look.clear(today);
            doing.clear();
        }
        let open = pc_section.get() == "timetables" || phone_tool.get() == Some(Tool::Timetables);
        if open && who.is_some() {
            load();
        }
        who
    });
    Effect::new(move |_| {
        if let Some(at) = coming.get()
            && state.with(|b| matches!(b, TimetablesState::Ready(_)))
        {
            coming.set(None);
            state.with_untracked(|b| {
                let TimetablesState::Ready(b) = b else { return };
                let level = b.groups.iter().find(|g| slugged(&g.of.level) == at);
                if let Some(g) = b.groups.iter().find(|g| slug(&g.of) == at) {
                    look.pick(g);
                } else if let Some(g) = level {
                    look.open(&g.of.level);
                }
            });
        }
    });
    // Given one group's timetable and no other: it is what they came for.
    let greeted = StoredValue::new(None::<String>);
    Effect::new(move |_| {
        let me = user();
        let only = state.with(|b| match b {
            TimetablesState::Ready(b) if b.limited && b.groups.len() == 1 => {
                b.groups.first().cloned()
            }
            _ => None,
        });
        if let Some(g) = only
            && greeted.get_value() != me
        {
            greeted.set_value(me);
            if coming.with_untracked(Option::is_none) {
                look.pick(&g);
            }
        }
    });
    let place = Signal::derive(move || {
        if free.open.get() {
            return Some(Place::WhoIsFree);
        }
        if let Some(s) = coming.get() {
            return Some(Place::Timetable(s));
        }
        if look.calendar.get() {
            return Some(Place::YearCalendar);
        }
        let of = look
            .picked
            .with(|p| p.as_ref().map(slug))
            .or_else(|| look.level.with(|l| l.as_deref().map(slugged)));
        of.map(Place::Timetable)
    });
    let go = Callback::new(move |to: Place| {
        // Already there: the day and the list stay as they are.
        if place.get_untracked().as_ref() == Some(&to) {
            return;
        }
        free.open.set(to == Place::WhoIsFree);
        look.calendar.set(to == Place::YearCalendar);
        look.picked.set(None);
        look.level.set(None);
        coming.set(match to {
            Place::Timetable(s) => Some(s),
            _ => None,
        });
    });

    // Changes what is shown, until it is read again.
    let change = move |f: &dyn Fn(&mut Book)| {
        state.update(|b| {
            if let TimetablesState::Ready(b) = b {
                f(b);
            }
        })
    };
    let say = |code: ErrorCode| code.as_str().to_string();
    let who_failed = doing.who_failed;

    let remove = move |what: Gone| async move {
        let (supa, s): (Supa, Session) = account.server()?;
        let got = match &what {
            Gone::Class(c, _) => supa.delete_class(&s, &c.id).await,
            Gone::Period(p) => supa.delete_period(&s, &p.id).await,
            Gone::Week(of) => supa.copy_timetable(&s, None, of).await,
        };
        match got {
            // Already gone is what was wanted.
            Ok(()) | Err(ErrorCode::W404) => {
                change(&|b| {
                    *b = crate::screens::timetables::without(b, std::slice::from_ref(&what))
                });
                doing.undo(&what);
                Ok(())
            }
            Err(code) => Err(code),
        }
    };
    // It leaves the page at once; it is deleted when the time to undo is over.
    let on_gone = Callback::new(move |what: Gone| {
        doing.delete_failed.set(None);
        doing.gone.update(|g| g.push(what.clone()));
        let still = what.clone();
        after_undo(
            move || doing.gone.with_untracked(|g| g.contains(&still)),
            move || {
                leptos::task::spawn_local(async move {
                    let who = untrack(user);
                    let got = remove(what.clone()).await;
                    if untrack(user) != who {
                        return;
                    }
                    if let Err(code) = got {
                        doing.undo(&what);
                        doing.delete_failed.set(Some(say(code)));
                    }
                    load();
                });
            },
        );
    });
    // A week that was just deleted goes first, or it would take what is added to it now.
    let settle = move |of: Group| async move {
        let week = Gone::Week(of);
        if doing.gone.with_untracked(|g| g.contains(&week)) {
            remove(week).await?;
        }
        Ok::<(), ErrorCode>(())
    };
    let save_class = move |of: Group, c: Class| async move {
        settle(of.clone()).await?;
        let (supa, s) = account.server()?;
        let id = supa.save_class(&s, &of, &c).await?;
        let c = Class { id, ..c };
        if !read().await {
            let c = c.clone();
            change(&|b| {
                if let Some(w) = b.groups.iter_mut().find(|w| w.of == of) {
                    w.sessions.retain(|x| x.id != c.id);
                    w.sessions.push(c.clone());
                    w.sessions
                        .sort_by(|a, b| (a.day, &a.from).cmp(&(b.day, &b.from)));
                    w.changed = Some(today.iso());
                }
            });
        }
        Ok::<Class, ErrorCode>(c)
    };
    let begin = move |s: Saving| {
        let free = !s.going.get_untracked();
        if free {
            s.going.set(true);
            s.failed.set(None);
            doing.delete_failed.set(None);
        }
        free
    };
    let on_class = Callback::new(move |_: ()| {
        let form = doing.class;
        if !begin(form.saving) {
            return;
        }
        let (of, c) = (form.of.get_untracked(), form.written());
        leptos::task::spawn_local(async move {
            let got = save_class(of, c).await;
            if let Ok(c) = &got {
                // A phone goes to its day.
                look.day.set(c.day);
            }
            form.saving.done(got.err().map(say));
        });
    });
    let on_row = Callback::new(move |(of, key, c): RowSent| {
        doing.delete_failed.set(None);
        leptos::task::spawn_local(async move {
            match save_class(of, c).await {
                Ok(c) => doing.table.saved(key, &c),
                Err(code) => doing.table.not_saved(key, say(code)),
            }
        });
    });
    let on_period = Callback::new(move |_: ()| {
        let form = doing.period;
        if !begin(form.saving) {
            return;
        }
        let p = form.written();
        leptos::task::spawn_local(async move {
            let sent = async {
                let (supa, s) = account.server()?;
                let id = supa.save_period(&s, &p).await?;
                if !read().await {
                    let p = wameedh_supa::timetables::Period { id, ..p.clone() };
                    change(&|b| {
                        b.periods.retain(|x| x.id != p.id);
                        b.periods.push(p.clone());
                        b.periods.sort_by(|a, b| a.from.cmp(&b.from));
                    });
                }
                Ok::<(), ErrorCode>(())
            };
            let got = sent.await;
            if got.is_ok()
                && let Some(d) = Day::parse(&p.from)
            {
                look.year
                    .set(crate::screens::timetables::year_of(d).to_string());
            }
            form.saving.done(got.err().map(say));
        });
    });
    let on_copy = Callback::new(move |(from, to): (Group, Group)| {
        if !begin(doing.copy) {
            return;
        }
        leptos::task::spawn_local(async move {
            let sent = async {
                let (supa, s) = account.server()?;
                settle(to.clone()).await?;
                supa.copy_timetable(&s, Some(&from), &to).await?;
                if !read().await {
                    change(&|b| {
                        let its = b.groups.iter().find(|w| w.of == from);
                        let its = its.map(|w| w.sessions.clone()).unwrap_or_default();
                        if let Some(w) = b.groups.iter_mut().find(|w| w.of == to) {
                            w.sessions = its;
                            w.changed = Some(today.iso());
                        }
                    });
                }
                Ok::<(), ErrorCode>(())
            };
            doing.copy.done(sent.await.err().map(say));
        });
    });
    let on_count = Callback::new(move |odd: bool| {
        if !begin(doing.count) {
            return;
        }
        leptos::task::spawn_local(async move {
            let sent = async {
                let (supa, s) = account.server()?;
                supa.set_week_odd(&s, odd).await?;
                read().await;
                Ok::<(), ErrorCode>(())
            };
            doing.count.done(sent.await.err().map(say));
        });
    });
    let on_groups = Callback::new(move |_: ()| {
        let form = doing.groups;
        if !begin(form.saving) {
            return;
        }
        let (level, groups, sure) = form.written();
        leptos::task::spawn_local(async move {
            let sent = async {
                let (supa, s) = account.server()?;
                supa.save_groups(&s, &level, &groups, &sure).await?;
                read().await;
                Ok::<(), ErrorCode>(())
            };
            form.saving.done(sent.await.err().map(say));
        });
    });
    let on_who = Callback::new(move |of: Group| {
        doing.delete_failed.set(None);
        who_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.timetable_editors(&s, &of).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(all) => doing.editors.start(&of, all),
                Err(code) => who_failed.set(Some(say(code))),
            }
        });
    });
    let on_editors = Callback::new(move |picked: Vec<Reader>| {
        let picker = doing.editors.picker;
        if picker.saving.get_untracked() {
            return;
        }
        picker.saving.set(true);
        picker.failed.set(None);
        let of = doing.editors.of.get_untracked();
        let ids: Vec<_> = picked.into_iter().map(|r| r.id).collect();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.set_timetable_editors(&s, &of, &ids).await,
                Err(code) => Err(code),
            };
            picker.saving.set(false);
            match got {
                Ok(()) => picker.open.set(false),
                Err(code) => picker.failed.set(Some(say(code))),
            }
        });
    });
    let acts = Acts {
        on_groups,
        on_who,
        on_editors,
        on_class,
        on_period,
        on_copy,
        on_count,
        on_gone,
        on_row,
    };
    let timetables = move |phone: bool| {
        view! {
            <Timetables state=state look=look today=today phone=phone offline=offline
                loaded_at=loaded_at doing=doing acts=acts
                on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| phone_tool.set(None))
                on_free=Callback::new(move |_| free.open.set(true)) />
        }
    };
    // It follows which of the two is shown.
    let screen = move |phone: bool| {
        view! {
            {move || match free.open.get() {
                true => free.screen.run(phone),
                false => timetables(phone).into_any(),
            }}
        }
        .into_any()
    };
    Section {
        place,
        go,
        screen: Callback::new(screen),
    }
}
