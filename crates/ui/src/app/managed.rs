//! A published workshop in Workshop management (P2.01): reading what there is to manage, the
//! device's copy, and the way to its applications and its editor.

use super::{Nav, Screen, applications, groups, results};
use crate::screens::workshop_manage::{ManageState, WorkshopManage};
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::workshops::ManagedWorkshop;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop open, and its name when the list knew it.
    pub open: RwSignal<Option<(String, String)>>,
    pub open_for: Callback<Option<(String, String)>>,
    /// The workshop whose editor is asked for.
    pub edit: RwSignal<Option<(String, String)>>,
    pub screen: Screen,
}

pub fn start(
    nav: Nav,
    applications: applications::Section,
    results: results::Section,
    groups: groups::Section,
) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<(String, String)>);
    let edit = RwSignal::new(None::<(String, String)>);
    let state = RwSignal::new(ManageState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |id: &str| open.with_untracked(|o| o.as_ref().is_some_and(|o| o.0 == id));
    let load = move || {
        let Some((id, _)) = open.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let Some(me) = untrack(user) else { return };
            let got = match account.server() {
                Ok((supa, s)) => supa.workshop_manage(&s, &id).await,
                Err(code) => Err(code),
            };
            // Another account, or another workshop, was opened meanwhile.
            if untrack(user).as_ref() != Some(&me) || !is_open(&id) {
                return;
            }
            let key = format!("wameedh.managed.{me}.{id}");
            let from_device = got == Err(ErrorCode::D503);
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<ManagedWorkshop>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    let open_for = Callback::new(move |w: Option<(String, String)>| {
        state.set(ManageState::Loading);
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
    // Back from its applications or results, or online again: the numbers may have changed.
    Effect::new(move |was: Option<(bool, bool)>| {
        let now = (
            applications.open.with(Option::is_some) || results.open.with(Option::is_some),
            offline.get(),
        );
        if was.is_some_and(|w| w.0 && !now.0 || w.1 && !now.1) {
            load();
        }
        now
    });
    let opened = move || open.get_untracked();
    let screen = Screen::new(move |phone| {
        view! {
            <WorkshopManage state=state offline=offline loaded_at=loaded_at phone=phone
                name=Signal::derive(move || open.get().map(|o| o.1).unwrap_or_default())
                on_applications=Callback::new(move |()| applications.open_for.run(opened().map(|o| o.0)))
                on_groups=Callback::new(move |()| groups.open_for.run(opened().map(|o| o.0)))
                on_results=Callback::new(move |()| results.open_for.run(opened().map(|o| o.0)))
                on_edit=Callback::new(move |()| {
                    let name = state.with_untracked(|s| match s {
                        ManageState::Ready(w) => Some(w.name.clone()),
                        _ => None,
                    });
                    edit.set(opened().map(|(id, known)| (id, name.unwrap_or(known))));
                })
                on_retry=Callback::new(move |()| { state.set(ManageState::Loading); load(); })
                on_back=Callback::new(move |()| open_for.run(None)) />
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        edit,
        screen,
    }
}
