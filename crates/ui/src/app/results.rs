//! Sending a workshop's results (P2.19): who waits for theirs, the messages, telling them,
//! and the emails after that, which keep going while another page is open. With "Hold
//! results" off, a decision is sent as soon as it is made ([`Section::decided`]).

use std::collections::HashMap;

use super::{Nav, Screen};
use crate::app::Ui;
use crate::screens::results::{
    Acts, Look, ResultsPage, ResultsState, To, every_message, kept_fields, open_message,
};
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::applications::Standing;
use wameedh_supa::results::{Message, Results};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose results are open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    /// Decisions were made in a workshop: told at once when its results aren't held.
    pub decided: Callback<(String, Vec<String>)>,
    /// Sends the emails that wait: whose workshop, and how many.
    pub emails: Callback<(String, u32)>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(ResultsState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    // The workshop whose emails are going, how many went, of how many.
    let going = RwSignal::new(None::<(String, u32, u32)>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));
    Effect::new(move |_| {
        let now = going.with(|g| {
            g.as_ref()
                .filter(|g| open.with(|o| o.as_ref() == Some(&g.0)))
                .map(|g| (g.1, g.2))
        });
        look.sending.set(now);
    });

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.results_to_send(&s, &workshop).await,
            Err(code) => Err(code),
        };
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) {
            return;
        }
        let key = format!("wameedh.results.{me}.{workshop}");
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Results>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
    };
    let load = move || {
        if let Some(w) = open.get_untracked() {
            leptos::task::spawn_local(read(w));
        }
    };
    let open_for = Callback::new(move |w: Option<String>| {
        look.clear();
        state.set(ResultsState::Loading);
        loaded_at.set(None);
        open.set(w);
        load();
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            going.set(None);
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
    let ready = move || match state.get_untracked() {
        ResultsState::Ready(a) => Some(a),
        _ => None,
    };

    // The queue, a few emails at a time. What is left when the app closes waits, and the
    // page offers to send it.
    let empty_queue = move |workshop: String, all: u32| {
        if all == 0 || going.with_untracked(Option::is_some) {
            return;
        }
        going.set(Some((workshop.clone(), 0, all)));
        let me = untrack(user);
        leptos::task::spawn_local(async move {
            let mut gone = 0;
            loop {
                let turn = match account.server() {
                    Ok((supa, s)) => supa.send_queued_emails(&s).await,
                    Err(code) => Err(code),
                };
                if untrack(user) != me {
                    return;
                }
                match turn {
                    Ok(t) if t.taken > 0 => {
                        gone += t.taken;
                        going.set(Some((workshop.clone(), gone.min(all), all)));
                    }
                    Ok(_) => break,
                    Err(code) => {
                        if is_open(&workshop) {
                            look.failed
                                .set(Some(("rs-emails-stopped", code.as_str().to_string())));
                        }
                        break;
                    }
                }
            }
            read(workshop).await;
            going.set(None);
        });
    };

    let lang = move || ui.lang.get_untracked();
    let on_hold = Callback::new(move |hold: bool| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.hold_results(&s, &w, hold).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            // Not saved: the switch goes back by itself, the state says what it is.
            state.update(|s| {
                if let ResultsState::Ready(a) = s
                    && got.is_ok()
                {
                    a.hold = hold;
                }
            });
            if let Err(code) = got {
                look.failed
                    .set(Some(("rs-not-saved", code.as_str().to_string())));
            }
        });
    });

    // Keeps the words of the message open now; None when there is nothing to keep.
    let keep = move || {
        let w = open.get_untracked()?;
        let all = ready()?;
        let to = look
            .to
            .get_untracked()
            .unwrap_or(To::Group(look.group.get_untracked()));
        let written = look.written();
        let was = open_message(lang(), &all, &to);
        let same = written.subject == was.subject.trim() && written.body == was.body.trim();
        (!same && !written.subject.is_empty() && !written.body.is_empty()).then_some((
            w,
            to,
            Message {
                subject: kept_fields(&written.subject),
                body: kept_fields(&written.body),
            },
        ))
    };
    let save = move |(w, to, m): (String, To, Message)| async move {
        look.saving.set(true);
        look.failed.set(None);
        let got = match account.server() {
            Ok((supa, s)) => match &to {
                To::Group(g) => supa.save_group_message(&s, &w, *g, &m).await,
                To::One(id) => supa.save_own_message(&s, &w, id, Some(&m)).await,
            },
            Err(code) => Err(code),
        };
        look.saving.set(false);
        if !is_open(&w) {
            return false;
        }
        match got {
            Ok(()) => {
                state.update(|s| {
                    if let ResultsState::Ready(a) = s {
                        match to {
                            To::Group(g) => {
                                a.messages.insert(g.key().into(), m);
                            }
                            To::One(id) => {
                                if let Some(p) = a.people.iter_mut().find(|p| p.id == id) {
                                    p.own = Some(m);
                                }
                            }
                        }
                    }
                });
                true
            }
            Err(code) => {
                // The words aren't lost: their message opens again with them.
                let (subject, body) = (
                    crate::screens::results::shown(lang(), &m.subject),
                    crate::screens::results::shown(lang(), &m.body),
                );
                look.to.set(Some(to));
                look.failed
                    .set(Some(("rs-not-saved", code.as_str().to_string())));
                request_animation_frame(move || {
                    look.subject.set(subject);
                    look.body.set(body);
                });
                false
            }
        }
    };
    let on_save = Callback::new(move |()| {
        if let Some(k) = keep() {
            leptos::task::spawn_local(async move {
                save(k).await;
            });
        }
    });
    let on_group_message = Callback::new(move |id: String| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_own_message(&s, &w, &id, None).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            match got {
                Ok(()) => {
                    look.to.set(None);
                    state.update(|s| {
                        if let ResultsState::Ready(a) = s
                            && let Some(p) = a.people.iter_mut().find(|p| p.id == id)
                        {
                            p.own = None;
                        }
                    });
                }
                Err(code) => look
                    .failed
                    .set(Some(("rs-not-saved", code.as_str().to_string()))),
            }
        });
    });

    let on_send = Callback::new(move |only: Option<Standing>| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if look.asking.get_untracked() {
            return;
        }
        look.asking.set(true);
        look.failed.set(None);
        look.sent.set(None);
        let writing = keep();
        leptos::task::spawn_local(async move {
            // What is being written now is what they read.
            if let Some(k) = writing
                && !save(k).await
            {
                look.asking.set(false);
                return;
            }
            let Some(all) = ready().filter(|a| a.id == w) else {
                look.asking.set(false);
                return;
            };
            let messages: HashMap<String, Message> = every_message(lang(), &all);
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.send_results(&s, &w, &messages, only, None, lang().tag())
                        .await
                }
                Err(code) => Err(code),
            };
            look.asking.set(false);
            match got {
                Ok(sent) => {
                    if is_open(&w) {
                        look.sent.set(Some(sent.sent));
                    }
                    read(w.clone()).await;
                    empty_queue(w, sent.emails.waiting);
                }
                Err(code) if is_open(&w) => look
                    .failed
                    .set(Some(("rs-not-sent", code.as_str().to_string()))),
                Err(_) => {}
            }
        });
    });
    let on_again = Callback::new(move |()| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.asking.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.retry_result_emails(&s, &w).await,
                Err(code) => Err(code),
            };
            look.asking.set(false);
            match got {
                Ok(e) => {
                    read(w.clone()).await;
                    empty_queue(w, e.waiting);
                }
                Err(code) => look
                    .failed
                    .set(Some(("rs-emails-stopped", code.as_str().to_string()))),
            }
        });
    });
    let on_rest = Callback::new(move |()| {
        look.failed.set(None);
        if let Some(a) = ready() {
            empty_queue(a.id, a.emails.waiting);
        }
    });

    let decided = Callback::new(move |(w, who): (String, Vec<String>)| {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            let Ok(all) = supa.results_to_send(&s, &w).await else {
                return;
            };
            // Held: they wait for Send. If this doesn't get through, they wait there too.
            if all.hold {
                return;
            }
            let messages = every_message(lang(), &all);
            if let Ok(sent) = supa
                .send_results(&s, &w, &messages, None, Some(&who), lang().tag())
                .await
            {
                empty_queue(w, sent.emails.waiting);
            }
        });
    });

    let acts = Acts {
        on_hold,
        on_save,
        on_group_message,
        on_send,
        on_again,
        on_rest,
        on_retry: Callback::new(move |()| {
            state.set(ResultsState::Loading);
            load();
        }),
        on_back: Callback::new(move |()| {
            on_save.run(());
            open_for.run(None);
        }),
    };
    let screen = Screen::new(move |phone| {
        view! { <ResultsPage state=state look=look acts=acts offline=offline loaded_at=loaded_at phone=phone /> }
            .into_any()
    });
    Section {
        open,
        open_for,
        decided,
        emails: Callback::new(move |(w, n)| empty_queue(w, n)),
        screen,
    }
}
