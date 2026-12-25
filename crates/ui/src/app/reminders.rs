//! Reminders of a workshop (P2.10), and the answer of whoever is reminded (P2.11). An answer
//! given without a connection waits on the device and goes when there is one.

use super::{Nav, Screen};
use crate::screens::reminders::{ReminderSheet, RemindersPage, RemindersState};
use crate::shared::kept::{keep, kept, shown_or_kept};
use crate::shared::load::Load;
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wameedh_core::ErrorCode;
use wameedh_supa::reminders::{MyReminder, Reminders};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose reminders are open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
    /// Opens the sheet of a session's reminder.
    pub answer: Callback<String>,
    /// The same, already answered from a notification's button (P2.15).
    pub answer_now: Callback<(String, bool)>,
    pub sheet: Screen,
}

/// An answer that waits for a connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Waiting {
    session: String,
    coming: bool,
    note: Option<String>,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };

    // P2.10
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(RemindersState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let sending = RwSignal::new(false);
    let sent = RwSignal::new(None::<u32>);
    let failed = RwSignal::new(None::<(&'static str, String)>);
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));
    let load = move || {
        let Some(w) = open.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let Some(me) = untrack(user) else { return };
            let got = match account.server() {
                Ok((supa, s)) => supa.workshop_reminders(&s, &w).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&me) || !is_open(&w) {
                return;
            }
            let key = format!("wameedh.reminders.{me}.{w}");
            let from_device = got == Err(ErrorCode::D503);
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<Reminders>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    let open_for = Callback::new(move |w: Option<String>| {
        state.set(Load::Loading);
        loaded_at.set(None);
        sending.set(false);
        sent.set(None);
        failed.set(None);
        open.set(w);
        load();
    });
    let set = move |to: (bool, bool)| {
        state.update(|s| {
            if let Load::Ready(r) = s {
                (r.day, r.hour) = to;
            }
        });
    };
    let on_change = Callback::new(move |to: (bool, bool)| {
        let (Some(w), Load::Ready(was)) = (open.get_untracked(), state.get_untracked()) else {
            return;
        };
        sent.set(None);
        failed.set(None);
        set(to);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.set_reminders(&s, &w, to.0, to.1).await,
                Err(code) => Err(code),
            };
            if let (Err(code), true) = (got, is_open(&w)) {
                set((was.day, was.hour));
                failed.set(Some(("rm-not-changed", code.as_str().into())));
            }
        });
    });
    let on_now = Callback::new(move |()| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if sending.get_untracked() {
            return;
        }
        sending.set(true);
        sent.set(None);
        failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.remind_now(&s, &w).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            sending.set(false);
            match got {
                Ok(n) => sent.set(Some(n)),
                Err(code) => failed.set(Some(("rm-not-sent", code.as_str().into()))),
            }
        });
    });
    let screen = Screen::new(move |phone| {
        view! {
            <RemindersPage state=state on_change=on_change on_now=on_now sending=sending sent=sent
                failed=failed offline=offline loaded_at=loaded_at phone=phone
                on_retry=Callback::new(move |()| { state.set(Load::Loading); load(); })
                on_back=Callback::new(move |()| open_for.run(None)) />
        }
        .into_any()
    });

    // P2.11
    let about = RwSignal::new(String::new());
    let shown = RwSignal::new(false);
    let mine = RwSignal::new(Load::<MyReminder>::Loading);
    let note = RwSignal::new(String::new());
    let answering = RwSignal::new(false);
    let not_saved = RwSignal::new(None::<String>);
    let waiting = RwSignal::new(Vec::<Waiting>::new());
    let waiting_key = |me: &str| format!("wameedh.answers-waiting.{me}");
    let keep_waiting = move || {
        if let Some(me) = untrack(user) {
            keep(&waiting_key(&me), &waiting.get_untracked());
        }
    };
    let read_mine = move || {
        let session = about.get_untracked();
        leptos::task::spawn_local(async move {
            let Some(me) = untrack(user) else { return };
            let got = match account.server() {
                Ok((supa, s)) => supa.my_reminder(&s, &session).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&me) || about.get_untracked() != session {
                return;
            }
            let mut got = shown_or_kept(got, &format!("wameedh.reminder.{me}.{session}"));
            if let Load::Ready(r) = &mut got {
                // What waits on this device is newer than what the server knows.
                if let Some(w) =
                    waiting.with_untracked(|all| all.iter().find(|w| w.session == session).cloned())
                {
                    r.coming = Some(w.coming);
                    r.note = w.note;
                }
                note.set(r.note.clone().unwrap_or_default());
            }
            mine.set(got);
        });
    };
    let answer = Callback::new(move |session: String| {
        about.set(session);
        mine.set(Load::Loading);
        note.set(String::new());
        not_saved.set(None);
        answering.set(false);
        shown.set(true);
        read_mine();
    });
    let answered = move |coming: bool, words: Option<String>| {
        mine.update(|m| {
            if let Load::Ready(r) = m {
                r.coming = Some(coming);
                r.note = words;
            }
        });
    };
    let on_answer = Callback::new(move |coming: bool| {
        if answering.get_untracked() {
            return;
        }
        let session = about.get_untracked();
        let words = note.with_untracked(|n| {
            let n = n.trim();
            (!n.is_empty()).then(|| n.to_string())
        });
        answering.set(true);
        not_saved.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.answer_reminder(&s, &session, coming, words.as_deref())
                        .await
                }
                Err(code) => Err(code),
            };
            let here = about.get_untracked() == session;
            if here {
                answering.set(false);
            }
            match got {
                Ok(()) | Err(ErrorCode::D503) => {
                    waiting.update(|all| {
                        all.retain(|w| w.session != session);
                        if got.is_err() {
                            all.push(Waiting {
                                session,
                                coming,
                                note: words.clone(),
                            });
                        }
                    });
                    keep_waiting();
                    if here {
                        if mine.with_untracked(|m| !matches!(m, Load::Ready(_))) {
                            read_mine();
                        }
                        answered(coming, words);
                    }
                }
                Err(code) if here => not_saved.set(Some(code.as_str().into())),
                Err(_) => {}
            }
        });
    });
    let answer_now = Callback::new(move |(session, coming): (String, bool)| {
        answer.run(session);
        on_answer.run(coming);
    });
    let send_waiting = move || {
        leptos::task::spawn_local(async move {
            let Some(me) = untrack(user) else { return };
            for w in waiting.get_untracked() {
                let Ok((supa, s)) = account.server() else {
                    return;
                };
                if s.user.id != me {
                    return;
                }
                let got = supa
                    .answer_reminder(&s, &w.session, w.coming, w.note.as_deref())
                    .await;
                if got == Err(ErrorCode::D503) || untrack(user).as_ref() != Some(&me) {
                    return;
                }
                // Refused (it has started meanwhile): trying again wouldn't change that.
                waiting.update(|all| all.retain(|x| *x != w));
                keep_waiting();
            }
        });
    };

    // Someone else signed in: nothing open, and their own waiting answers.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.as_ref() != Some(&who) {
            if was.is_some() {
                open_for.run(None);
                shown.set(false);
            }
            waiting.set(
                who.as_ref()
                    .and_then(|me| kept::<Vec<Waiting>>(&waiting_key(me)))
                    .map(|k| k.0)
                    .unwrap_or_default(),
            );
            send_waiting();
        }
        who
    });
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now {
            load();
            send_waiting();
        }
        now
    });
    let sheet = Screen::new(move |_| {
        view! {
            <ReminderSheet open=shown reminder=mine note=note on_answer=on_answer
                waits=Signal::derive(move || {
                    offline.get() || waiting.with(|all| about.with(|a| all.iter().any(|w| w.session == *a)))
                })
                sending=answering failed=not_saved
                on_retry=Callback::new(move |()| { mine.set(Load::Loading); read_mine(); }) />
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        screen,
        answer,
        answer_now,
        sheet,
    }
}
