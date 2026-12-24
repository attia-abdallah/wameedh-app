//! Official papers (P7.07): reading them, the year and the paper open, and the device's copy;
//! adding and changing them, what was answered, and their scans in the club's Drive (P7.08).

use std::collections::{HashMap, HashSet};

use super::{Nav, Screen};
use crate::pdf;
use crate::screens::paper_scans::{Page, Pages, Shots};
use crate::screens::paper_sheets::{Acts, Doing};
use crate::screens::papers::{Look, OfficialPapers, PapersState};
use crate::screens::people::save_blob;
use crate::screens::public_profile::bytes_url;
use crate::screens::shell::Tool;
use crate::screens::video::save_original;
use crate::shared::drive::send_percent;
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::papers::{Paper, Papers};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The paper open now, for its address.
    pub paper_open: RwSignal<Option<String>>,
    /// Opens one, or closes what is open.
    pub open_paper: Callback<Option<String>>,
    pub papers_screen: Screen,
}

pub fn start(nav: Nav, today: Day) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let state = RwSignal::new(PapersState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new(today);
    let doing = Doing::new();
    // Whoever is signed in, for a reminder.
    let me = RwSignal::new(None::<String>);
    // An address's paper, until the papers are read and tell which list it is in.
    let coming = RwSignal::new(None::<String>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    // Pictures of scans, kept while the app is open.
    let urls = RwSignal::new(HashMap::<String, Option<String>>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let shots = Shots {
        urls,
        want: Callback::new(move |key: String| {
            if !asked
                .try_update_value(|a| a.insert(key.clone()))
                .unwrap_or(false)
            {
                return;
            }
            leptos::task::spawn_local(async move {
                let who = untrack(user);
                let (id, large) = match key.strip_prefix("large ") {
                    Some(id) => (id, true),
                    None => (key.as_str(), false),
                };
                let got = match account.server() {
                    Ok((supa, s)) => supa.paper_scan_picture(&s, id, large).await,
                    Err(code) => Err(code),
                };
                if untrack(user) != who {
                    return;
                }
                match got {
                    Ok(b) => {
                        let url = b.and_then(|b| bytes_url(&b));
                        urls.update(|m| {
                            m.insert(key, url);
                        });
                    }
                    // Asked again the next time it is shown.
                    Err(_) => asked.update_value(|a| {
                        a.remove(&key);
                    }),
                }
            });
        }),
    };
    // The Drive may have drawn since the ones it had none for.
    let ask_again = move || {
        let none: Vec<_> = urls.with_untracked(|m| {
            let none = m.iter().filter(|(_, u)| u.is_none());
            none.map(|(k, _)| k.clone()).collect()
        });
        if !none.is_empty() {
            asked.update_value(|a| a.retain(|k| !none.contains(k)));
            urls.update(|m| m.retain(|k, _| !none.contains(k)));
        }
    };

    let read = move || async move {
        let Some(id) = untrack(user) else {
            return false;
        };
        // What is shown stays while a newer copy is read.
        if !state.with_untracked(|b| matches!(b, PapersState::Ready(_))) {
            state.set(PapersState::Loading);
        }
        let got = match account.server() {
            Ok((supa, s)) => supa.papers(&s).await,
            Err(code) => Err(code),
        };
        // Another account signed in meanwhile.
        if untrack(user).as_ref() != Some(&id) {
            return false;
        }
        let key = format!("wameedh.papers.{id}");
        let from_device = got.is_err();
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Papers>(&key).map(|k| k.1))
                .flatten(),
        );
        ask_again();
        state.set(shown);
        !from_device
    };
    let load = move || {
        leptos::task::spawn_local(async move {
            read().await;
        });
        if me.with_untracked(Option::is_none) {
            leptos::task::spawn_local(async move {
                let who = untrack(user);
                let name = match account.profile.get_untracked() {
                    Some(p) => Some(p.full_name),
                    None => match account.server() {
                        Ok((supa, s)) => supa.my_profile(&s).await.ok().map(|p| p.full_name),
                        Err(_) => None,
                    },
                };
                if untrack(user) == who {
                    me.set(name);
                }
            });
        }
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            state.set(PapersState::Loading);
            look.clear(today);
            doing.clear();
            me.set(None);
            asked.set_value(HashSet::new());
            for u in urls
                .try_update(std::mem::take)
                .unwrap_or_default()
                .into_values()
                .flatten()
            {
                let _ = web_sys::Url::revoke_object_url(&u);
            }
        }
        let open = pc_section.get() == "papers" || phone_tool.get() == Some(Tool::OfficialPapers);
        if open && who.is_some() {
            load();
        }
        who
    });
    Effect::new(move |_| {
        if let Some(id) = coming.get()
            && state.with(|b| matches!(b, PapersState::Ready(_)))
        {
            coming.set(None);
            state.with_untracked(|b| {
                if let PapersState::Ready(b) = b {
                    look.land(b, &id);
                }
            });
        }
    });
    let open_paper = Callback::new(move |id: Option<String>| {
        doing.form.open.set(false);
        look.picked.set(id.clone());
        coming.set(id);
    });

    // Scans no paper has: sent for a form that was cancelled, or taken off one.
    let tidy = move |files: Vec<String>| {
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                // What stays behind goes with the next that is sent.
                let _ = supa.tidy_paper_scans(&s, &files).await;
            }
        });
    };
    Effect::new(move |_| {
        if let Some(files) = doing.form.left_over() {
            doing.form.pages.loose.set(Vec::new());
            tidy(files);
        }
    });
    // An answer's are cleared at once: nothing it had before can come back.
    Effect::new(move |_| {
        let files = doing.pages.loose.get();
        if !files.is_empty() {
            doing.pages.loose.set(Vec::new());
            tidy(files);
        }
    });
    let send = move |(pages, page, file): (Pages, Page, web_sys::File)| {
        leptos::task::spawn_local(async move {
            let on_way = async {
                let (supa, s) = account.server().map_err(|c| c.as_str().to_string())?;
                let say = |c: ErrorCode| c.as_str().to_string();
                let url = supa
                    .paper_scan_link(&s, &file.name(), &file.type_(), file.size() as u64)
                    .await
                    .map_err(say)?;
                let progress = move |p| {
                    if pages.has(page) {
                        page.sent.update(|s| s.going = Some(p));
                    }
                };
                let id = send_percent(&url, &file, progress).await?;
                supa.finish_paper_scan(&s, &id).await.map_err(say)
            };
            let got: Result<String, String> = on_way.await;
            // The form is over, or the page was taken off.
            if !pages.has(page) {
                if let Ok(id) = got {
                    tidy(vec![id]);
                }
                return;
            }
            page.sent.update(|s| {
                s.going = None;
                match got {
                    Ok(id) => s.id = Some(id),
                    Err(code) => s.failed = Some(code),
                }
            });
        });
    };

    // Changes what is shown, until the papers are read again.
    let change = move |f: &dyn Fn(&mut Vec<Paper>)| {
        state.update(|b| {
            if let PapersState::Ready(b) = b {
                f(&mut b.papers);
            }
        })
    };
    let save = move |_: ()| {
        let form = doing.form;
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let paper = form.written();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_paper(&s, &paper).await,
                Err(code) => Err(code),
            };
            let id = match got {
                Ok(id) => id,
                Err(code) => {
                    form.saving.set(false);
                    form.failed.set(Some(code.as_str().into()));
                    return;
                }
            };
            // Saved, and the papers couldn't be read again: they show what was written.
            if !read().await {
                change(&|all| {
                    let old = all.iter().position(|p| p.id == id);
                    let old = old.map(|i| all.remove(i)).unwrap_or_else(|| Paper {
                        by: me.get_untracked(),
                        ..Paper::default()
                    });
                    let now = Paper {
                        id: id.clone(),
                        by: old.by,
                        title_name: old.title_name,
                        title_builtin: old.title_builtin,
                        updates: old.updates,
                        ..paper.clone()
                    };
                    all.insert(0, now);
                });
            }
            form.saving.set(false);
            // Gone elsewhere meanwhile, it stays there.
            if form.open.get_untracked() {
                state.with_untracked(|b| {
                    if let PapersState::Ready(b) = b {
                        look.land(b, &id);
                    }
                });
            }
            form.end();
        });
    };
    let update = move |_: ()| {
        let id = doing.of.with_untracked(|p| p.id.clone());
        let (status, body) = (doing.status.get_untracked(), doing.said.get_untracked());
        let scans: Vec<_> = untrack(|| doing.pages.written())
            .into_iter()
            .map(|s| s.id)
            .collect();
        doing.update_saving.set(true);
        doing.update_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.update_paper(&s, &id, status, &body, &scans).await,
                Err(code) => Err(code),
            };
            if got.is_ok() && !read().await {
                change(&|all| {
                    if let Some(p) = all.iter_mut().find(|p| p.id == id) {
                        p.status = Some(status);
                    }
                });
            }
            doing.update_saving.set(false);
            match got {
                Ok(()) => {
                    doing.update_open.set(false);
                    doing.answered();
                }
                Err(code) => doing.update_failed.set(Some(code.as_str().into())),
            }
        });
    };
    let delete = move |_: ()| {
        let id = doing.of.with_untracked(|p| p.id.clone());
        doing.deleting.set(true);
        doing.delete_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_paper(&s, &id).await,
                Err(code) => Err(code),
            };
            doing.deleting.set(false);
            match got {
                // Already gone is what was wanted.
                Ok(()) | Err(ErrorCode::W404) => {
                    doing.delete_open.set(false);
                    if look.picked.with_untracked(|p| p.as_ref() == Some(&id)) {
                        look.picked.set(None);
                    }
                    change(&|all| all.retain(|p| p.id != id));
                    load();
                }
                Err(code) => doing.delete_failed.set(Some(code.as_str().into())),
            }
        });
    };
    let download = move |id: String| {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.paper_scan(&s, &id).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(url) => save_original(&url),
                Err(code) => doing.viewer.failed.set(Some(code.as_str().into())),
            }
        });
    };
    let as_pdf = move |p: Paper| {
        if doing.pdf_going.with_untracked(Option::is_some) {
            return;
        }
        doing.pdf_going.set(Some(p.id.clone()));
        doing.pdf_failed.set(None);
        leptos::task::spawn_local(async move {
            let made = async {
                let (supa, s) = account.server()?;
                let mut pages = Vec::new();
                for scan in &p.scans {
                    let page = supa.paper_scan_picture(&s, &scan.id, true).await?;
                    pages.push(page.ok_or(ErrorCode::F502)?);
                }
                pdf::pictures(&pages).ok_or(ErrorCode::F502)
            };
            let got: Result<Vec<u8>, ErrorCode> = made.await;
            doing.pdf_going.set(None);
            match got {
                Ok(bytes) => save_pdf(&bytes, &p.title),
                Err(code) => doing.pdf_failed.set(Some((p.id, code.as_str().into()))),
            }
        });
    };
    let acts = Acts {
        on_save: Callback::new(save),
        on_send: Callback::new(send),
        on_update: Callback::new(update),
        on_delete: Callback::new(delete),
        on_download: Callback::new(download),
        on_pdf: Callback::new(as_pdf),
        me: me.into(),
    };
    let papers_screen = move |phone: bool| {
        view! {
            <OfficialPapers state=state look=look today=today phone=phone offline=offline
                loaded_at=loaded_at doing=doing acts=acts shots=shots
                on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| phone_tool.set(None)) />
        }
    };
    Section {
        paper_open: look.picked,
        open_paper,
        papers_screen: Callback::new(move |phone| papers_screen(phone).into_any()),
    }
}

fn save_pdf(bytes: &[u8], title: &str) {
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type("application/pdf");
    let parts = js_sys::Array::of1(&js_sys::Uint8Array::from(bytes));
    if let Ok(blob) = web_sys::Blob::new_with_u8_array_sequence_and_options(&parts, &opts) {
        // What a file's name can't have on Windows.
        let name = title.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], " ");
        save_blob(&blob, &format!("{}.pdf", name.trim()));
    }
}
