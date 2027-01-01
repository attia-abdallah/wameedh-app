//! Members (P6.22): the list, what is looked for in it, and on PC who stands beside it.

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::people::FoundPerson;

use super::{Nav, Screen};
use crate::screens::club::ClubPage;
use crate::screens::members::{Look, Members, MembersActs, MembersState};
use crate::screens::public_profile::ProfileState;
use crate::screens::ticket_form::Started;
use crate::shared::kept::{kept_when, shown_or_kept};
use crate::shared::load::Load;
use crate::shared::names::OpensPerson;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub load: Callback<()>,
    /// The list is for them.
    pub seen: Signal<bool>,
    pub look: Look,
    pub screen: Screen,
}

pub fn start(nav: Nav, ticket: Callback<Started>, club: RwSignal<ClubPage>) -> Section {
    let Nav {
        account,
        offline,
        pc,
        ..
    } = nav;
    let state = RwSignal::new(MembersState::Loading);
    let at = RwSignal::new(None::<String>);
    let look = Look::new();
    let beside = RwSignal::new(ProfileState::Loading);
    let user = Memo::new(move |_| {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    });

    let load = Callback::new(move |()| {
        let Some(me) = user.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.members_page(&s).await,
                Err(code) => Err(code),
            };
            if user.get_untracked().as_ref() != Some(&me) {
                return;
            }
            let failed = got.is_err();
            let key = format!("wameedh.members.{me}");
            let new: MembersState = shown_or_kept(got, &key);
            let ready = |l: &MembersState| matches!(l, Load::Ready(_));
            if ready(&new) || !state.with_untracked(ready) {
                at.set(failed.then(|| kept_when(&key)).flatten());
                state.set(new);
            }
        });
    });
    // Somebody else's list isn't shown while theirs is read.
    Effect::new(move |was: Option<Option<String>>| {
        let now = user.get();
        if was.is_some_and(|w| w != now) {
            state.set(Load::Loading);
            look.clear();
        }
        now
    });

    let load_person = move || {
        let Some(id) = look.person.get_untracked() else {
            return;
        };
        beside.set(ProfileState::Loading);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.public_profile(&s, &id).await,
                Err(code) => Err(code),
            };
            if look.person.get_untracked().as_ref() != Some(&id) {
                return;
            }
            beside.set(match got {
                Ok(p) => ProfileState::Ready(Box::new(p)),
                Err(ErrorCode::W404) => ProfileState::NotFound,
                Err(code) => ProfileState::Error(code.as_str().into()),
            });
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let now = look.person.get();
        if was.as_ref() != Some(&now) {
            load_person();
        }
        now
    });
    // On PC the first of the list stands beside it until somebody is chosen.
    Effect::new(move |_| {
        if !pc.get() || club.get() != ClubPage::Members || look.person.with(Option::is_some) {
            return;
        }
        let first = state.with(|s| match s {
            Load::Ready(Some(p)) => p
                .teams
                .first()
                .and_then(|m| m.people.first())
                .map(|p| p.id.clone())
                .or_else(|| p.people.first().map(|m| m.id.clone())),
            _ => None,
        });
        if first.is_some() {
            look.person.set(first);
        }
    });

    let opens = use_context::<OpensPerson>();
    let profile = Callback::new(move |who| {
        if let Some(OpensPerson(open)) = opens {
            open.run(who);
        }
    });
    let acts = MembersActs {
        back: Callback::new(move |()| {
            look.query.set(String::new());
            club.set(ClubPage::List);
        }),
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load.run(());
        }),
        person: Callback::new(move |(id, name): (String, String)| {
            if pc.get_untracked() {
                look.person.set(Some(id));
            } else {
                profile.run((id, name));
            }
        }),
        profile,
        ticket: Callback::new(move |(id, name): (String, String)| {
            let of = state.with_untracked(|s| match s {
                Load::Ready(Some(p)) => p.people.iter().find(|m| m.id == id).cloned(),
                _ => None,
            });
            ticket.run(Started {
                people: vec![FoundPerson {
                    id,
                    name,
                    username: of.as_ref().and_then(|m| m.username.clone()),
                    title: of.as_ref().map(|m| m.title.clone()),
                    builtin: of.and_then(|m| m.builtin),
                }],
                ..Started::default()
            });
        }),
        retry_person: Callback::new(move |()| load_person()),
    };
    Section {
        load,
        seen: Signal::derive(move || {
            account.signed_in() && state.with(|s| matches!(s, Load::Ready(Some(_))))
        }),
        look,
        screen: Callback::new(move |phone| {
            view! {
                <Members state=state loaded_at=at look=look beside=beside me=user offline=offline acts=acts phone=phone />
            }
            .into_any()
        }),
    }
}
