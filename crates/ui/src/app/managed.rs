//! A published workshop in Workshop management (P2.01): reading what there is to manage, the
//! device's copy, and the way to its applications and its editor.

use super::{
    Nav, Route, Screen, activity, applications, certificates, coming, confirming, door, groups,
    messages, reminders, results, team, workshop_tasks,
};
use crate::addresses::Learn;
use crate::screens::door::View;
use crate::screens::shell::use_pc;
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
    /// What of its learning space is asked for: the workshop, its name, the team or the group.
    pub learn: RwSignal<Option<(String, String, Learn)>>,
    pub screen: Screen,
}

pub fn start(
    nav: Nav,
    applications: applications::Section,
    results: results::Section,
    groups: groups::Section,
    (certificates, confirming): (certificates::Section, confirming::Section),
    door: door::Section,
    // What goes out to its people.
    (messages, reminders, coming, team, activity, tasks): (
        messages::Section,
        reminders::Section,
        coming::Section,
        team::Section,
        activity::Section,
        workshop_tasks::Section,
    ),
) -> Section {
    let Nav {
        account,
        offline,
        route,
        ..
    } = nav;
    let open = RwSignal::new(None::<(String, String)>);
    let edit = RwSignal::new(None::<(String, String)>);
    let learn = RwSignal::new(None::<(String, String, Learn)>);
    let learns = Memo::new(move |_| route.get() == Route::Learning);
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
            applications.open.with(Option::is_some)
                || results.open.with(Option::is_some)
                || confirming.open.with(Option::is_some)
                || door.open.with(Option::is_some)
                || reminders.open.with(Option::is_some)
                || coming.open.with(Option::is_some)
                || team.open.with(Option::is_some)
                || tasks.open.with(Option::is_some)
                || learns.get(),
            offline.get(),
        );
        if was.is_some_and(|w| w.0 && !now.0 || w.1 && !now.1) {
            load();
        }
        now
    });
    let opened = move || open.get_untracked();
    let pc = use_pc();
    let to_door = move |v: View| {
        door.from_list.set(false);
        door.open_for.run(opened().map(|o| (o.0, v)));
    };
    let known = move || {
        state.with_untracked(|s| match s {
            ManageState::Ready(w) => Some(w.name.clone()),
            _ => None,
        })
    };
    let to_space = move |at: Learn| {
        learn.set(opened().map(|(id, name)| (id, known().unwrap_or(name), at)));
    };
    let screen = Screen::new(move |phone| {
        view! {
            <WorkshopManage state=state offline=offline loaded_at=loaded_at phone=phone
                name=Signal::derive(move || open.get().map(|o| o.1).unwrap_or_default())
                on_applications=Callback::new(move |()| applications.open_for.run(opened().map(|o| o.0)))
                on_groups=Callback::new(move |()| groups.open_for.run(opened().map(|o| o.0)))
                sees_design=Signal::derive(move || account.powers.with(|p| p.sees("certificate_designs")))
                on_design=Callback::new(move |()| certificates.open_for.run(opened().map(|o| super::certificates::About::Workshop(o.0))))
                sees_certificates=Signal::derive(move || account.powers.with(|p| p.sees_somewhere("certificates")))
                on_certificates=Callback::new(move |()| confirming.open_for.run(opened().map(|o| o.0)))
                on_check_in=Callback::new(move |()| to_door(if pc.get_untracked() { View::Hand } else { View::Scan }))
                on_attendance=Callback::new(move |()| to_door(View::Attendance))
                on_message=Callback::new(move |()| messages.open_for.run(opened().map(|o| o.0)))
                on_reminders=Callback::new(move |()| reminders.open_for.run(opened().map(|o| o.0)))
                on_coming=Callback::new(move |()| coming.open_for.run(opened().map(|o| o.0)))
                on_team=Callback::new(move |()| team.open_for.run(opened().map(|o| o.0)))
                on_activity=Callback::new(move |()| activity.open_for.run(opened().map(|o| o.0)))
                on_tasks=Callback::new(move |()| tasks.open_for.run(opened().map(|o| o.0)))
                on_my_group=Callback::new(move |g: String| to_space(Learn::MyGroup(g)))
                on_my_team=Callback::new(move |t: String| to_space(Learn::MyTeam(t)))
                on_results=Callback::new(move |()| results.open_for.run(opened().map(|o| o.0)))
                on_edit=Callback::new(move |()| {
                    edit.set(opened().map(|(id, name)| (id, known().unwrap_or(name))));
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
        learn,
        screen,
    }
}
