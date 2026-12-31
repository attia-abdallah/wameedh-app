//! Reviewing a workshop's applications (P2.02 to P2.04): reading them, the applicant open,
//! deciding for one or several, the reviewers' notes, and the device's copy.

use super::{Nav, Screen, email_people, messages, results};
use crate::screens::application_add::Added;
use crate::screens::applications::{Acts, Applications as Page, ApplicationsState, Decide, Look};
use crate::screens::email_people::To;
use crate::screens::video::save_original;
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::applications::Applications;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose applications are open.
    pub open: RwSignal<Option<String>>,
    /// Opens a workshop's applications, or closes them.
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
}

pub fn start(
    nav: Nav,
    results: results::Section,
    emails: email_people::Section,
    messages: messages::Section,
) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(ApplicationsState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.workshop_applications(&s, &workshop).await,
            Err(code) => Err(code),
        };
        // Another account, or another workshop, was opened meanwhile.
        if untrack(user).as_ref() != Some(&me) || open.get_untracked().as_ref() != Some(&workshop) {
            return;
        }
        let key = format!("wameedh.applications.{me}.{workshop}");
        // Without the power any more: what the device kept isn't shown.
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Applications>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
    };
    let load = move || {
        if let Some(w) = open.get_untracked() {
            if !state.with_untracked(|s| matches!(s, ApplicationsState::Ready(_))) {
                state.set(ApplicationsState::Loading);
            }
            leptos::task::spawn_local(read(w));
        }
    };
    let open_for = Callback::new(move |w: Option<String>| {
        if messages.over.get_untracked() {
            messages.open_for.run(None);
        }
        look.clear();
        state.set(ApplicationsState::Loading);
        loaded_at.set(None);
        open.set(w);
        load();
    });
    // Another account signs in: nothing of the last one stays.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            open_for.run(None);
        }
        who
    });
    // Back online: what others decided meanwhile.
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now {
            load();
        }
        now
    });

    // Back from Results to send: who was told meanwhile.
    Effect::new(move |was: Option<bool>| {
        let now = results.open.with(Option::is_some);
        if was == Some(true) && !now {
            load();
        }
        now
    });

    // Accept, waiting list or decline: for all of them, or for nobody.
    let on_decide = Callback::new(move |d: Decide| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if look.busy.get_untracked().is_some() {
            return;
        }
        look.busy.set(Some(d.to));
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.decide_applications(&s, &w, &d.who, d.to, &d.note, &d.message)
                        .await
                }
                Err(code) => Err(code),
            };
            if open.get_untracked().as_ref() != Some(&w) {
                return;
            }
            look.busy.set(None);
            match got {
                Ok(()) => {
                    look.decided(&d);
                    results.decided.run((w.clone(), d.who.clone()));
                    read(w).await;
                }
                Err(code) => look.failed.set(Some((d.to, code.as_str().to_string()))),
            }
        });
    });
    let on_note = Callback::new(move |(application, body): (String, String)| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.note_busy.set(true);
        look.note_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_application_note(&s, &application, &body).await,
                Err(code) => Err(code),
            };
            look.note_busy.set(false);
            match got {
                Ok(()) => read(w).await,
                Err(code) => look.note_failed.set(Some(code.as_str().to_string())),
            }
        });
    });

    let on_file = Callback::new(move |file: String| {
        if look.opening.with_untracked(Option::is_some) {
            return;
        }
        look.opening.set(Some(file.clone()));
        look.unopened.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.application_file(&s, &file).await,
                Err(code) => Err(code),
            };
            look.opening.set(None);
            match got {
                Ok(url) => save_original(&url),
                Err(code) => look.unopened.set(Some((file, code.as_str().to_string()))),
            }
        });
    });

    let on_add = Callback::new(move |(person, answers): Added| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.add.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.add_applicant(&s, &w, &person, answers.as_ref()).await,
                Err(code) => Err(code),
            };
            if open.get_untracked().as_ref() != Some(&w) {
                return;
            }
            look.add.busy.set(false);
            match got {
                Ok(()) => {
                    let name = look.add.person.get_untracked().map(|p| p.name);
                    look.add.clear();
                    look.added.set(name);
                    read(w).await;
                }
                Err(code) => look.add.failed.set(Some(code.as_str().to_string())),
            }
        });
    });
    // Finding who to add.
    super::finder::answer(account, look.add.finder, move || look.add.open.get());

    let acts = Acts {
        on_decide,
        on_note,
        on_file,
        on_add,
        on_retry: Callback::new(move |_| load()),
        on_email: Callback::new(move |(ids, filter): (Vec<String>, String)| {
            let (Some(workshop), ApplicationsState::Ready(all)) =
                (open.get_untracked(), state.get_untracked())
            else {
                return;
            };
            emails.write.run(To {
                workshop,
                people: ids
                    .iter()
                    .filter_map(|id| all.people.iter().find(|p| p.id == *id))
                    .map(|p| (p.person.clone(), p.name.clone()))
                    .collect(),
                filter,
            });
        }),
        on_message: Callback::new(move |ids: Vec<String>| {
            let (Some(workshop), ApplicationsState::Ready(all)) =
                (open.get_untracked(), state.get_untracked())
            else {
                return;
            };
            let ticked = all.people.into_iter().filter(|p| ids.contains(&p.id));
            messages
                .write_to
                .run((workshop, ticked.map(|p| p.person).collect()));
        }),
        on_results: Callback::new(move |_| results.open_for.run(open.get_untracked())),
        on_back: Callback::new(move |_| open_for.run(None)),
    };
    let screen = Screen::new(move |phone| {
        view! { <Page state=state.into() look=look acts=acts offline=offline loaded_at=loaded_at.into() phone=phone /> }.into_any()
    });
    Section {
        open,
        open_for,
        screen,
    }
}
