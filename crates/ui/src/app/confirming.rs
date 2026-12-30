//! A workshop's certificates (P4.02, P4.04): reading them, confirming, holding, adding and
//! withdrawing, the PDFs saved, and the device's copy.

use super::certificate_one::{self, One};
use super::given::Work;
use super::{Nav, Screen};
use crate::addresses::Change;
use crate::screens::certificates_confirm::{Acts, CertificatesConfirm, ConfirmState, Look, Told};
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::given::{Certificates, NewCertificate};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose certificates are open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
}

pub fn start(nav: Nav, one: certificate_one::Section) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(ConfirmState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    // Counts the openings: what was asked for another one isn't shown.
    let turn = StoredValue::new(0_u32);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.workshop_certificates(&s, &workshop).await,
            Err(code) => Err(code),
        };
        // Another account, or another workshop, was opened meanwhile.
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) {
            return;
        }
        let key = format!("wameedh.certificates.{me}.{workshop}");
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Certificates>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
    };
    let load = move || {
        if let Some(w) = open.get_untracked() {
            if !state.with_untracked(|s| matches!(s, Load::Ready(_))) {
                state.set(Load::Loading);
            }
            leptos::task::spawn_local(read(w));
        }
    };
    let open_for = Callback::new(move |w: Option<String>| {
        turn.update_value(|t| *t += 1);
        look.clear();
        state.set(Load::Loading);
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
    let work = Work {
        account,
        look,
        find: Callback::new(move |id: String| {
            state.with_untracked(|s| match s {
                Load::Ready(a) => a.certificates.iter().find(|c| c.id == id).cloned(),
                _ => None,
            })
        }),
        reread: Callback::new(move |()| load()),
        turn,
    };
    // Changed in its editor: the list says so.
    Effect::new(move |was: Option<u32>| {
        let now = one.changes.get();
        if was.is_some_and(|w| w != now) {
            untrack(load);
        }
        now
    });
    let edit = move |id: String, change: Change| {
        look.quiet();
        one.open_for.run(Some(One {
            id,
            change,
            workshop: open.get_untracked(),
        }));
    };
    let on_all = Callback::new(move |()| {
        if let Load::Ready(all) = state.get_untracked() {
            work.zip(all.certificates, all.name);
        }
    });
    let on_add = Callback::new(move |new: NewCertificate| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.add.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.add_certificate(&s, &w, &new).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.add.busy.set(false);
            match got {
                Ok(()) => {
                    let name = untrack(|| look.add.whose());
                    look.add.clear();
                    look.done.set(Some(Told {
                        key: if new.role == "attendee" {
                            "cc-done-added"
                        } else {
                            "cc-done-added-organisers"
                        },
                        name,
                        ..Told::default()
                    }));
                    read(w).await;
                }
                Err(code) => look.add.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let on_teams = Callback::new(move |()| {
        let Some(w) = open
            .get_untracked()
            .filter(|_| !look.making.get_untracked())
        else {
            return;
        };
        look.making.set(true);
        look.quiet();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.add_team_certificates(&s, &w).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.making.set(false);
            match got {
                Ok(n) => {
                    look.done.set(Some(Told {
                        key: "cc-done-teams-made",
                        n,
                        ..Told::default()
                    }));
                    read(w).await;
                }
                Err(code) => look.failed("cc-teams-not-made", code.as_str().into()),
            }
        });
    });
    // Finding who to add.
    super::finder::answer(account, look.add.finder, move || look.add.open.get());

    let acts = Acts {
        person: work.person(
            Callback::new(move |id| edit(id, Change::Name)),
            Callback::new(move |id| edit(id, Change::Everything)),
            Callback::new(move |id| edit(id, Change::CheckPage)),
        ),
        on_withdraw: work.withdraw(),
        on_add,
        on_all,
        on_teams,
        on_retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load();
        }),
        on_back: Callback::new(move |()| open_for.run(None)),
    };
    let screen = Screen::new(move |phone| {
        view! {
            <CertificatesConfirm state=state.into() look=look acts=acts offline=offline loaded_at=loaded_at.into() phone=phone />
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        screen,
    }
}
