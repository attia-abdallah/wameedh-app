//! A session's files (P1.15): sent to the club's Drive from the session's editor, shown and
//! played in its text, and to the Drive's trash once no session has them.

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::session_content::{Limits, Sending};

use super::Nav;
use crate::controls::{Got, Sent, TextFiles};
use crate::screens::media::Thumbs;
use crate::screens::session_files::{Going, SessionFiles, not_sent, pdf_pages};
use crate::screens::sessions::{EditState, ListState, SessionsForm};
use crate::screens::video::Originals;
use crate::session::Account;
use crate::shared::drive::send_percent;

/// Bigger than this, a PDF isn't read for its pages.
const READ: f64 = 30_000_000.0;

/// The pictures of sessions' texts, each asked for once.
fn pictures(account: Account) -> (Thumbs, StoredValue<HashSet<String>>) {
    let urls = RwSignal::new(HashMap::<String, String>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let want = Callback::new(move |id: String| {
        if !asked
            .try_update_value(|a| a.insert(id.clone()))
            .unwrap_or(false)
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let still = window()
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten()
                .is_some_and(|m| m.matches());
            let got = match account.server() {
                Ok((supa, s)) => supa.session_picture(&s, &id, still).await.ok(),
                Err(_) => None,
            };
            let url = got
                .and_then(|b| crate::screens::public_profile::bytes_url(&b))
                .unwrap_or_default();
            urls.update(|m| {
                m.insert(id, url);
            });
        });
    });
    (Thumbs { urls, want }, asked)
}

fn originals(account: Account) -> Originals {
    Originals {
        url: Callback::new(
            move |(id, then): (String, Callback<Result<String, ErrorCode>>)| {
                leptos::task::spawn_local(async move {
                    then.try_run(match account.server() {
                        Ok((supa, s)) => supa.session_file(&s, &id).await,
                        Err(code) => Err(code),
                    });
                });
            },
        ),
    }
}

/// What a session's text needs where it is only read (P3.07).
pub(super) fn reader(account: Account) -> TextFiles {
    TextFiles {
        shown: pictures(account).0,
        originals: originals(account),
        send: Callback::new(|_| ()),
        from_link: Callback::new(|_| ()),
        limits: Signal::stored(Limits::default()),
        going: RwSignal::new(0),
        failed: RwSignal::new(None),
    }
}

