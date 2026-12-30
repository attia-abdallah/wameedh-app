//! One person's certificate, changed alone (P4.03 Fit the name, P4.09 Edit this certificate,
//! and P4.08's page, `check_setup`):
//! reading it with its page, saving it, and a picture sent for it.

use super::certificates::{Dresser, picture_zone, send_part};
use super::{Nav, Screen, check_setup};
use crate::addresses::Change;
use crate::screens::certificate_one::{self as page, Acts, CertificateOne};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::certificates::Sent;

/// Which one, and from where it was opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct One {
    pub id: String,
    pub change: Change,
    /// From its workshop's certificates; else from the list of all.
    pub workshop: Option<String>,
}

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: RwSignal<Option<One>>,
    pub open_for: Callback<Option<One>>,
    /// Counts what was saved: the lists read again.
    pub changes: RwSignal<u32>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<One>);
    let changes = RwSignal::new(0_u32);
    let one = page::One::new();
    let desk = one.desk;
    let dresser = Dresser::new(account, desk);
    // Counts the openings: what was asked for another one isn't shown. The pictures have
    // their own count, since another design forgets them too.
    let turn = StoredValue::new(0_u32);

    let load = move || {
        let at = open.get_untracked();
        let Some(at) = at.filter(|o| o.change != Change::CheckPage) else {
            return;
        };
        turn.update_value(|t| *t += 1);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.certificate_one(&s, &at.id).await,
                Err(code) => Err(code),
            };
            if turn.get_value() != now {
                return;
            }
            match got {
                Ok(e) => {
                    dresser.turn.update_value(|t| *t += 1);
                    dresser.forget();
                    if let Some(d) = &e.certificate.now.design {
                        dresser.page(d);
                    }
                    if let Some(l) = &e.certificate.now.layout {
                        dresser.images(l);
                    }
                    dresser.fonts(e.fonts.clone());
                    one.show(e);
                }
                Err(code) => one.state.set(Load::Error(code.as_str().into())),
            }
        });
    };
    let open_for = Callback::new(move |at: Option<One>| {
        turn.update_value(|t| *t += 1);
        dresser.turn.update_value(|t| *t += 1);
        dresser.forget();
        one.state.set(Load::Loading);
        one.saved.set(None);
        desk.failed.set(None);
        desk.saving.set(false);
        open.set(at);
        load();
    });
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            open_for.run(None);
        }
        who
    });
    // Online again, it is read again, unless something was changed meanwhile.
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now && !untrack(|| one.editor().is_some() && one.changed()) {
            load();
        }
        now
    });

    let failed = move |code: ErrorCode| desk.failed.set(Some(code.as_str().into()));
    let on_save = Callback::new(move |()| {
        let (Some(at), Some(new)) = (open.get_untracked(), untrack(|| one.sending())) else {
            return;
        };
        if desk.saving.get_untracked() {
            return;
        }
        desk.failed.set(None);
        one.saved.set(None);
        desk.saving.set(true);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let zones = new.zones.as_ref().map(|(d, l)| (d.as_deref(), l));
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.save_certificate(&s, &at.id, &new.name, new.line.as_deref(), zones)
                        .await
                }
                Err(code) => Err(code),
            };
            // Saved, even when its page was left meanwhile.
            if got.is_ok() {
                changes.update(|n| *n += 1);
            }
            if turn.get_value() != now {
                return;
            }
            desk.saving.set(false);
            match got {
                Ok(()) => one.kept(&new),
                Err(code) => failed(code),
            }
        });
    });
    let on_design = Callback::new(move |design: Option<String>| {
        dresser.turn.update_value(|t| *t += 1);
        dresser.forget();
        one.use_design(design.clone());
        if let Some(d) = design {
            dresser.page(&d);
        }
        dresser.images(&desk.layout.get_untracked());
    });
    // Reset may go back to another page.
    let on_reset = Callback::new(move |()| {
        let before = one.design.get_untracked();
        one.reset();
        let design = one.design.get_untracked();
        if design != before {
            dresser.turn.update_value(|t| *t += 1);
            dresser.forget();
            if let Some(d) = &design {
                dresser.page(d);
            }
        }
        dresser.images(&desk.layout.get_untracked());
    });
    let on_image = Callback::new(move |file: web_sys::File| {
        desk.failed.set(None);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let sent = send_part(account, "image", file.clone()).await;
            if turn.get_value() != now {
                return;
            }
            match sent {
                Ok(Sent::Image(id)) => {
                    if let Ok(u) = web_sys::Url::create_object_url_with_blob(&file) {
                        desk.images.update(|m| {
                            m.insert(id.clone(), u);
                        });
                    }
                    desk.add(desk.layout.with_untracked(|l| picture_zone(l, id)));
                }
                Ok(_) => failed(ErrorCode::D500),
                Err(code) => failed(code),
            }
        });
    });
    let acts = Acts {
        on_save,
        on_design,
        on_reset,
        on_image,
        on_retry: Callback::new(move |()| {
            one.state.set(Load::Loading);
            load();
        }),
        on_back: Callback::new(move |()| open_for.run(None)),
    };
    let may_image =
        Signal::derive(move || account.powers.with(|p| p.get("certificate_designs").edit));
    let fit =
        Memo::new(move |_| open.with(|o| o.as_ref().is_some_and(|o| o.change == Change::Name)));
    let checks = check_setup::start(nav, open, Callback::new(move |()| open_for.run(None)));
    let checking =
        Memo::new(move |_| open.with(|o| o.as_ref().map(|o| o.change) == Some(Change::CheckPage)));
    let screen = Screen::new(move |phone| {
        view! {
            {move || if checking.get() {
                checks.run(phone)
            } else {
                view! {
                    <CertificateOne one=one acts=acts fit=fit.get() offline=offline may_image=may_image phone=phone />
                }.into_any()
            }}
        }
        .into_any()
    });
    Section {
        open,
        open_for,
        changes,
        screen,
    }
}
