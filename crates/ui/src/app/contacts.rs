//! Contacts (P7.04): the book of people and organisations, its search and groups, the
//! device's copy of it, and the groups the app admin makes.

use super::{Nav, Screen};
use crate::screens::contacts::{BookState, Contacts, Groups, Look};
use crate::screens::shell::Tool;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_supa::contacts::{Book, ManagedGroup};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub contacts_screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let state = RwSignal::new(BookState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let groups = Groups::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let load = move || {
        let Some(id) = untrack(user) else { return };
        // What is shown stays while a newer copy is read.
        if !state.with_untracked(|b| matches!(b, BookState::Ready(_))) {
            state.set(BookState::Loading);
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.contacts_book(&s).await,
                Err(code) => Err(code),
            };
            // Another account signed in meanwhile.
            if untrack(user).as_ref() != Some(&id) {
                return;
            }
            let key = format!("wameedh.contacts.{id}");
            let from_device = got.is_err();
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<Book>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            state.set(BookState::Loading);
            look.clear();
            groups.close();
        }
        let open = pc_section.get() == "contacts" || phone_tool.get() == Some(Tool::Contacts);
        if open && who.is_some() {
            load();
        }
        who
    });

    let save = move |g: ManagedGroup| {
        groups.saving.set(true);
        groups.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_contact_group(&s, &g).await,
                Err(code) => Err(code),
            };
            groups.saving.set(false);
            match got {
                Ok(()) => {
                    load();
                    groups.back();
                }
                Err(code) => groups.failed.set(Some(code.as_str().into())),
            }
        });
    };
    // The group leaves the list at once; it is deleted when the time to undo is over.
    let delete = move |g: ManagedGroup| {
        let id = g.id.clone();
        groups.delete_failed.set(None);
        groups.deleted.update(|d| d.push(g));
        groups.back();
        let gone = id.clone();
        after_undo(
            move || {
                groups
                    .deleted
                    .with_untracked(|d| d.iter().any(|g| g.id == gone))
            },
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.delete_contact_group(&s, &id).await,
                        Err(code) => Err(code),
                    };
                    match got {
                        // Already gone is what was wanted.
                        Ok(()) | Err(wameedh_core::ErrorCode::W404) => {
                            state.update(|b| {
                                if let BookState::Ready(b) = b {
                                    b.groups.retain(|g| g.id != id);
                                    if let Some(m) = &mut b.manage {
                                        m.groups.retain(|g| g.id != id);
                                    }
                                    for e in &mut b.entries {
                                        e.groups.retain(|g| *g != id);
                                    }
                                }
                            });
                        }
                        Err(code) => groups.delete_failed.set(Some(code.as_str().into())),
                    }
                    groups.deleted.update(|d| d.retain(|g| g.id != id));
                });
            },
        );
    };
    let contacts_screen = move |phone: bool| {
        view! {
            <Contacts state=state look=look groups=groups phone=phone offline=offline loaded_at=loaded_at
                on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| phone_tool.set(None))
                on_save=Callback::new(save)
                on_delete=Callback::new(delete) />
        }
    };
    Section {
        contacts_screen: Callback::new(move |phone| contacts_screen(phone).into_any()),
    }
}
