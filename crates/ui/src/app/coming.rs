//! Who's coming to a workshop's next session (P2.12): freeing a seat, once its time to undo
//! is over, and letting in whoever the organiser picks from the waiting list, who is told
//! right away.

use super::{Nav, Screen};
use crate::app::Ui;
use crate::screens::coming::{ComingPage, ComingState, Note, message_in};
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::coming::{Answers, CantCome, WaitsFor};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose answers are open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
}

/// `emails` sends the ones that wait (the results' queue).
pub fn start(nav: Nav, emails: Callback<(String, u32)>) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(ComingState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let freeing = RwSignal::new(Vec::<CantCome>::new());
    let letting = RwSignal::new(Vec::<WaitsFor>::new());
    let note = RwSignal::new(None::<Note>);
    let asked = RwSignal::new(None::<CantCome>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));
    let load = move || {
        let Some(w) = open.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let Some(me) = untrack(user) else { return };
            let got = match account.server() {
                Ok((supa, s)) => supa.workshop_answers(&s, &w).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&me) || !is_open(&w) {
                return;
            }
            let key = format!("wameedh.coming.{me}.{w}");
            let from_device = got == Err(ErrorCode::D503);
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<Answers>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    let open_for = Callback::new(move |w: Option<String>| {
        state.set(Load::Loading);
        loaded_at.set(None);
        note.set(None);
        asked.set(None);
        open.set(w);
        load();
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            // Theirs to undo, not the next person's to do.
            freeing.set(Vec::new());
            letting.set(Vec::new());
            open_for.run(None);
        }
        who
    });
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now {
            load();
        }
        now
    });
    let on_free = Callback::new(move |c: CantCome| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        note.set(None);
        let id = c.application.clone();
        let gone = id.clone();
        freeing.update(|f| {
            f.retain(|x| x.application != c.application);
            f.push(c.clone());
        });
        after_undo(
            move || freeing.with_untracked(|f| f.iter().any(|x| x.application == gone)),
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.free_seat(&s, &w, &id).await,
                        Err(code) => Err(code),
                    };
                    if is_open(&w) {
                        if got.is_ok() {
                            // Gone from the list before the note of its undo is.
                            state.update(|s| {
                                if let Load::Ready(a) = s {
                                    a.cant.retain(|x| x.application != id);
                                }
                            });
                        }
                        note.set(Some(match got {
                            Ok(waiting) => Note::Freed(waiting),
                            Err(code) => Note::NotFreed(c.name, code.as_str().into()),
                        }));
                        load();
                    }
                    freeing.update(|f| f.retain(|x| x.application != id));
                });
            },
        );
    });
    let on_undo =
        Callback::new(move |id: String| freeing.update(|f| f.retain(|x| x.application != id)));
    let on_stay_out =
        Callback::new(move |id: String| letting.update(|l| l.retain(|x| x.application != id)));
    let on_let_in = Callback::new(move |p: WaitsFor| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        note.set(None);
        let id = p.application.clone();
        let gone = id.clone();
        let near = state.with_untracked(|s| match s {
            Load::Ready(a) => (a.session.clone(), a.today.clone()),
            _ => Default::default(),
        });
        letting.update(|l| {
            l.retain(|x| x.application != p.application);
            l.push(p.clone());
        });
        after_undo(
            move || letting.with_untracked(|l| l.iter().any(|x| x.application == gone)),
            move || {
                leptos::task::spawn_local(async move {
                    let lang = ui.lang.get_untracked();
                    let (next, today) = near;
                    let got = match account.server() {
                        // What the accepted read, as the organisers wrote it.
                        Ok((supa, s)) => match supa.results_to_send(&s, &w).await {
                            Ok(all) => {
                                let m = message_in(lang, all, next.as_ref(), &today);
                                supa.let_in(&s, &w, &id, &m, lang.tag()).await
                            }
                            Err(code) => Err(code),
                        },
                        Err(code) => Err(code),
                    };
                    if let Ok(i) = &got {
                        emails.run((w.clone(), i.emails.waiting));
                    }
                    if is_open(&w) {
                        if got.is_ok() {
                            state.update(|s| {
                                if let Load::Ready(a) = s {
                                    a.waiting.retain(|x| x.application != id);
                                }
                            });
                        }
                        note.set(Some(match got {
                            Ok(i) => Note::LetIn(p.name, i.accepted, i.seats),
                            Err(code) => Note::NotLetIn(p.name, code.as_str().into()),
                        }));
                        load();
                    }
                    letting.update(|l| l.retain(|x| x.application != id));
                });
            },
        );
    });
    let screen = Screen::new(move |phone| {
        view! {
            <ComingPage state=state freeing=freeing note=note letting=letting asked=asked
                on_free=on_free on_undo=on_undo on_let_in=on_let_in on_stay_out=on_stay_out
                offline=offline loaded_at=loaded_at phone=phone
                on_retry=Callback::new(move |()| { state.set(Load::Loading); load(); })
                on_back=Callback::new(move |()| open_for.run(None)) />
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        screen,
    }
}
