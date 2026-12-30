//! What is done with the certificates of a list, a workshop's (P4.02) or the club's (P4.10):
//! confirming, holding, sending again, withdrawing, and the PDFs.

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::given::{Certificate, Standing};

use crate::screens::certificate_person::PersonActs;
use crate::screens::certificates_confirm::{Look, Told, Whose};
use crate::screens::media_export::{blob, made};
use crate::screens::people::save_blob;
use crate::screens::public_profile::bytes_url;
use crate::session::Account;
use crate::shared::load::Load;
use crate::zip::{Crc, Zip, clean, unlike};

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

#[derive(Clone, Copy)]
pub(super) struct Work {
    pub account: Account,
    pub look: Look,
    pub find: Callback<String, Option<Certificate>>,
    pub reread: Callback<()>,
    /// Another list was opened when it has changed: what comes back then is for nobody.
    pub turn: StoredValue<u32>,
}

impl Work {
    pub fn person(
        self,
        on_fit: Callback<String>,
        on_edit: Callback<String>,
        on_check: Callback<String>,
    ) -> PersonActs {
        PersonActs {
            on_decide: self.decide(),
            on_again: self.again(),
            on_pdf: self.pdf(),
            on_picture: self.picture(),
            on_fit,
            on_edit,
            on_check,
        }
    }

    async fn file(self, id: &str, printed: bool) -> Result<Vec<u8>, ErrorCode> {
        let (supa, s) = self.account.server()?;
        supa.certificate_file(&s, id, printed).await
    }

    fn decide(self) -> Callback<(Vec<String>, Standing)> {
        let look = self.look;
        Callback::new(move |(ids, to): (Vec<String>, Standing)| {
            if ids.is_empty() || look.busy.get_untracked().is_some() {
                return;
            }
            look.busy.set(Some(to));
            look.quiet();
            let now = self.turn.get_value();
            leptos::task::spawn_local(async move {
                let got = match self.account.server() {
                    Ok((supa, s)) => supa.decide_certificates(&s, &ids, to).await,
                    Err(code) => Err(code),
                };
                if self.turn.get_value() != now {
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
                            key: match (confirmed, look.whose.get_untracked()) {
                                (true, Whose::Teams) => "cc-done-teams",
                                (true, Whose::Organisers) => "cc-done-organisers",
                                (true, Whose::People) => "cc-done-confirmed",
                                _ => "cc-done-held",
                            },
                            n: ids.len(),
                            ..Told::default()
                        }));
                        self.reread.run(());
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
        })
    }

    fn again(self) -> Callback<String> {
        let look = self.look;
        Callback::new(move |id: String| {
            look.again_busy.set(true);
            look.quiet();
            let now = self.turn.get_value();
            leptos::task::spawn_local(async move {
                let got = match self.account.server() {
                    Ok((supa, s)) => supa.send_certificate_again(&s, &id).await,
                    Err(code) => Err(code),
                };
                if self.turn.get_value() != now {
                    return;
                }
                look.again_busy.set(false);
                match got {
                    Ok(()) => {
                        look.done.set(Some(Told {
                            key: "cc-done-again",
                            name: self.find.run(id).map(|c| c.now.name).unwrap_or_default(),
                            ..Told::default()
                        }));
                        self.reread.run(());
                    }
                    Err(code) => look.failed("cc-not-sent", code.as_str().into()),
                }
            });
        })
    }

    pub fn withdraw(self) -> Callback<()> {
        let look = self.look;
        Callback::new(move |()| {
            let form = look.withdraw;
            let (id, name) = form.of.get_untracked();
            let (reason, tell) = (form.reason.get_untracked(), form.tell.get_untracked());
            form.busy.set(true);
            let now = self.turn.get_value();
            leptos::task::spawn_local(async move {
                let got = match self.account.server() {
                    Ok((supa, s)) => {
                        supa.withdraw_certificate(&s, &id, reason.trim(), tell)
                            .await
                    }
                    Err(code) => Err(code),
                };
                if self.turn.get_value() != now {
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
                        self.reread.run(());
                    }
                    Err(code) => form.failed.set(Some(code.as_str().into())),
                }
            });
        })
    }

    fn pdf(self) -> Callback<String> {
        let look = self.look;
        Callback::new(move |id: String| {
            if look.saving.with_untracked(Option::is_some) {
                return;
            }
            let Some(c) = self.find.run(id.clone()) else {
                return;
            };
            look.saving.set(Some(id.clone()));
            look.quiet();
            leptos::task::spawn_local(async move {
                let got = self.file(&id, true).await;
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
        })
    }

    /// Every PDF of these in one ZIP, one after the other: each is drawn by the server when it
    /// is asked for. Those withdrawn stay out.
    pub fn zip(self, all: Vec<Certificate>, name: String) {
        let look = self.look;
        if look.zipping.with_untracked(Option::is_some) {
            return;
        }
        let wanted: Vec<_> = all
            .into_iter()
            .filter(|c| c.state != Standing::Withdrawn)
            .collect();
        let n = wanted.len();
        look.quiet();
        look.zipping.set(Some((0, n)));
        let now = self.turn.get_value();
        leptos::task::spawn_local(async move {
            let mut files = Vec::with_capacity(n);
            for c in wanted {
                let got = self.file(&c.id, true).await;
                // Left meanwhile: nothing is saved behind their back.
                if self.turn.get_value() != now || look.zipping.with_untracked(Option::is_none) {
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
                Some(b) => save_blob(&b, &clean(&format!("{name}.zip"))),
                None => look.failed("cc-pdfs-failed", "F-500".into()),
            }
        });
    }

    fn picture(self) -> Callback<(String, String)> {
        let pictures = self.look.pictures;
        Callback::new(move |(id, key): (String, String)| {
            // The page is being drawn: what it shows changes a moment later.
            leptos::task::spawn_local(async move {
                pictures.update(|p| {
                    p.insert(key.clone(), Load::Loading);
                });
                let got = self.file(&id, false).await;
                let shown = got.and_then(|b| bytes_url(&b).ok_or(ErrorCode::F500));
                pictures.update(|p| {
                    p.insert(key, shown.into());
                });
            });
        })
    }
}
