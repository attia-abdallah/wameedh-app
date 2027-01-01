//! News (P6.23): the posts, the page that writes one and what it sends to the club's Drive.

use std::collections::{HashMap, HashSet};

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::learning::Whose;
use wameedh_supa::news::Post;

use super::workshop_task_files::{SentNow, send, tidy};
use super::{Nav, Screen};
use crate::controls::{Got, Sent, TextFiles};
use crate::icons::{Icon, IconView};
use crate::screens::club::ClubPage;
use crate::screens::logistics_words::new_id;
use crate::screens::media::Thumbs;
use crate::screens::news::{News, NewsActs, NewsForm, NewsFormPage, NewsState};
use crate::screens::task_words::say;
use crate::screens::tickets::today;
use crate::screens::video::Originals;
use crate::session::{Account, supa};
use crate::shared::kept::kept_when;
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;
use crate::shared::undo::after_undo;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub load: Callback<()>,
    /// A post is being written.
    pub writing: RwSignal<bool>,
    /// The one that is open.
    pub one: RwSignal<Option<String>>,
    pub screen: Screen,
}

/// The pictures of the posts, a visitor's too.
fn pictures(account: Account) -> Thumbs {
    let urls = RwSignal::new(HashMap::<String, String>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let want = Callback::new(move |id: String| {
        let there = urls.with_untracked(|u| u.contains_key(&id));
        if there
            || !asked
                .try_update_value(|a| a.insert(id.clone()))
                .unwrap_or(false)
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let session = account.session.get_untracked();
            let got = match supa() {
                Some(supa) => supa.news_picture(session.as_ref(), &id).await.ok(),
                None => None,
            };
            match got.and_then(|b| crate::screens::public_profile::bytes_url(&b)) {
                Some(u) => urls.update(|m| {
                    m.insert(id, u);
                }),
                // Asked again the next time it shows.
                None => asked.update_value(|a| {
                    a.remove(&id);
                }),
            }
        });
    });
    Thumbs { urls, want }
}