pub fn start(nav: Nav, sessions: SessionsForm, open: RwSignal<Option<(String, String)>>) {
    let Nav { account, ui, .. } = nav;
    let form = sessions.content;
    let (shown, asked) = pictures(account);
    let urls = shown.urls;
    // One that couldn't be had is asked for again when a session opens again.
    Effect::new(move |_| {
        sessions.editing.track();
        open.track();
        let gone: Vec<String> = urls.with_untracked(|m| {
            m.iter()
                .filter(|(_, u)| u.is_empty())
                .map(|(id, _)| id.clone())
                .collect()
        });
        if !gone.is_empty() {
            asked.update_value(|a| a.retain(|id| !gone.contains(id)));
            urls.update(|m| m.retain(|_, u| !u.is_empty()));
        }
    });

    // The files these sessions had or were sent, each with its workshop.
    let known = StoredValue::new(Vec::<(String, String)>::new());
    // One came that nobody waits for any more.
    let unwanted = RwSignal::new(0u32);
    let came = move |workshop: String, id: &str| {
        known.update_value(|k| k.push((workshop, id.to_string())));
        if sessions.editing.get_untracked().is_none() {
            unwanted.update(|n| *n += 1);
        }
    };
    let number = move || {
        let last = sessions.sessions.with_untracked(Vec::len);
        sessions
            .editing
            .get_untracked()
            .flatten()
            .map_or(last + 1, |i| i + 1)
    };
    let send_one = move |file: web_sys::File, in_text: bool, progress: Callback<u8>| async move {
        let words = |c: ErrorCode| c.as_str().to_string();
        let Some((workshop, _)) = open.get_untracked() else {
            return Err(words(ErrorCode::D503));
        };
        let n = number();
        let (supa, s) = account.server().map_err(words)?;
        let of = Sending {
            workshop: workshop.clone(),
            n,
            name: file.name(),
            mime: file.type_(),
            size: file.size() as u64,
            in_text,
        };
        let url = supa.session_file_link(&s, &of).await.map_err(words)?;
        let sent = send_percent(&url, &file, move |p| {
            progress.try_run(p);
        })
        .await?;
        let id = supa.finish_session_file(&s, &sent).await.map_err(words)?;
        came(workshop, &id);
        Ok::<String, String>(id)
    };
    let send = Callback::new(move |s: Sent| {
        leptos::task::spawn_local(async move {
            let gif = s.file.type_() == "image/gif";
            let got = send_one(s.file.clone(), true, s.progress).await;
            if let Ok(id) = &got
                && s.file.type_().starts_with("image/")
                && let Ok(u) = web_sys::Url::create_object_url_with_blob(&s.file)
            {
                urls.update(|m| {
                    m.insert(id.clone(), u);
                });
            }
            // The page it was sent from may be gone by now.
            s.done.try_run(got.map(|id| (id, gif)));
        });
    });
    let from_link = Callback::new(move |(address, done): (String, Got)| {
        leptos::task::spawn_local(async move {
            let got = match (account.server(), open.get_untracked()) {
                (Ok((supa, s)), Some((workshop, _))) => {
                    let got = supa
                        .session_picture_from(&s, &workshop, number(), &address)
                        .await;
                    if let Ok((id, _)) = &got {
                        came(workshop, id);
                    }
                    got
                }
                (Err(code), _) => Err(code),
                _ => Err(ErrorCode::D503),
            };
            done.try_run(got.map_err(|c| c.as_str().to_string()));
        });
    });
    let attach = Callback::new(move |(key, file): (u32, web_sys::File)| {
        leptos::task::spawn_local(async move {
            let name = file.name();
            let pages = pages_of(&file).await;
            let progress = Callback::new(move |p| {
                form.say(key, |r| r.going = Going::Sending(p));
            });
            match send_one(file, false, progress).await {
                Ok(id) => {
                    form.say(key, |r| {
                        r.of.file = Some(id);
                        r.of.pages = pages;
                        r.going = Going::There;
                    });
                }
                Err(code) => {
                    if form.say(key, |r| r.going = Going::NotSent) {
                        let said = not_sent(ui.lang.get_untracked(), &name, &code);
                        form.failed.set(Some(said));
                    }
                }
            }
        });
    });
    provide_context(SessionFiles {
        text: TextFiles {
            shown,
            originals: originals(account),
            send,
            from_link,
            limits: form.limits.into(),
            going: RwSignal::new(0),
            failed: RwSignal::new(None),
        },
        attach,
    });

    // With no session open and nothing being saved, those no session has go to the trash.
    // The server looks at the saved ones, so nothing in use can go.
    Effect::new(move |_| {
        unwanted.track();
        let at_rest = sessions.editing.with(Option::is_none)
            && sessions.state.get() == ListState::Idle
            && sessions.edit_state.get() != EditState::Saving;
        let has: Vec<String> = sessions.sessions.with(|v| {
            v.iter()
                .flat_map(|s| {
                    let text = s.body.iter().flatten().filter_map(|b| b.file());
                    let files = s.files.iter().flatten().filter_map(|f| f.file.as_deref());
                    text.chain(files).map(str::to_string).collect::<Vec<_>>()
                })
                .collect()
        });
        let Some((workshop, _)) = open.get() else {
            return;
        };
        let unused: Vec<String> = known
            .try_update_value(|k| {
                for id in &has {
                    if !k.iter().any(|(_, x)| x == id) {
                        k.push((workshop.clone(), id.clone()));
                    }
                }
                let mut unused = Vec::new();
                if at_rest {
                    k.retain(|(w, id)| {
                        let goes = *w == workshop && !has.contains(id);
                        if goes {
                            unused.push(id.clone());
                        }
                        !goes
                    });
                }
                unused
            })
            .unwrap_or_default();
        if unused.is_empty() {
            return;
        }
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                let _ = supa.tidy_session_files(&s, &workshop, &unused).await;
            }
        });
    });
}

pub(super) async fn pages_of(file: &web_sys::File) -> Option<u32> {
    if file.type_() != "application/pdf" || file.size() > READ {
        return None;
    }
    let bytes = wasm_bindgen_futures::JsFuture::from(file.array_buffer())
        .await
        .ok()?;
    pdf_pages(&js_sys::Uint8Array::new(&bytes).to_vec())
}
