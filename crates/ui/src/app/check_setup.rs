//! What a certificate's check page shows (P4.08): reading it, saving the workshop's part and
//! the person's, and sending the files that are added.

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::check_pages::CheckFile;

use super::certificate_one::One;
use super::session_files::pages_of;
use super::{Nav, Screen};
use crate::addresses::Change;
use crate::screens::check_setup::{Acts, CheckSetup, CheckSetupPage, ONE, WHOLE};
use crate::screens::session_files::{ContentForm, Going, not_sent};
use crate::session::Account;
use crate::shared::drive::send_percent;
use crate::shared::load::Load;

/// Sends one; its id, and how many pages it has.
pub(super) async fn send(
    account: Account,
    workshop: Option<String>,
    file: &web_sys::File,
    progress: impl Fn(u8) + 'static,
) -> Result<(String, Option<u32>), String> {
    let words = |c: ErrorCode| c.as_str().to_string();
    let pages = pages_of(file).await;
    let (supa, s) = account.server().map_err(words)?;
    let of = CheckFile {
        workshop,
        name: file.name(),
        mime: file.type_(),
        size: file.size() as u64,
    };
    let url = supa.check_file_link(&s, &of).await.map_err(words)?;
    let sent = send_percent(&url, file, progress).await?;
    let id = supa.finish_check_file(&s, &sent).await.map_err(words)?;
    Ok((id, pages))
}

/// Those no page has any more go to the trash; the server looks, so nothing in use can go.
pub(super) fn tidy(account: Account, workshop: Option<String>, files: Vec<String>) {
    if files.is_empty() {
        return;
    }
    leptos::task::spawn_local(async move {
        if let Ok((supa, s)) = account.server() {
            let _ = supa.tidy_check_files(&s, workshop.as_deref(), &files).await;
        }
    });
}

pub fn start(nav: Nav, open: RwSignal<Option<One>>, close: Callback<()>) -> Screen {
    let Nav {
        account, offline, ..
    } = nav;
    let ui = expect_context::<crate::app::Ui>();
    let form = CheckSetup::new();
    let turn = StoredValue::new(0_u32);
    // What was sent since it opened and the workshop it was for.
    let sent = StoredValue::new((None::<String>, Vec::<String>::new()));
    let at = Memo::new(move |_| {
        open.with(|o| {
            o.as_ref()
                .filter(|o| o.change == Change::CheckPage)
                .map(|o| o.id.clone())
        })
    });
    let load = move || {
        let Some(id) = at.get_untracked() else {
            return;
        };
        turn.update_value(|t| *t += 1);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.check_page_setup(&s, &id).await,
                Err(code) => Err(code),
            };
            if turn.get_value() != now {
                return;
            }
            match got {
                Ok(s) => {
                    let of = s.workshop.as_ref().map(|w| w.id.clone());
                    sent.update_value(|v| v.0 = of);
                    form.show(s);
                }
                Err(code) => form.state.set(Load::Error(code.as_str().into())),
            }
        });
    };
    let leave = move || {
        let (w, files) = sent.try_update_value(std::mem::take).unwrap_or_default();
        tidy(account, w, files);
    };
    Effect::new(move |_| {
        at.track();
        untrack(|| {
            turn.update_value(|t| *t += 1);
            leave();
            form.state.set(Load::Loading);
            form.part.set(ONE.into());
            form.saved.set(None);
            form.failed.set(None);
            form.saving.set(false);
            load();
        });
    });
    // Online again, it is read again, unless something was changed meanwhile.
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now && untrack(|| form.changed()) == (false, false) {
            load();
        }
        now
    });

    let on_save = Callback::new(move |()| {
        let Some(s) = untrack(|| form.setup()) else {
            return;
        };
        let (whole, one) = untrack(|| form.changed());
        let (page, Some(own)) = untrack(|| (form.whole(), form.own())) else {
            return;
        };
        if form.saving.get_untracked() || !(whole || one) {
            return;
        }
        form.failed.set(None);
        form.saved.set(None);
        form.saving.set(true);
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let work = async {
                let (supa, token) = account.server()?;
                if let Some(w) = s.workshop.as_ref().filter(|_| whole) {
                    supa.save_check_page(&token, &w.id, &page).await?;
                }
                if let Some(o) = s.one.as_ref().filter(|_| one) {
                    supa.save_certificate_check(&token, &o.id, &own).await?;
                }
                Ok::<(), ErrorCode>(())
            };
            let got = work.await;
            if turn.get_value() != now {
                return;
            }
            form.saving.set(false);
            match got {
                Ok(()) => {
                    // What was taken off, for the trash.
                    let had = |v: &[wameedh_supa::session_content::Attached]| {
                        v.iter().filter_map(|f| f.file.clone()).collect::<Vec<_>>()
                    };
                    let mut gone = s.whole.as_ref().map(|w| had(&w.files)).unwrap_or_default();
                    gone.extend(s.one.as_ref().map(|o| had(&o.files)).unwrap_or_default());
                    gone.extend(sent.with_value(|v| v.1.clone()));
                    let kept = [had(&page.files), had(&own.files)].concat();
                    gone.retain(|f| !kept.contains(f));
                    sent.update_value(|v| v.1.clear());
                    tidy(account, s.workshop.as_ref().map(|w| w.id.clone()), gone);
                    let mut next = s;
                    if next.whole.is_some() {
                        next.whole = Some(page);
                    }
                    if let Some(o) = next.one.as_mut() {
                        (o.text, o.repo, o.picked, o.files) =
                            (own.text, own.repo, own.picked, own.files);
                    }
                    form.show(next);
                    let part = if one { ONE } else { WHOLE };
                    form.saved.set(Some(part.into()));
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let on_file = Callback::new(move |(everyone, key, file): (bool, u32, web_sys::File)| {
        let to: ContentForm = if everyone { form.files } else { form.own_files };
        let of = sent.with_value(|v| v.0.clone());
        let now = turn.get_value();
        leptos::task::spawn_local(async move {
            let progress = move |p| {
                to.say(key, |r| r.going = Going::Sending(p));
            };
            match send(account, of.clone(), &file, progress).await {
                Ok((id, pages)) => {
                    let took = turn.get_value() == now
                        && to.say(key, |r| {
                            r.of.file = Some(id.clone());
                            r.of.pages = pages;
                            r.going = Going::There;
                        });
                    if took {
                        sent.update_value(|v| v.1.push(id));
                    } else {
                        // The page was closed meanwhile.
                        tidy(account, of, vec![id]);
                    }
                }
                Err(code) => {
                    if to.say(key, |r| r.going = Going::NotSent) {
                        let said = not_sent(ui.lang.get_untracked(), &file.name(), &code);
                        to.failed.set(Some(said));
                    }
                }
            }
        });
    });
    let acts = Acts {
        on_save,
        on_file,
        on_back: close,
        on_retry: Callback::new(move |()| {
            form.state.set(Load::Loading);
            load();
        }),
    };
    Screen::new(move |phone| {
        view! { <CheckSetupPage form=form acts=acts offline=offline phone=phone /> }.into_any()
    })
}