pub fn start(nav: Nav, club: RwSignal<ClubPage>) -> Section {
    let Nav {
        account,
        offline,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(NewsState::Loading);
    let at = RwSignal::new(None::<String>);
    let one = RwSignal::new(None::<String>);
    let posted = RwSignal::new(None::<(String, bool)>);
    let form = NewsForm::new();
    let sent = SentNow::new();
    let whose = move || {
        account.session.with_untracked(|s| {
            s.as_ref()
                .map_or_else(|| "visitor".to_string(), |s| s.user.id.clone())
        })
    };
    let load = Callback::new(move |()| {
        let who = whose();
        super::club_home::read(account, state, at, "news", who, whose, async |supa, s| {
            supa.news_page(s.as_ref()).await
        });
    });
    // The day it was read too, when it is the kept copy that shows.
    Effect::new(move |_| {
        if at.get().is_some_and(|a| !a.contains(' '))
            && let Some(when) = kept_when(&format!("wameedh.news.{}", whose()))
        {
            at.set(Some(when));
        }
    });

    // Its files --------------------------------------------------------------------------
    let shown = pictures(account);
    let of = move |id: &str| (Whose::News, id.to_string());
    // Sends one for the post being written; one that comes once it is closed goes to the trash.
    let send_one = move |file: web_sys::File, progress: Callback<u8>| async move {
        let id = form.id.get_untracked();
        let got = send(account, of(&id), None, &file, move |p| {
            progress.try_run(p);
        })
        .await?;
        let it = got.file.unwrap_or_default();
        if !(form.open.get_untracked() && form.id.with_untracked(|now| *now == id)) {
            tidy(account, of(&id), vec![it]);
            return Err(ErrorCode::F500.as_str().to_string());
        }
        sent.add(it.clone());
        if file.type_().starts_with("image/")
            && let Ok(u) = web_sys::Url::create_object_url_with_blob(&file)
        {
            shown.urls.update(|m| {
                m.insert(it.clone(), u);
            });
        }
        Ok::<String, String>(it)
    };
    let originals = Originals {
        url: Callback::new(
            move |(id, then): (String, Callback<Result<String, ErrorCode>>)| {
                leptos::task::spawn_local(async move {
                    let session = account.session.get_untracked();
                    then.try_run(match supa() {
                        Some(supa) => {
                            supa.workshop_task_file(session.as_ref(), Whose::News, &id)
                                .await
                        }
                        None => Err(ErrorCode::D503),
                    });
                });
            },
        ),
    };
    let files = TextFiles {
        shown,
        originals,
        send: Callback::new(move |s: Sent| {
            leptos::task::spawn_local(async move {
                let gif = s.file.type_() == "image/gif";
                let got = send_one(s.file.clone(), s.progress).await;
                s.done.try_run(got.map(|id| (id, gif)));
            });
        }),
        from_link: Callback::new(move |(address, done): (String, Got)| {
            leptos::task::spawn_local(async move {
                let id = form.id.get_untracked();
                let got = match account.server() {
                    Ok((supa, s)) => supa.news_picture_from(&s, &id, &address).await,
                    Err(code) => Err(code),
                };
                if let Ok((file, _)) = &got {
                    sent.add(file.clone());
                }
                done.try_run(got.map_err(|c| c.as_str().to_string()));
            });
        }),
        limits: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(p) => p.limits,
                _ => Default::default(),
            })
        }),
        going: RwSignal::new(0),
        failed: RwSignal::new(None),
    };
    let on_picture = Callback::new(move |file: web_sys::File| {
        form.picture_failed.set(None);
        if !file.type_().starts_with("image/") {
            return form.picture_failed.set(Some("F-415".into()));
        }
        form.coming.set(Some(0));
        let id = form.id.get_untracked();
        leptos::task::spawn_local(async move {
            let progress = Callback::new(move |p| form.coming.set(Some(p)));
            let got = send_one(file, progress).await;
            // Another one is open by now.
            if !form.open.get_untracked() || form.id.with_untracked(|now| *now != id) {
                return;
            }
            form.coming.set(None);
            match got {
                Ok(it) => form.picture.set(Some(it)),
                Err(code) => form.picture_failed.set(Some(code)),
            }
        });
    });
    // Once it closes, what the post hasn't goes to the trash; the server looks at what is saved.
    Effect::new(move |was: Option<bool>| {
        let open = form.open.get();
        if was == Some(true) && !open {
            tidy(account, of(&form.id.get_untracked()), sent.take());
        }
        open
    });

    // Posting ----------------------------------------------------------------------------
    let save = Callback::new(move |()| {
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let post = untrack(|| form.written());
        let new = !form.there.get_untracked();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_news(&s, &post).await,
                Err(code) => Err(code),
            };
            form.saving.set(false);
            match got {
                Ok(()) => {
                    // What it had and has no more.
                    for f in form.dropped(&post) {
                        sent.add(f);
                    }
                    form.open.set(false);
                    state.update(|s| {
                        if let Load::Ready(p) = s {
                            let mut post = post.clone();
                            if new {
                                post.day = today();
                                p.posts.retain(|x| x.id != post.id);
                                p.posts.insert(0, post);
                            } else if let Some(x) = p.posts.iter_mut().find(|x| x.id == post.id) {
                                *x = post;
                            }
                        }
                    });
                    if new {
                        one.set(None);
                        posted.set(Some((post.id, post.see.as_deref() == Some("anyone"))));
                    }
                    load.run(());
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
    });

    // Deleting, with its Undo ------------------------------------------------------------
    let gone = RwSignal::new(None::<Post>);
    let not_gone = RwSignal::new(None::<String>);
    let delete = Callback::new(move |post: Post| {
        // The one before it isn't waited for any more.
        let drop = move |id: String| {
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.delete_news(&s, &id).await,
                    Err(code) => Err(code),
                };
                match got {
                    // Already gone is what was wanted.
                    Ok(()) | Err(ErrorCode::W404) => state.update(|s| {
                        if let Load::Ready(p) = s {
                            p.posts.retain(|x| x.id != id);
                        }
                    }),
                    Err(code) => not_gone.set(Some(code.as_str().into())),
                }
                if gone.with_untracked(|g| g.as_ref().is_some_and(|g| g.id == id)) {
                    gone.set(None);
                }
            });
        };
        if let Some(before) = gone.get_untracked() {
            drop(before.id);
        }
        not_gone.set(None);
        posted.set(None);
        one.set(None);
        let id = post.id.clone();
        gone.set(Some(post));
        let still = id.clone();
        after_undo(
            move || gone.with_untracked(|g| g.as_ref().is_some_and(|g| g.id == still)),
            move || drop(id),
        );
    });
    let seen = Memo::new(move |_| {
        let hidden = gone.get().map(|g| g.id);
        state.with(|s| match s {
            Load::Ready(p) => {
                let mut p = p.clone();
                p.posts.retain(|x| Some(&x.id) != hidden.as_ref());
                Load::Ready(p)
            }
            Load::Loading => Load::Loading,
            Load::Error(c) => Load::Error(c.clone()),
        })
    });
    let note = move || {
        let lang = ui.lang.get();
        if let Some(code) = not_gone.get() {
            return crate::screens::ticket::failure(lang, "ach-not-deleted", Some(code))
                .map(IntoAny::into_any);
        }
        gone.get().map(|p| {
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>{say(lang, "ach-deleted", [("name", p.title)])} " "
                        <button type="button" class="link-button t-label" on:click=move |_| gone.set(None)>{crate::i18n::t(lang, "settings-undo", None)}</button>
                    </span>
                </p>
            }
            .into_any()
        })
    };
    // Another page of Club, or another section: the next time, the front page again.
    Effect::new(move |_| {
        if club.get() != ClubPage::News {
            one.set(None);
            posted.set(None);
            not_gone.set(None);
        }
    });

    let acts = NewsActs {
        back: Callback::new(move |()| club.set(ClubPage::List)),
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load.run(());
        }),
        write: Callback::new(move |p: Option<Post>| {
            files.failed.set(None);
            files.going.set(0);
            form.start(p, new_id());
        }),
        delete,
    };
    let screen = move |phone: bool| {
        (move || {
            if !form.open.get() {
                return view! {
                    <News state=seen loaded_at=at open=one posted=posted note=ViewFn::from(note) files=files today=today()
                        phone=phone offline=offline acts=acts />
                }
                .into_any();
            }
            let changed = Signal::derive(move || form.changed());
            let leaving = Leaving::page(form.open, changed, form.saving.into());
            let said =
                move |k: &'static str| Signal::derive(move || crate::i18n::t(ui.lang.get(), k, None));
            let page = view! {
                <NewsFormPage form=form files=files phone=phone offline=offline on_save=save on_back=leaving.close() on_picture=on_picture />
                <LeaveQuestion leaving=leaving title=said("rce-leave") stay=said("rce-stay") />
            };
            if phone {
                page.into_any()
            } else {
                view! { <div class="pj pc-main pj-pc">{page}</div> }.into_any()
            }
        })
        .into_any()
    };
    Section {
        load,
        writing: form.open,
        one,
        screen: Callback::new(screen),
    }
}
