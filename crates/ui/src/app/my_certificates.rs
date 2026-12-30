//! My certificates (P4.06), from Me: those given to the reader, their PDFs, the device's copy.

use super::{Nav, Route, Screen};
use crate::screens::apply::upload_file;
use crate::screens::apply_form::{Answers, Upload};
use crate::screens::certificates_confirm::with_n;
use crate::screens::media_export::made;
use crate::screens::my_certificates::{Acts, Look, MyCertificates, MyCertificatesState};
use crate::screens::people::save_blob;
use crate::screens::public_profile::bytes_url;
use crate::screens::shell::TabId;
use crate::shared::kept::shown_or_kept;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// "2 certificates", for Me's row; none yet and it says so.
    pub line: Signal<Option<String>>,
    pub open: Callback<()>,
    /// One of them, by its address or a note.
    pub open_one: Callback<String>,
    pub picked: RwSignal<Option<String>>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        route,
        tab,
        to_tabs,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(MyCertificatesState::Loading);
    let look = Look::new(Answers::new(Callback::new(
        move |up: Upload| match account.server() {
            Ok((supa, s)) => upload_file(supa, s, up),
            _ => (up.done)(Err("D-503".into())),
        },
    )));
    // Workshops answered or skipped since: a list read in between doesn't ask again.
    let answered = StoredValue::new(std::collections::HashSet::<String>::new());
    let asked_no_more = move |workshop: &str| {
        answered.update_value(|a| {
            a.insert(workshop.into());
        });
        state.update(|s| {
            if let Load::Ready(l) = s {
                l.iter_mut()
                    .filter(|c| c.workshop.as_deref() == Some(workshop))
                    .for_each(|c| c.questions = None);
            }
        });
    };
    // Revealed since the app opened: a list read in between doesn't show them as new.
    let shown = StoredValue::new(std::collections::HashSet::<String>::new());
    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    // What shows stays while it is read again.
    let load = move || {
        let Some(me) = untrack(who) else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.my_certificates(&s).await,
                Err(code) => Err(code),
            };
            // Another account since.
            if untrack(who).as_ref() != Some(&me) {
                return;
            }
            let got = got.map(|mut l| {
                l.iter_mut()
                    .filter(|c| shown.with_value(|s| s.contains(&c.id)))
                    .for_each(|c| c.new = false);
                l.iter_mut()
                    .filter(|c| {
                        c.workshop
                            .as_ref()
                            .is_some_and(|w| answered.with_value(|a| a.contains(w)))
                    })
                    .for_each(|c| c.questions = None);
                l
            });
            let new = shown_or_kept(got, &format!("wameedh.my-certificates.{me}"));
            let ready = |s: &MyCertificatesState| matches!(s, Load::Ready(_));
            if ready(&new) || !state.with_untracked(ready) {
                state.set(new);
            }
        });
    };
    // Read when someone signs in and each time Me opens: its row says how many.
    Effect::new(move |was: Option<Option<String>>| {
        let now = who();
        let on_me = tab.get() == TabId::Me || pc_section.get() == "me";
        if was.as_ref() != Some(&now) {
            if was.is_some() {
                state.set(MyCertificatesState::Loading);
                look.pick(None);
                look.pictures.set(Default::default());
                look.feedback.clear();
                answered.update_value(|a| a.clear());
            }
            load();
        } else if on_me {
            load();
        }
        now
    });
    let go = move |id: Option<String>| {
        look.pick(id);
        load();
        route.set(Route::MyCertificates);
    };
    let acts = Acts {
        on_pdf: Callback::new(move |id: String| {
            if look.saving.get_untracked() {
                return;
            }
            let name = state.with_untracked(|s| match s {
                Load::Ready(l) => l
                    .iter()
                    .find(|c| c.id == id)
                    .map(|c| super::given::pdf_name(&c.now.name, &c.code)),
                _ => None,
            });
            let Some(name) = name else { return };
            look.saving.set(true);
            look.failed.set(None);
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.certificate_file(&s, &id, true).await,
                    Err(code) => Err(code),
                };
                look.saving.set(false);
                match got.and_then(|b| made(&b, "application/pdf").ok_or(ErrorCode::F500)) {
                    Ok(b) => save_blob(&b, &name),
                    Err(code) => look.failed.set(Some(code.as_str().into())),
                }
            });
        }),
        on_picture: Callback::new(move |(id, key): (String, String)| {
            let pictures = look.pictures;
            leptos::task::spawn_local(async move {
                pictures.update(|p| {
                    p.insert(key.clone(), Load::Loading);
                });
                let got = match account.server() {
                    Ok((supa, s)) => supa.certificate_file(&s, &id, false).await,
                    Err(code) => Err(code),
                };
                let shown = got.and_then(|b| bytes_url(&b).ok_or(ErrorCode::F500));
                pictures.update(|p| {
                    p.insert(key, shown.into());
                });
            });
        }),
        on_opened: Callback::new(move |id: String| {
            // Not revealed again, even before the server answers or when it can't be reached.
            state.update(|s| {
                if let Load::Ready(l) = s
                    && let Some(c) = l.iter_mut().find(|c| c.id == id)
                {
                    c.new = false;
                }
            });
            shown.update_value(|s| {
                s.insert(id.clone());
            });
            leptos::task::spawn_local(async move {
                if let Ok((supa, s)) = account.server() {
                    let _ = supa.open_certificate(&s, &id).await;
                }
            });
        }),
        on_feedback: Callback::new(move |(workshop, skip): (String, bool)| {
            let f = look.feedback;
            if f.sending.get_untracked() {
                return;
            }
            // Skipping waits for nothing: the certificate opens at once.
            let answers = (!skip).then(|| f.answers.values.get_untracked());
            f.unsent.set(None);
            f.sending.set(!skip);
            let me = untrack(who);
            leptos::task::spawn_local({
                let workshop = workshop.clone();
                async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.send_feedback(&s, &workshop, answers.as_ref()).await,
                        Err(code) => Err(code),
                    };
                    if skip || untrack(who) != me {
                        return;
                    }
                    f.sending.set(false);
                    match got {
                        // Already answered elsewhere, or no longer asked.
                        Ok(()) | Err(ErrorCode::D409 | ErrorCode::W404) => asked_no_more(&workshop),
                        Err(code) => f.unsent.set(Some(code.as_str().into())),
                    }
                }
            });
            if skip {
                asked_no_more(&workshop);
            }
        }),
        on_retry: Callback::new(move |()| {
            state.set(MyCertificatesState::Loading);
            load();
        }),
        on_back: to_tabs,
    };
    let screen = move |phone: bool| {
        view! { <MyCertificates state=state.into() look=look acts=acts offline=offline phone=phone /> }
            .into_any()
    };
    Section {
        line: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(l) if !l.is_empty() => {
                    Some(with_n(ui.lang.get(), "cc-n-certificates", l.len()))
                }
                _ => None,
            })
        }),
        open: Callback::new(move |()| go(None)),
        open_one: Callback::new(move |id| go(Some(id))),
        picked: look.picked,
        screen: Callback::new(screen),
    }
}
