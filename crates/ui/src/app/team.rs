//! The team of a workshop (P2.13): reading it, adding and changing its people.

use super::{Nav, Screen};
use crate::screens::workshop_team::{Look, TeamPage, TeamState};
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::team::{Member, Team};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose team is open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(TeamState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    super::finder::answer(account, look.finder, move || look.open.get());
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.workshop_team(&s, &workshop).await,
            Err(code) => Err(code),
        };
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) {
            return;
        }
        let key = format!("wameedh.team.{me}.{workshop}");
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Team>(&key).map(|k| k.1))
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
        state.set(TeamState::Loading);
        loaded_at.set(None);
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

    let on_save = Callback::new(move |m: Member| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if look.busy.get_untracked() {
            return;
        }
        look.busy.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_team_member(&s, &w, &m, m.empower).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.busy.set(false);
            match got {
                Ok(()) => {
                    look.open.set(false);
                    read(w).await;
                }
                Err(code) => look.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let on_remove = Callback::new(move |person: String| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if look.busy.get_untracked() {
            return;
        }
        look.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.remove_team_member(&s, &w, &person).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.busy.set(false);
            look.removing.set(false);
            match got {
                Ok(()) => read(w).await,
                Err(code) => look.not_done.set(Some(code.as_str().into())),
            }
        });
    });

    let screen = Screen::new(move |phone| {
        view! {
            <TeamPage state=state look=look offline=offline loaded_at=loaded_at phone=phone
                on_save=on_save on_remove=on_remove
                on_retry=Callback::new(move |()| { state.set(TeamState::Loading); load(); })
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
