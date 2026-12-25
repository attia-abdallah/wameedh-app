//! The door of a workshop (P2.06 Scanner, P2.07 Check in by hand, P2.08 Attendance) and
//! Check-in in Manage. A check-in shows at once from the list this device has, then goes to
//! the server; without a connection it waits here, in order, and goes when there is one.

use super::{Nav, Screen};
use crate::screens::attendance::Attendance;
use crate::screens::check_in::CheckIn;
use crate::screens::door::{Acts, DoorList, Look, Seen, View, Waiting, What, clock, moment};
use crate::screens::scanner::Scanner;
use crate::screens::shell::Tool;
use crate::shared::kept::{keep, kept, shown_or_kept};
use crate::shared::load::Load;
use leptos::prelude::*;
use std::time::Duration;
use wameedh_core::ErrorCode;
use wameedh_supa::door::{Answer, Door, DoorWorkshop, Entry, State};

/// Attendance is read again this often while it shows, and what waits is tried again.
const AGAIN: Duration = Duration::from_secs(20);

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose door is open, and which of its pages.
    pub open: RwSignal<Option<(String, View)>>,
    pub open_for: Callback<Option<(String, View)>>,
    pub screen: Screen,
    /// Check-in in Manage: its list, and the door over it.
    pub section: Screen,
    /// Opened from Check-in's list, not from Workshop management.
    pub from_list: RwSignal<bool>,
}

/// What still waits for the server, written over what it just answered.
fn with_waiting(mut door: Door, waiting: &[Waiting]) -> Door {
    let id = door.id.clone();
    for w in waiting.iter().filter(|w| w.workshop == id) {
        match &w.what {
            What::In(e) => {
                if let Some(a) = door.answer(&w.session, e) {
                    let how = if e.code.is_some() { "scan" } else { "hand" };
                    door.came(&w.session, &a, how, e.reason.clone());
                }
            }
            What::Mark {
                people,
                status,
                reason,
            } => door.put(&w.session, people, status.as_deref(), reason.as_deref(), ""),
        }
    }
    door
}

/// How many of the first ones go together: check-ins to one session, or one marking.
fn first_batch(waiting: &[Waiting]) -> usize {
    let Some(first) = waiting.first() else {
        return 0;
    };
    match first.what {
        What::Mark { .. } => 1,
        What::In(_) => waiting
            .iter()
            .take(500)
            .take_while(|w| w.session == first.session && matches!(w.what, What::In(_)))
            .count(),
    }
}

