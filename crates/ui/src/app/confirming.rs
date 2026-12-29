//! A workshop's certificates (P4.02, P4.04): reading them, confirming, holding, adding and
//! withdrawing, the PDFs saved, and the device's copy.

use super::{Nav, Screen};
use crate::screens::certificates_confirm::{Acts, CertificatesConfirm, ConfirmState, Look, Told};
use crate::screens::media_export::{blob, made};
use crate::screens::people::save_blob;
use crate::screens::public_profile::bytes_url;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use crate::zip::{Crc, Zip, clean, unlike};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::given::{Certificates, NewCertificate, Standing};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose certificates are open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub screen: Screen,
}

/// "Sara Meziane W-2026-0142.pdf".
pub fn pdf_name(name: &str, code: &str) -> String {
    clean(&format!("{name} {code}.pdf"))
}

/// The PDFs in one ZIP.
fn zipped(files: Vec<(String, Vec<u8>)>) -> Option<web_sys::Blob> {
    let (mut zip, parts) = (Zip::default(), js_sys::Array::new());
    let mut taken = std::collections::HashSet::new();
    for (name, bytes) in files {
        let mut crc = Crc::new();
        crc.add(&bytes);
        let name = unlike(&mut taken, "", &name);
        let head = zip.file(&name, crc.end(), bytes.len() as u64, None)?;
        parts.push(&js_sys::Uint8Array::from(&head[..]));
        parts.push(&js_sys::Uint8Array::from(&bytes[..]));
    }
    parts.push(&js_sys::Uint8Array::from(&zip.end()?[..]));
    blob(&parts, "application/zip")
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let state = RwSignal::new(ConfirmState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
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
    let find = move |id: &str| {
        state.with_untracked(|s| match s {
            Load::Ready(a) => a.certificates.iter().find(|c| c.id == id).cloned(),
            _ => None,
        })
    };

    let on_decide = Callback::new(move |(ids, to): (Vec<String>, Standing)| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        if ids.is_empty() || look.busy.get_untracked().is_some() {
            return;
        }
        look.busy.set(Some(to));
        look.quiet();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.decide_certificates(&s, &ids, to).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.busy.set(None);
            let confirmed = to == Standing::Confirmed;
            match got {
                Ok(()) => {
                    look.picked.set(None);
                    look.selecting.set(false);
                    look.flipped.update(|f| f.retain(|id| !ids.contains(id)));
                    look.done.set(Some(Told {
                        key: match (confirmed, look.organisers.get_untracked()) {
                            (true, true) => "cc-done-organisers",
                            (true, false) => "cc-done-confirmed",
                            _ => "cc-done-held",
                        },
                        n: ids.len(),
                        ..Told::default()
                    }));
                    read(w).await;
                }
                Err(code) => look.failed(
                    if confirmed {
                        "cc-not-confirmed"
                    } else {
                        "cc-not-saved"
                    },
                    code.as_str().into(),
                ),
            }
        });
    });
    let on_again = Callback::new(move |id: String| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.again_busy.set(true);
        look.quiet();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.send_certificate_again(&s, &id).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            look.again_busy.set(false);
            match got {
                Ok(()) => {
                    look.done.set(Some(Told {
                        key: "cc-done-again",
                        name: find(&id).map(|c| c.now.name).unwrap_or_default(),
                        ..Told::default()
                    }));
                    read(w).await;
                }
                Err(code) => look.failed("cc-not-sent", code.as_str().into()),
            }
        });
    });
    let on_withdraw = Callback::new(move |()| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let form = look.withdraw;
        let (id, name) = form.of.get_untracked();
        let (reason, tell) = (form.reason.get_untracked(), form.tell.get_untracked());
        form.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.withdraw_certificate(&s, &id, reason.trim(), tell)
                        .await
                }
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            form.busy.set(false);
            match got {
                Ok(()) => {
                    form.clear();
                    look.done.set(Some(Told {
                        key: "cc-done-withdrawn",
                        name,
                        ..Told::default()
                    }));
                    read(w).await;
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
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
    // Finding who to add.
    super::finder::answer(account, look.add.finder, move || look.add.open.get());

    let pdf = move |id: String| async move {
        let (supa, s) = account.server()?;
        supa.certificate_file(&s, &id, true).await
    };
    let on_pdf = Callback::new(move |id: String| {
        if look.saving.with_untracked(Option::is_some) {
            return;
        }
        let Some(c) = find(&id) else { return };
        look.saving.set(Some(id.clone()));
        look.quiet();
        leptos::task::spawn_local(async move {
            let got = pdf(id).await;
            look.saving.set(None);
            match got {
                Ok(bytes) => {
                    if let Some(b) = made(&bytes, "application/pdf") {
                        save_blob(&b, &pdf_name(&c.now.name, &c.code));
                    }
                }
                Err(code) => look.failed("cc-pdf-failed", code.as_str().into()),
            }
        });
    });
    // One after the other: each is drawn by the server when it is asked for.
    let on_all = Callback::new(move |()| {
        let (Some(w), Load::Ready(all)) = (open.get_untracked(), state.get_untracked()) else {
            return;
        };
        if look.zipping.with_untracked(Option::is_some) {
            return;
        }
        let wanted: Vec<_> = all
            .certificates
            .into_iter()
            .filter(|c| c.state != Standing::Withdrawn)
            .collect();
        let n = wanted.len();
        look.quiet();
        look.zipping.set(Some((0, n)));
        leptos::task::spawn_local(async move {
            let mut files = Vec::with_capacity(n);
            for c in wanted {
                let got = pdf(c.id).await;
                // Left meanwhile: nothing is saved behind their back.
                if !is_open(&w) || look.zipping.with_untracked(Option::is_none) {
                    return;
                }
                match got {
                    Ok(bytes) => files.push((pdf_name(&c.now.name, &c.code), bytes)),
                    Err(code) => {
                        look.zipping.set(None);
                        look.failed("cc-pdfs-failed", code.as_str().into());
                        return;
                    }
                }
                look.zipping.set(Some((files.len(), n)));
            }
            look.zipping.set(None);
            match zipped(files) {
                Some(b) => save_blob(&b, &clean(&format!("{}.zip", all.name))),
                None => look.failed("cc-pdfs-failed", "F-500".into()),
            }
        });
    });
    let on_picture = Callback::new(move |(id, key): (String, String)| {
        let pictures = look.pictures;
        // The page is being drawn: what it shows changes a moment later.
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
    });

    let acts = Acts {
        on_decide,
        on_again,
        on_withdraw,
        on_add,
        on_pdf,
        on_all,
        on_picture,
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
