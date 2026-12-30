//! Certificates, in Manage (P4.10): the list of all and what is made by hand, the designs
//! beside it, and the editors over both.

use super::certificate_one::{self, One};
use super::certificates::{About, Dresser};
use super::given::Work;
use super::{Nav, Screen, certificates, confirming, managed};
use crate::addresses::Change;
use crate::screens::certificates_all::{Acts, AllLook, CertificatesAll};
use crate::screens::certificates_confirm::Told;
use crate::screens::shell::{TabId, Tool};
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::given::{AllCertificates, Certificate, MadeByHand};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// "all" or "designs": which of the two is chosen.
    pub view: RwSignal<String>,
    /// Whether the designs are what shows, with the list one press away.
    pub designs: Signal<bool>,
    pub section: Screen,
}

pub fn start(
    nav: Nav,
    one: certificate_one::Section,
    certificates: certificates::Section,
    confirming: confirming::Section,
    managed: managed::Section,
) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        phone_tool,
        tab,
        ..
    } = nav;
    let view = certificates.view;
    let state = RwSignal::new(Load::<AllCertificates>::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = AllLook::new();
    let turn = StoredValue::new(0_u32);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let has_all = certificates.has_all;
    let has_designs =
        Signal::derive(move || account.powers.with(|p| p.sees("certificate_designs")));
    let can_upload =
        Signal::derive(move || account.powers.with(|p| p.get("certificate_designs").edit));
    let list_shows =
        Memo::new(move |_| has_all.get() && !(has_designs.get() && view.with(|v| v == "designs")));

    let load = move || {
        let Some(me) = untrack(user) else { return };
        if !state.with_untracked(|s| matches!(s, Load::Ready(_))) {
            state.set(Load::Loading);
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.all_certificates(&s).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&me) {
                return;
            }
            let key = format!("wameedh.all-certificates.{me}");
            let from_device = got == Err(ErrorCode::D503);
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<AllCertificates>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    // Another account signs in: nothing of the last one stays.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            turn.update_value(|t| *t += 1);
            look.clear();
            state.set(Load::Loading);
        }
        who
    });
    // Read each time it is come back to, and when one was changed.
    let shown = Memo::new(move |_| {
        let here = if pc.get() {
            pc_section.get() == "certificates"
        } else {
            tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::Certificates)
        };
        (
            here && list_shows.get()
                && one.open.with(Option::is_none)
                && certificates.open.with(Option::is_none)
                && user().is_some(),
            offline.get(),
            one.changes.get(),
        )
    });
    Effect::new(move |_| {
        if shown.get().0 {
            untrack(load);
        }
    });

    let work = Work {
        account,
        look: look.look,
        find: Callback::new(move |id: String| {
            state.with_untracked(|s| match s {
                Load::Ready(a) => a.certificates.iter().find(|c| c.id == id).cloned(),
                _ => None,
            })
        }),
        reread: Callback::new(move |()| load()),
        turn,
    };
    let edit = move |id: String, change: Change| {
        look.look.quiet();
        one.open_for.run(Some(One {
            id,
            change,
            workshop: None,
        }));
    };

    // The preview of a new one: its design's page and pictures, read once it is looked at.
    let create = look.create;
    let dresser = Dresser::new(account, create.desk);
    let drawn = Memo::new(move |_| {
        (create.previewing.get() || pc.get())
            .then(|| create.design.get())
            .filter(|_| create.add.open.get())
    });
    Effect::new(move |_| {
        let Some(id) = drawn.get() else { return };
        dresser.turn.update_value(|t| *t += 1);
        dresser.forget();
        let Load::Ready(all) = state.get_untracked() else {
            return;
        };
        if let Some(d) = all.designs.iter().find(|d| d.id == id) {
            dresser.page(&d.id);
            dresser.images(&d.layout);
            dresser.fonts(all.fonts.clone());
        }
    });
    super::finder::answer(account, create.add.finder, move || create.add.open.get());
    let on_create = Callback::new(move |new: MadeByHand| {
        create.add.busy.set(true);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.create_certificate(&s, &new).await,
                Err(code) => Err(code),
            };
            if turn.get_value() != now {
                return;
            }
            create.add.busy.set(false);
            match got {
                Ok(id) => {
                    let name = untrack(|| create.add.whose());
                    create.clear();
                    look.look.picked.set(Some(id));
                    look.look.done.set(Some(Told {
                        key: match (&new.workshop, &new.person) {
                            (Some(_), _) => "cc-done-added",
                            (None, Some(_)) => "ca-created",
                            (None, None) => "ca-created-alone",
                        },
                        name,
                        ..Told::default()
                    }));
                    load();
                }
                Err(code) => create.add.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let on_confirm = Callback::new(move |w: String| {
        let name = state.with_untracked(|s| match s {
            Load::Ready(a) => a
                .certificates
                .iter()
                .find(|c| c.workshop.as_ref() == Some(&w))
                .map(|c| c.now.about.clone()),
            _ => None,
        });
        managed
            .open_for
            .run(Some((w.clone(), name.unwrap_or_default())));
        confirming.open_for.run(Some(w));
        if pc.get_untracked() {
            pc_section.set("workshop-management");
        } else {
            phone_tool.set(Some(Tool::WorkshopManagement));
        }
    });
    let acts = Acts {
        person: work.person(
            Callback::new(move |id| edit(id, Change::Name)),
            Callback::new(move |id| edit(id, Change::Everything)),
            Callback::new(move |id| edit(id, Change::CheckPage)),
        ),
        on_withdraw: work.withdraw(),
        on_create,
        on_upload: Callback::new(move |()| certificates.open_for.run(Some(About::New))),
        on_zip: Callback::new(move |rows: Vec<Certificate>| {
            let name = crate::i18n::t(nav.ui.lang.get_untracked(), "tool-certificates", None);
            work.zip(rows, name);
        }),
        on_confirm,
        on_retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load();
        }),
        on_back: Callback::new(move |()| phone_tool.set(None)),
    };
    // What is over what: an editor, then the list or the designs.
    let what = Memo::new(move |_| {
        if one.open.with(Option::is_some) {
            0
        } else if list_shows.get() && certificates.open.with(Option::is_none) {
            1
        } else {
            2
        }
    });
    let section = Screen::new(move |phone| {
        view! {
            {move || match what.get() {
                0 => one.screen.run(phone),
                1 => view! {
                    <CertificatesAll state=state look=look acts=acts offline=offline loaded_at=loaded_at.into()
                        view=view has_designs=has_designs can_upload=can_upload phone=phone />
                }
                .into_any(),
                _ => certificates.section.run(phone),
            }}
        }
        .into_any()
    });
    Section {
        view,
        designs: Signal::derive(move || has_all.get() && !list_shows.get()),
        section,
    }
}