/// "w-142" or "142" as the card writes it: "W-0142".
fn number(typed: &str) -> String {
    let digits: String = typed.chars().filter(char::is_ascii_digit).collect();
    format!("W-{digits:0>4}")
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let open = RwSignal::new(None::<(String, View)>);
    let from_list = RwSignal::new(false);
    let look = Look::new();
    let list = RwSignal::new(Load::<Vec<DoorWorkshop>>::Loading);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |id: &str| open.with_untracked(|o| o.as_ref().is_some_and(|o| o.0 == id));
    let tick = move || look.now.set(moment(js_sys::Date::now()));
    let iso = || {
        js_sys::Date::new_0()
            .to_iso_string()
            .as_string()
            .unwrap_or_default()
    };
    let queue_key = |me: &str| format!("wameedh.door-waiting.{me}");
    let keep_waiting = move || {
        if let Some(me) = untrack(user) {
            keep(&queue_key(&me), &look.waiting.get_untracked());
        }
    };

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.workshop_door(&s, &workshop).await,
            Err(code) => Err(code),
        };
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) {
            return;
        }
        let key = format!("wameedh.door.{me}.{workshop}");
        // It's what the page shows already, and maybe newer.
        if got.is_err() && matches!(look.state.get_untracked(), Load::Ready(_)) {
            return;
        }
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        look.loaded_at
            .set(kept::<Door>(&key).map(|k| k.1).filter(|_| {
                // Kept for later too: offline it says of when the list is.
                from_device || matches!(shown, Load::Ready(_))
            }));
        tick();
        if let Load::Ready(d) = &shown {
            let has = look.session.with_untracked(|s| {
                s.as_ref()
                    .is_some_and(|s| d.sessions.iter().any(|x| x.id == *s))
            });
            if !has {
                let (day, now) = look.now.get_untracked();
                look.session
                    .set(d.session_now(&day, &now).map(|s| s.id.clone()));
            }
        }
        look.state.set(match shown {
            Load::Ready(d) => Load::Ready(with_waiting(d, &look.waiting.get_untracked())),
            other => other,
        });
    };
    let load = move || {
        if let Some((w, _)) = open.get_untracked() {
            leptos::task::spawn_local(read(w));
        }
    };

    // One sending at a time, in order.
    let sending = StoredValue::new(false);
    let send = move || {
        if sending.get_value() || look.waiting.with_untracked(Vec::is_empty) {
            return;
        }
        sending.set_value(true);
        leptos::task::spawn_local(async move {
            let me = untrack(user);
            loop {
                let all = look.waiting.get_untracked();
                let n = first_batch(&all);
                let Some(first) = all.first().filter(|_| n > 0).cloned() else {
                    look.failed.set(None);
                    break;
                };
                let got = match account.server() {
                    Err(code) => Err(code),
                    Ok((supa, s)) => match &first.what {
                        What::Mark {
                            people,
                            status,
                            reason,
                        } => supa
                            .mark_attendance(
                                &s,
                                &first.session,
                                people,
                                status.as_deref(),
                                reason.as_deref(),
                            )
                            .await
                            .map(|()| Vec::new()),
                        What::In(_) => {
                            let entries: Vec<Entry> = all[..n]
                                .iter()
                                .filter_map(|w| match &w.what {
                                    What::In(e) => Some(e.clone()),
                                    What::Mark { .. } => None,
                                })
                                .collect();
                            supa.check_in(&s, &first.session, &entries).await
                        }
                    },
                };
                // Someone else signed in meanwhile: theirs is another list.
                if untrack(user) != me {
                    break;
                }
                let answers = match got {
                    Ok(a) => a,
                    // The session was deleted meanwhile: there is nowhere to write it.
                    Err(ErrorCode::W404) => Vec::new(),
                    Err(ErrorCode::D503) => {
                        look.failed.set(None);
                        break;
                    }
                    Err(code) => {
                        look.failed.set(Some(code.as_str().to_string()));
                        break;
                    }
                };
                look.waiting.update(|w| {
                    w.drain(..n);
                });
                keep_waiting();
                if !is_open(&first.workshop) {
                    continue;
                }
                for (a, w) in answers.iter().zip(&all) {
                    let What::In(e) = &w.what else { continue };
                    let how = if e.code.is_some() { "scan" } else { "hand" };
                    let not_in = matches!(
                        a.state,
                        State::NotAccepted | State::OtherGroup | State::Unknown
                    );
                    look.state.update(|s| {
                        if let Load::Ready(d) = s {
                            if not_in {
                                // This device's list was older than what the server knows.
                                if let Some(p) = &a.person {
                                    d.put(&w.session, std::slice::from_ref(p), None, None, "");
                                }
                            } else {
                                d.came(&w.session, a, how, e.reason.clone());
                            }
                        }
                    });
                    // What the server says takes the place of what this device thought.
                    look.seen.update(|seen| {
                        if let Some(seen) = seen
                            && seen.entry == *e
                        {
                            if seen.answer.state != State::Already || not_in {
                                let first_time = seen.answer.state == State::In;
                                let mut a = a.clone();
                                // Asked twice on a bad connection: it was in the first time.
                                if first_time && a.state == State::Already && a.at == seen.answer.at
                                {
                                    a.state = State::In;
                                }
                                seen.answer = a;
                            }
                            seen.waits = false;
                        }
                    });
                }
            }
            sending.set_value(false);
        });
    };

    let push = move |w: Waiting| {
        look.waiting.update(|all| all.push(w));
        keep_waiting();
        send();
    };
    // Whom to say it of, when it was by hand.
    let by_hand = move |a: &Answer| {
        look.done.set(match (a.state, &a.name) {
            (State::In | State::Already, Some(n)) => {
                Some((n.clone(), a.at.as_deref().map(clock).unwrap_or_default()))
            }
            _ => None,
        });
    };
    let check = move |mut e: Entry| {
        let (Some((workshop, _)), Some(session)) =
            (open.get_untracked(), look.session.get_untracked())
        else {
            return;
        };
        let Load::Ready(door) = look.state.get_untracked() else {
            return;
        };
        if e.at.is_none() {
            e.at = Some(iso());
        }
        if e.code.is_some() && e.grp.is_none() {
            e.grp = look.grp.get_untracked().flatten();
        }
        look.done.set(None);
        let how = if e.code.is_some() { "scan" } else { "hand" };
        // Let in with no connection and no name: the server finds who it is.
        let blind = e.anyway && door.answer(&session, &e).is_none();
        if let Some(a) = door.answer(&session, &e).or_else(|| {
            (blind && offline.get_untracked()).then(|| Answer {
                state: State::In,
                name: Some(crate::i18n::t(
                    nav.ui.lang.get_untracked(),
                    "dr-member",
                    None,
                )),
                at: e.at.clone(),
                ..Answer::default()
            })
        }) {
            let goes = a.state == State::In || e.moves;
            if goes && offline.get_untracked() {
                // They were let in here: that is so whatever changed on the server meanwhile.
                e.anyway = true;
                e.here = !e.moves;
            }
            look.seen.set(Some(Seen {
                answer: a.clone(),
                entry: e.clone(),
                waits: goes && offline.get_untracked(),
                not_listed: false,
            }));
            if goes {
                look.state.update(|s| {
                    if let Load::Ready(d) = s {
                        d.came(&session, &a, how, e.reason.clone());
                    }
                });
                if how == "hand" {
                    by_hand(&a);
                }
                push(Waiting {
                    workshop,
                    session,
                    what: What::In(e),
                });
            }
            return;
        }
        // Not on this device's list: only the server knows them.
        let member = e.code.as_deref().is_none_or(Door::is_member_code);
        let unsure = move |e: Entry, member: bool| {
            look.seen.set(Some(Seen {
                answer: Answer::default(),
                entry: e,
                waits: false,
                not_listed: member,
            }));
        };
        if !member || offline.get_untracked() {
            unsure(e, member);
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.check_in(&s, &session, std::slice::from_ref(&e)).await,
                Err(code) => Err(code),
            };
            if !is_open(&workshop) {
                return;
            }
            match got {
                Ok(all) => {
                    let Some(a) = all.into_iter().next() else {
                        return;
                    };
                    look.state.update(|s| {
                        if let Load::Ready(d) = s {
                            d.came(&session, &a, how, e.reason.clone());
                        }
                    });
                    if how == "hand" {
                        by_hand(&a);
                    }
                    look.seen.set(Some(Seen {
                        answer: a,
                        entry: e,
                        ..Seen::default()
                    }));
                }
                Err(_) => unsure(e, true),
            }
        });
    };

    let on_number = Callback::new(move |typed: String| {
        // The whole code can be typed too.
        if Door::is_member_code(&typed) {
            check(Entry {
                code: Some(typed.trim().to_string()),
                ..Entry::default()
            });
            return;
        }
        let n = number(&typed);
        let Load::Ready(door) = look.state.get_untracked() else {
            return;
        };
        let grp = look.grp.get_untracked().flatten();
        let entry = move |id: String| Entry {
            person: Some(id),
            grp: grp.clone(),
            ..Entry::default()
        };
        if let Some(p) = door.people.iter().find(|p| p.number.as_ref() == Some(&n)) {
            check(entry(p.id.clone()));
            return;
        }
        let nobody = move |not_listed: bool| {
            look.seen.set(Some(Seen {
                not_listed,
                ..Seen::default()
            }));
        };
        if offline.get_untracked() {
            nobody(true);
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.door_search(&s, &door.id, &n).await,
                Err(code) => Err(code),
            };
            match got.map(|all| all.into_iter().find(|f| f.number.as_ref() == Some(&n))) {
                Ok(Some(f)) => check(entry(f.id)),
                Ok(None) => nobody(false),
                Err(_) => nobody(true),
            }
        });
    });

    let open_for = Callback::new(move |w: Option<(String, View)>| {
        let same = match (&w, open.get_untracked()) {
            (Some((a, _)), Some((b, _))) => *a == b,
            _ => false,
        };
        look.seen.set(None);
        look.done.set(None);
        look.query.set(String::new());
        if !same {
            look.state.set(Load::Loading);
            look.loaded_at.set(None);
            look.session.set(None);
            look.grp.set(None);
        } else if let (Some((_, View::Scan | View::Hand)), Load::Ready(d)) =
            (&w, look.state.get_untracked())
        {
            // Attendance may show an older session; the door is always today's.
            tick();
            let (day, now) = look.now.get_untracked();
            look.session
                .set(d.session_now(&day, &now).map(|s| s.id.clone()));
        }
        open.set(w);
        load();
    });
    let load_list = move || {
        tick();
        account.read(list, async move |supa, s| supa.door_workshops(&s).await);
    };

    // Someone else signed in: their own waiting list, and nothing open.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.as_ref() != Some(&who) {
            look.waiting.set(
                who.as_ref()
                    .and_then(|me| kept::<Vec<Waiting>>(&queue_key(me)))
                    .map(|k| k.0)
                    .unwrap_or_default(),
            );
            look.failed.set(None);
            if was.is_some() {
                open_for.run(None);
                list.set(Load::Loading);
            }
        }
        who
    });
    // A connection again: what waits goes, and the list is read again.
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if user().is_some() && !now {
            send();
            if was == Some(true) {
                load();
            }
        }
        now
    });
    let again = set_interval_with_handle(
        move || {
            if untrack(user).is_none() || offline.get_untracked() {
                return;
            }
            send();
            if open.with_untracked(|o| matches!(o, Some((_, View::Attendance))))
                && look.waiting.with_untracked(Vec::is_empty)
            {
                load();
            }
        },
        AGAIN,
    );
    on_cleanup(move || {
        if let Ok(a) = again {
            a.clear();
        }
    });
    // The list, each time it comes into view.
    Effect::new(move |_| {
        let here = if pc.get() {
            pc_section.get() == "checkin"
        } else {
            phone_tool.get() == Some(Tool::CheckIn)
        };
        if here && user().is_some() && open.with(Option::is_none) {
            load_list();
        }
    });
    // What the list doesn't have is asked of the server, once typing pauses.
    let turn = StoredValue::new(0_u32);
    Effect::new(move |_| {
        let typed = look.query.get();
        turn.update_value(|t| *t += 1);
        let mine = turn.get_value();
        let Some((w, View::Hand)) = open.get_untracked() else {
            return;
        };
        if typed.trim().chars().count() < 2 || offline.get_untracked() {
            look.found.set(Some(Vec::new()));
            return;
        }
        look.found.set(None);
        set_timeout(
            move || {
                if turn.get_value() != mine {
                    return;
                }
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.door_search(&s, &w, &typed).await,
                        Err(code) => Err(code),
                    };
                    if turn.get_value() == mine {
                        look.found.set(Some(got.unwrap_or_default()));
                    }
                });
            },
            Duration::from_millis(300),
        );
    });

    let on_view = Callback::new(move |v: View| {
        if let Some((w, _)) = open.get_untracked() {
            open_for.run(Some((w, v)));
        }
    });
    let acts = Acts {
        on_code: Callback::new(move |code: String| {
            check(Entry {
                code: Some(code),
                ..Entry::default()
            });
        }),
        on_entry: Callback::new(check),
        on_number,
        on_mark: Callback::new(
            move |(people, status, reason): (Vec<String>, Option<String>, Option<String>)| {
                let (Some((workshop, _)), Some(session)) =
                    (open.get_untracked(), look.session.get_untracked())
                else {
                    return;
                };
                look.state.update(|s| {
                    if let Load::Ready(d) = s {
                        d.put(
                            &session,
                            &people,
                            status.as_deref(),
                            reason.as_deref(),
                            &iso(),
                        );
                    }
                });
                push(Waiting {
                    workshop,
                    session,
                    what: What::Mark {
                        people,
                        status,
                        reason,
                    },
                });
            },
        ),
        on_view,
        on_send: Callback::new(move |()| send()),
        on_retry: Callback::new(move |()| {
            look.state.set(Load::Loading);
            load();
        }),
        // From the list to the scanner it came from on a phone, and from the scanner to the
        // list on PC; then out.
        on_back: Callback::new(move |()| match (open.get_untracked(), pc.get_untracked()) {
            (Some((w, View::Hand)), false) => open_for.run(Some((w, View::Scan))),
            (Some((w, View::Scan)), true) => open_for.run(Some((w, View::Hand))),
            _ => open_for.run(None),
        }),
    };
    let view = Memo::new(move |_| open.with(|o| o.as_ref().map(|o| o.1)));
    let screen = Screen::new(move |phone| {
        (move || match view.get() {
            Some(View::Scan) => Some(
                view! { <Scanner look=look acts=acts offline=offline phone=phone /> }.into_any(),
            ),
            Some(View::Hand) => Some(
                view! { <CheckIn look=look acts=acts offline=offline phone=phone /> }.into_any(),
            ),
            Some(View::Attendance) => Some(
                view! { <Attendance look=look acts=acts offline=offline phone=phone /> }.into_any(),
            ),
            None => None,
        })
        .into_any()
    });
    let section = Screen::new(move |phone| {
        let is_door = Memo::new(move |_| open.with(Option::is_some));
        (move || {
            if is_door.get() {
                return screen.run(phone);
            }
            view! {
                <DoorList state=list today=Signal::derive(move || look.now.get().0) phone=phone
                    on_open=Callback::new(move |w: String| {
                        from_list.set(true);
                        open_for.run(Some((w, if phone { View::Scan } else { View::Hand })));
                    })
                    on_retry=Callback::new(move |()| { list.set(Load::Loading); load_list(); })
                    on_back=Some(Callback::new(move |()| phone_tool.set(None))) />
            }
            .into_any()
        })
        .into_any()
    });
    Section {
        open,
        open_for,
        screen,
        section,
        from_list,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::door::{DoorPerson, DoorSession};

    fn entry(session: &str) -> Waiting {
        Waiting {
            workshop: "w".into(),
            session: session.into(),
            what: What::In(Entry {
                person: Some("p".into()),
                at: Some("13:56".into()),
                ..Entry::default()
            }),
        }
    }

    fn mark(status: Option<&str>) -> Waiting {
        Waiting {
            what: What::Mark {
                people: vec!["p".into()],
                status: status.map(Into::into),
                reason: None,
            },
            ..entry("s")
        }
    }

    #[test]
    fn what_waits_goes_in_order_together_when_it_can() {
        assert_eq!(first_batch(&[]), 0);
        assert_eq!(
            first_batch(&[entry("s"), entry("s"), entry("t"), entry("s")]),
            2
        );
        assert_eq!(first_batch(&[entry("s"), mark(None), entry("s")]), 1);
        assert_eq!(first_batch(&[mark(None), mark(None)]), 1);
    }

    #[test]
    fn what_waits_shows_over_what_was_read() {
        let door = Door {
            id: "w".into(),
            sessions: vec![DoorSession {
                id: "s".into(),
                ..DoorSession::default()
            }],
            people: vec![DoorPerson {
                id: "p".into(),
                accepted: true,
                ..DoorPerson::default()
            }],
            ..Door::default()
        };
        let there = with_waiting(door.clone(), &[entry("s")]);
        assert_eq!(there.present("s"), 1);
        let then = with_waiting(door.clone(), &[entry("s"), mark(Some("absent"))]);
        assert_eq!(then.present("s"), 0);
        let other = Waiting {
            workshop: "x".into(),
            ..entry("s")
        };
        assert_eq!(with_waiting(door, &[other]).present("s"), 0);
    }

    #[test]
    fn a_number_is_typed_any_way() {
        for typed in ["142", "w-142", " W-0142 ", "W0142"] {
            assert_eq!(number(typed), "W-0142");
        }
        assert_eq!(number("12345"), "W-12345");
    }
}
