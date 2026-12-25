//! The activity of a workshop (P2.17): reading the newest, then older ones when asked.

use super::{Nav, Screen};
use crate::screens::activity::{ActivityPage, ActivityState};
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::activity::Activity;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose activity is open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(ActivityState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let older = RwSignal::new(false);
    let failed = RwSignal::new(None::<String>);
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
                Ok((supa, s)) => supa.workshop_activity(&s, &w, None).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&me) || !is_open(&w) {
                return;
            }
            let key = format!("wameedh.activity.{me}.{w}");
            let from_device = got == Err(ErrorCode::D503);
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<Activity>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    let open_for = Callback::new(move |w: Option<String>| {
        state.set(Load::Loading);
        loaded_at.set(None);
        older.set(false);
        failed.set(None);
        open.set(w);
        load();
    });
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
    let on_older = Callback::new(move |()| {
        let (Some(w), Load::Ready(have)) = (open.get_untracked(), state.get_untracked()) else {
            return;
        };
        let Some(next) = have.next.filter(|_| !older.get_untracked()) else {
            return;
        };
        older.set(true);
        failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.workshop_activity(&s, &w, Some(&next)).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            older.set(false);
            match got {
                Ok(more) => state.update(|s| {
                    // Read again meanwhile: these ones don't follow what is shown.
                    if let Load::Ready(a) = s
                        && a.next.as_ref() == Some(&next)
                    {
                        a.entries.extend(more.entries);
                        a.next = more.next;
                    }
                }),
                Err(code) => failed.set(Some(code.as_str().into())),
            }
        });
    });
    let screen = Screen::new(move |phone| {
        view! {
            <ActivityPage state=state offline=offline loaded_at=loaded_at phone=phone
                older=older failed=failed on_older=on_older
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
