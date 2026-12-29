//! Messages to the people of a workshop (P2.09). What was written stays until it is sent,
//! and who it can go to is read again after each one.

use super::{Nav, Screen};
use crate::screens::messages::{Look, MessagesPage, MessagesState};
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::messages::{Audience, Messages};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose people are written to.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    /// Write to these people of a workshop, ticked in its applications.
    pub write_to: Callback<(String, Vec<String>)>,
    /// It was opened that way: it shows over the applications.
    pub over: Signal<bool>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(MessagesState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.workshop_messages(&s, &workshop).await,
            Err(code) => Err(code),
        };
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) {
            return;
        }
        let key = format!("wameedh.messages.{me}.{workshop}");
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Messages>(&key).map(|k| k.1))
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
        state.set(MessagesState::Loading);
        loaded_at.set(None);
        open.set(w);
        load();
    });
    let write_to = Callback::new(move |(w, people): (String, Vec<String>)| {
        open_for.run(Some(w));
        look.picked.set(people);
        look.to.set(Audience::Picked.key().into());
    });
    let over = Signal::derive(move || !look.picked.with(Vec::is_empty));
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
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

    let on_send = Callback::new(move |()| {
        let (Some(w), MessagesState::Ready(all)) = (open.get_untracked(), state.get_untracked())
        else {
            return;
        };
        if look.sending.get_untracked() {
            return;
        }
        let to = untrack(move || look.audience());
        let picked = look.picked.get_untracked();
        let person = (to == Audience::Person).then(|| look.person.get_untracked());
        let body = look.body.get_untracked();
        let about = all.session.map(|s| s.id);
        look.sending.set(true);
        look.failed.set(None);
        look.sent.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) if to == Audience::Picked => {
                    supa.message_picked(&s, &w, &picked, &body).await
                }
                Ok((supa, s)) => {
                    supa.send_workshop_message(
                        &s,
                        &w,
                        to,
                        person.as_deref(),
                        about.as_deref(),
                        &body,
                    )
                    .await
                }
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.sending.set(false);
            match got {
                Ok(n) => {
                    look.unwritten.set(false);
                    look.body.set(String::new());
                    look.sent.set(Some(n));
                    read(w).await;
                }
                Err(code) => look.failed.set(Some(code.as_str().into())),
            }
        });
    });

    let screen = Screen::new(move |phone| {
        view! {
            <MessagesPage state=state look=look offline=offline loaded_at=loaded_at phone=phone
                on_send=on_send on_retry=Callback::new(move |()| { state.set(MessagesState::Loading); load(); })
                on_back=Callback::new(move |()| open_for.run(None)) />
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        write_to,
        over,
        screen,
    }
}
