//! Media (phase 5): the albums, All, Hidden, a picture, review, upload, search and export.

use super::finder::answer;
use super::folders::{self, as_album};
use super::people;
use super::settings;
use super::workshops;
use super::{Nav, Screen};
use crate::screens::deleting::{DeletedPictures, Deleting};
use crate::screens::from_media::{FromMedia, Taken, picture_file};
use crate::screens::guest_names::{GuestNames, NamesNote, NamesState};
use crate::screens::media::{
    AlbumScreen, AlbumState, AllPictures, AllState, HiddenPictures, HiddenState, MediaHomeScreen,
    MediaState, MediaTools, MediaView, Thumbs, album_names,
};
use crate::screens::media_export::{ExportOf, Exporting};
use crate::screens::media_search::{FoundState, PictureResults};
use crate::screens::no_posts::{Finder, NoPostsChange, NoPostsNote, NoPostsScreen, NoPostsState};
use crate::screens::picture::{PictureScreen, PictureState, Pictures, Said, write};
use crate::screens::review::{Mark, ReviewScreen, ReviewState, Reviews};
use crate::screens::shell::Tool;
use crate::screens::tagged_person::Wishes;
use crate::screens::tagging::{Tag, TagAnswer, Tagging};
use crate::screens::upload_media::{FormState, Step, UploadMedia, Uploads};
use crate::screens::video::Originals;
use crate::screens::workshop_management::DeleteStep;
use crate::screens::workshop_page::{PageAlbum, PageState as WpgState};
use crate::shared::kept::shown_or_kept;
use crate::shared::undo::after_undo;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub ex: crate::screens::media_export::Exporting,
    pub ex_start: Callback<()>,
    pub fd_leave: Callback<()>,
    /// Folders is open (P5.15): the list, or the folder in `md_open`.
    pub fd_open: RwSignal<bool>,
    pub md_one: Screen,
    pub md_open: RwSignal<Option<wameedh_supa::media::AlbumCard>>,
    pub md_phone_open: Memo<bool>,
    pub md_pick: Callback<wameedh_supa::media::AlbumCard>,
    pub md_state: RwSignal<crate::screens::media::MediaState>,
    pub md_thumbs: crate::screens::media::Thumbs,
    pub md_view: RwSignal<crate::screens::media::MediaView>,
    pub media_pc: Callback<(), AnyView>,
    pub media_phone: Callback<(), AnyView>,
    pub ms: crate::screens::media_search::PictureSearch,
    pub ms_open: Callback<(String, Vec<String>)>,
    pub ms_retry: Callback<()>,
    pub mu_open: RwSignal<bool>,
    pub mu_screen: Screen,
    pub open_mu: Callback<()>,
    pub open_rv: Callback<(Option<String>, Option<String>)>,
    pub pi: crate::screens::picture::Pictures,
    pub pi_screen: Screen,
    /// The picture opened from somewhere else, whose way back is its own.
    pub pi_from: Callback<(bool, Callback<()>), AnyView>,
    pub rv_open: RwSignal<Option<(Option<String>, Option<String>)>>,
    pub rv_screen: Screen,
    pub show_pi: Callback<String>,
    pub wpg_album_open: Memo<bool>,
    pub wpg_album_screen: Screen,
}

pub fn start(
    nav: Nav,
    workshops: workshops::Section,
    people: people::Section,
    settings: settings::Section,
) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        phone_tool,
        ui,
        ..
    } = nav;
    let workshops::Section {
        wh_today,
        wpg_album,
        wpg_state,
        ..
    } = workshops;
    let people::Section { open_person, .. } = people;
    let settings::Section {
        md_limits,
        open_md_limits,
        ul_screen,
        ..
    } = settings;
    let np_state = RwSignal::new(NoPostsState::Loading);
    let np_note = RwSignal::new(None::<NoPostsNote>);
    let np_busy = RwSignal::new(false);
    let np_finder = Finder::new();
    let np_open = RwSignal::new(false);
    // Tags to confirm, too; and Hidden chosen instead of the albums.
    let gn_open = RwSignal::new(false);
    let md_view = RwSignal::new(crate::screens::media::MediaView::Albums);
    // One page behind the ⋯ menu at a time; on PC beside the albums, until something in the
    // list is chosen.
    let pane_open = Signal::derive(move || np_open.get() || md_limits.get() || gn_open.get());
    let leave_panes = move || {
        for open in [np_open, md_limits, gn_open] {
            if open.get_untracked() {
                open.set(false);
            }
        }
    };
    let load_np = move || {
        account.read(np_state, async move |supa, s| supa.no_posts_list(&s).await);
    };
    // The searches: whom to add to the list, who is on a picture, who a guest meant.
    let tg_finder = Finder::new();
    let gn_finder = Finder::new();
    let ms = crate::screens::media_search::PictureSearch::new();
    // The searches answer what was typed; searching pictures by person has its own power (R91).
    for finder in [np_finder, tg_finder, gn_finder] {
        answer(account, finder, || true);
    }
    answer(account, ms.finder, move || {
        account.powers.with(|p| p.sees("search_by_person"))
    });
    let np_save = Callback::new(move |(id, on, why): NoPostsChange| {
        np_busy.set(true);
        np_note.set(None);
        let name = np_finder
            .found
            .get_untracked()
            .into_iter()
            .find(|p| p.id == id)
            .map(|p| p.name);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                np_note.set(Some(NoPostsNote::Failed("D-503".into())));
                np_busy.set(false);
                return;
            };
            match supa.set_no_posts(&s, &id, on, &why).await {
                Ok(()) => {
                    np_note.set(name.filter(|_| on).map(NoPostsNote::Added));
                    if let Ok(list) = supa.no_posts_list(&s).await {
                        np_state.set(NoPostsState::Ready(list));
                    }
                }
                Err(code) => np_note.set(Some(NoPostsNote::Failed(code.as_str().into()))),
            }
            np_busy.set(false);
        });
    });
    let np_opens_pages = Signal::derive(move || account.powers.with(|p| p.sees("people")));
    let np_open_page = Callback::new(move |id: String| {
        if pc.get_untracked() {
            pc_section.set("people");
        } else {
            phone_tool.set(Some(Tool::People));
        }
        open_person.run(id);
    });
    let np_screen = move |phone: bool| {
        view! {
            <NoPostsScreen state=np_state note=np_note finder=np_finder phone=phone
                opens_pages=np_opens_pages.get_untracked() busy=np_busy on_save=np_save
                on_open_page=np_open_page
                on_retry=Callback::new(move |_| { np_state.set(NoPostsState::Loading); load_np() })
                on_back=Callback::new(move |_| np_open.set(false)) />
        }
    };
    let md_state = RwSignal::new(MediaState::Loading);
    let md_album = RwSignal::new(AlbumState::Loading);
    let md_session = RwSignal::new(None::<String>);
    let md_filter = crate::screens::media_filter::Filter::new();
    let rv_filter = crate::screens::media_filter::Filter::new();
    let al_state = RwSignal::new(AllState::Loading);
    let al_filter = crate::screens::media_filter::Filter::new();
    // The open album, as the list knows it.
    let md_open = RwSignal::new(None::<wameedh_supa::media::AlbumCard>);
    let md_no_posts = Signal::derive(move || {
        np_state.with(|s| match s {
            NoPostsState::Ready(list) => Some(list.len() as u32),
            _ => None,
        })
    });
    let fd_open = RwSignal::new(false);
    let md_asked = StoredValue::new(std::collections::HashSet::<String>::new());
    let md_urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let md_thumbs = Thumbs {
        urls: md_urls,
        want: Callback::new(move |id: String| {
            // The strip and the album show the same picture: it is asked for once.
            if !md_asked
                .try_update_value(|a| a.insert(id.clone()))
                .unwrap_or(false)
            {
                return;
            }
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.media_thumb(&s, &id).await.ok(),
                    _ => None,
                };
                let url = got.and_then(|b| crate::screens::public_profile::bytes_url(&b));
                match url {
                    Some(u) => md_urls.update(|m| {
                        m.insert(id, u);
                    }),
                    // Asked again the next time it comes into view.
                    None => md_asked.update_value(|a| {
                        a.remove(&id);
                    }),
                }
            });
        }),
    };
    // Another account on this device starts with none of the last one's pictures.
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            for u in md_urls.get_untracked().values() {
                let _ = web_sys::Url::revoke_object_url(u);
            }
            md_urls.set(Default::default());
            md_asked.set_value(Default::default());
            md_open.set(None);
            al_state.set(AllState::Loading);
            al_filter.clear();
            ms.clear();
            ms.places.set(None);
            md_state.set(MediaState::Loading);
            np_state.set(NoPostsState::Loading);
        }
        who
    });
    let load_album = move |id: String| {
        leptos::task::spawn_local(async move {
            use wameedh_core::error::ErrorCode;
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let key = format!("wameedh.album.{}.{id}", s.user.id);
            let got = match crate::session::supa() {
                Some(supa) => supa.media_album(&s, &id).await,
                None => Err(ErrorCode::D503),
            };
            // Stale: another album was opened while this one loaded.
            if md_open.with_untracked(|o| o.as_ref().is_none_or(|o| o.id != id)) {
                return;
            }
            md_album.set(shown_or_kept(got, &key));
        });
    };
    // P5.16 All. What is already shown stays while it is read again.
    let load_al = move || {
        leptos::task::spawn_local(async move {
            let who = |s: &wameedh_supa::auth::Session| s.user.id.clone();
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let got = match crate::session::supa() {
                Some(supa) => supa.media_all(&s).await,
                None => Err(wameedh_core::ErrorCode::D503),
            };
            if account
                .session
                .with_untracked(|now| now.as_ref().map(who) != Some(who(&s)))
            {
                return;
            }
            match got {
                Ok(v) => al_state.set(AllState::Ready(v)),
                Err(_) if al_state.with_untracked(|a| matches!(a, AllState::Ready(_))) => {}
                Err(code) => al_state.set(AllState::Error(code.as_str().into())),
            }
        });
    };
    Effect::new(move |was: Option<MediaView>| {
        let now = md_view.get();
        if now == MediaView::All && was != Some(now) {
            if al_state.with_untracked(|a| matches!(a, AllState::Error(_))) {
                al_state.set(AllState::Loading);
            }
            load_al();
        }
        now
    });
    // The album open, and All, after something in them changed.
    let load_walls = move || {
        if let Some(c) = md_open.get_untracked() {
            load_album(c.id);
        }
        if md_view.get_untracked() == MediaView::All {
            load_al();
        }
    };
    let md_pick = Callback::new(move |c: wameedh_supa::media::AlbumCard| {
        let id = c.id.clone();
        if md_open.with_untracked(|o| o.as_ref().is_none_or(|o| o.id != id)) {
            md_album.set(AlbumState::Loading);
            md_session.set(None);
            md_filter.clear();
        }
        fd_open.set(c.kind == "folder");
        md_open.set(Some(c));
        load_album(id);
    });
    let load_md = move || {
        leptos::task::spawn_local(async move {
            use wameedh_core::error::ErrorCode;
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let key = format!("wameedh.media.{}", s.user.id);
            let got = match crate::session::supa() {
                Some(supa) => supa.media_home(&s).await,
                None => Err(ErrorCode::D503),
            };
            let st = shown_or_kept(got, &key);
            // PC shows an album beside the list from the start.
            if let MediaState::Ready(h) = &st
                && pc.get_untracked()
                && md_open.with_untracked(Option::is_none)
                && !fd_open.get_untracked()
                && let Some(first) = h.albums.first()
            {
                md_pick.run(first.clone());
            }
            md_state.set(st);
        });
    };
    Effect::new(move |_| {
        let typing = ms.finder.words.with(|w| !w.trim().is_empty());
        if !typing || ms.places.with_untracked(Option::is_some) {
            return;
        }
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                // Without them there is nothing to offer; the next letter asks again.
                if let Ok(p) = supa.media_places(&s).await {
                    ms.places.set(Some(p));
                }
            }
        });
    });
    let load_ms = move || {
        let (terms, any) = (ms.terms.get_untracked(), ms.any.get_untracked());
        if terms.is_empty() {
            return;
        }
        ms.found.set(FoundState::Loading);
        leptos::task::spawn_local(async move {
            let asked: Vec<_> = terms.iter().map(|t| (t.kind, t.id.clone())).collect();
            let got = match account.server() {
                Ok((supa, s)) => supa.media_search(&s, &asked, !any).await,
                Err(code) => Err(code),
            };
            // Stale: another term was chosen while it looked.
            if ms.terms.with_untracked(|t| *t != terms) || ms.any.get_untracked() != any {
                return;
            }
            ms.found.set(match got {
                Ok(v) => FoundState::Ready(v),
                Err(code) => FoundState::Error(code.as_str().into()),
            });
        });
    };
    Effect::new(move |_| {
        ms.terms.track();
        ms.any.track();
        load_ms();
    });
    let mu = Uploads::new();
    answer(account, mu.seen.finder, move || mu.seen.open.get());
    let mu_open = RwSignal::new(false);
    answer(account, mu.other, move || {
        mu.photographer.with(|p| p == "other")
    });
    let load_mu = move || {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                mu.form.set(FormState::Error("D-503".into()));
                return;
            };
            match supa.media_upload_form(&s).await {
                Ok(f) => {
                    if mu.photographer.with_untracked(String::is_empty) {
                        mu.photographer.set(s.user.id.clone());
                    }
                    mu.form.set(FormState::Ready(f));
                }
                Err(code) => mu.form.set(FormState::Error(code.as_str().into())),
            }
        });
    };
    let open_mu = Callback::new(move |_: ()| {
        mu_open.set(true);
        // An upload on its way, or just done, is shown as it is.
        if mu.step.get_untracked() != Step::Sending {
            mu.form.set(FormState::Loading);
            load_mu();
        }
    });
    let mu_send = Callback::new(move |_: ()| {
        mu.send(
            account,
            Callback::new(move |_| {
                load_md();
                load_walls();
            }),
        )
    });
    // Another account: nothing of the last one's goes on.
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            mu.stop();
            mu.again();
            mu.photographer.set(String::new());
            mu.member.set(None);
            mu.shared.set("album".into());
            mu.seen_by.set(Vec::new());
            mu.other.words.set(String::new());
            mu.album.set(String::new());
            mu_open.set(false);
        }
        who
    });
    let rv = Reviews::new();
    answer(account, rv.seen.finder, move || rv.seen.open.get());
    // The album and session under review; no album is the newest that waits.
    let rv_open = RwSignal::new(None::<(Option<String>, Option<String>)>);
    let rv_asked = StoredValue::new(Vec::<String>::new());
    let rv_urls = RwSignal::new(std::collections::HashMap::<String, String>::new());
    let rv_large = Thumbs {
        urls: rv_urls,
        want: Callback::new(move |id: String| {
            if rv_asked.with_value(|a| a.contains(&id)) {
                return;
            }
            rv_asked.update_value(|a| a.push(id.clone()));
            // The last dozen are kept: an album of large pictures would fill a phone's memory.
            let old = rv_asked
                .try_update_value(|a| (a.len() > 12).then(|| a.remove(0)))
                .flatten();
            if let Some(url) = old.and_then(|o| rv_urls.try_update(|m| m.remove(&o)).flatten()) {
                let _ = web_sys::Url::revoke_object_url(&url);
            }
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.media_large(&s, &id).await.ok(),
                    _ => None,
                };
                match got.and_then(|b| crate::screens::public_profile::bytes_url(&b)) {
                    Some(u) if rv_asked.with_value(|a| a.contains(&id)) => rv_urls.update(|m| {
                        m.insert(id, u);
                    }),
                    Some(u) => {
                        let _ = web_sys::Url::revoke_object_url(&u);
                    }
                    None => rv_asked.update_value(|a| a.retain(|x| *x != id)),
                }
            });
        }),
    };
    let originals = Originals {
        url: Callback::new(
            move |(id, done): (String, Callback<Result<String, wameedh_core::ErrorCode>>)| {
                leptos::task::spawn_local(async move {
                    done.try_run(match account.server() {
                        Ok((supa, s)) => supa.media_original(&s, &id).await,
                        Err(code) => Err(code),
                    });
                });
            },
        ),
    };
    // P5.04 Picture: the one open, and those already looked at, so going back is instant.
    let pi = Pictures::new();
    answer(account, pi.seen.finder, move || pi.seen.open.get());
    let pi_kept = StoredValue::new(std::collections::HashMap::<
        String,
        wameedh_supa::media::Picture,
    >::new());
    let pi_last = RwSignal::new(None::<String>);
    let fetch_pi = move |id: String| {
        leptos::task::spawn_local(async move {
            let who = account.session.get_untracked();
            let got = match (crate::session::supa(), &who) {
                (Some(supa), Some(s)) => supa.media_item(s, &id).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            // Another account since: nothing of the first one is kept.
            let user =
                |s: &Option<wameedh_supa::auth::Session>| s.as_ref().map(|s| s.user.id.clone());
            if user(&who) != user(&account.session.get_untracked()) {
                return;
            }
            let mine = pi.open.with_untracked(|o| o.as_ref() == Some(&id));
            match got {
                Ok(mut p) => {
                    // What the server doesn't have yet is laid over it.
                    rv.queue
                        .with_untracked(|q| q.iter().for_each(|m| write(&mut p, m)));
                    pi_kept.update_value(|k| {
                        k.insert(id.clone(), p.clone());
                    });
                    // Review shows the same people.
                    let old = rv.state.with_untracked(|s| match s {
                        ReviewState::Ready(Some(r)) => r
                            .items
                            .iter()
                            .position(|i| i.id == id && i.people != p.item.people),
                        _ => None,
                    });
                    if let Some(at) = old {
                        rv.state.update(|s| {
                            if let ReviewState::Ready(Some(r)) = s {
                                r.items[at].people = p.item.people.clone();
                            }
                        });
                    }
                    if mine {
                        pi.state.set(PictureState::Ready(Box::new(p)));
                    }
                }
                Err(code) => {
                    let shown = pi_kept.with_value(|k| k.contains_key(&id));
                    // A connection lost while it shows leaves it there.
                    if mine && !(shown && code == wameedh_core::ErrorCode::D503) {
                        pi_kept.update_value(|k| {
                            k.remove(&id);
                        });
                        pi.state.set(PictureState::Error(code.as_str().into()));
                    }
                }
            }
        });
    };
    let show_pi = Callback::new(move |id: String| {
        pi.said.set(None);
        pi.typed.set(String::new());
        pi.state
            .set(match pi_kept.with_value(|k| k.get(&id).cloned()) {
                Some(p) => PictureState::Ready(Box::new(p)),
                None => PictureState::Loading,
            });
        pi.open.set(Some(id.clone()));
        let next = pi.around.with_untracked(|v| {
            let at = v.iter().position(|i| *i == id)?;
            v.get(at + 1).cloned()
        });
        fetch_pi(id);
        if let Some(n) = next.filter(|n| pi_kept.with_value(|k| !k.contains_key(n))) {
            fetch_pi(n.clone());
            rv_large.want.run(n);
        }
    });
    let pi_change = Callback::new(move |change: serde_json::Value| {
        use wameedh_core::error::ErrorCode;
        let Some(id) = pi.open.get_untracked() else {
            return;
        };
        let before = pi.state.get_untracked();
        let m = Mark {
            items: vec![id.clone()],
            change,
        };
        let keep = move |s: PictureState| {
            if let PictureState::Ready(p) = s {
                pi_kept.update_value(|k| {
                    k.insert(p.item.id.clone(), *p);
                });
            }
        };
        pi.said.set(None);
        pi.write(&m);
        keep(pi.state.get_untracked());
        // After one that waits, the rest wait behind it, so the last one stays the last.
        if rv.queue.with_untracked(|q| !q.is_empty()) {
            rv.mark(m);
            rv.send(account);
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.media_mark(&s, &m.items, &m.change).await,
                Err(code) => Err(code),
            };
            let mine = pi.open.with_untracked(|o| o.as_ref() == Some(&id));
            match got {
                Ok(()) => {
                    if let Some(w) = m.change.get("shared_with").and_then(|w| w.as_str())
                        && mine
                    {
                        pi.said.set(Some(Said::Seen(w.into())));
                    }
                    if m.change.get("say").is_some() {
                        fetch_pi(id);
                    }
                }
                Err(ErrorCode::D503) => {
                    rv.mark(m);
                    rv.send(account);
                }
                Err(code) => {
                    keep(before.clone());
                    if mine {
                        pi.state.set(before);
                        pi.said.set(Some(Said::NotSaved(code.as_str().into())));
                        if let Some(text) = m.change.get("say").and_then(|t| t.as_str())
                            && pi.typed.with_untracked(String::is_empty)
                        {
                            pi.typed.set(text.into());
                        }
                    }
                }
            }
        });
    });
    let close_pi = Callback::new(move |_: ()| {
        pi_last.set(pi.open.get_untracked());
        pi.open.set(None);
        load_md();
        load_walls();
    });
    let tagging = Tagging {
        save: Callback::new(move |(id, tag, done): (String, Tag, TagAnswer)| {
            leptos::task::spawn_local(async move {
                let got = match (
                    crate::session::supa(),
                    account.session.get_untracked(),
                    &tag,
                ) {
                    (Some(supa), _, Tag::Name(typed)) => supa.tag_name(&id, typed).await,
                    (Some(supa), Some(s), Tag::Add(p)) => supa.tag_person(&s, &id, &p.id).await,
                    (Some(supa), Some(s), Tag::Remove(p)) => supa.untag_person(&s, &id, p).await,
                    _ => Err(wameedh_core::ErrorCode::D503),
                };
                if got.is_ok() && account.powers.with_untracked(|p| p.sees("pictures")) {
                    fetch_pi(id);
                }
                done.try_run(got);
            });
        }),
        finder: tg_finder,
        guest: Signal::derive(move || account.session.with(Option::is_none)),
        wishes: Wishes {
            may: Signal::derive(move || {
                account
                    .powers
                    .with(|p| p.get("pictures").edit || p.get("people").edit)
            }),
            list: np_state,
            load: Callback::new(move |_| load_np()),
            save: Callback::new(
                move |(item, (id, on, why), done): (String, NoPostsChange, TagAnswer)| {
                    leptos::task::spawn_local(async move {
                        let got = match account.server() {
                            Ok((supa, s)) => supa.set_no_posts(&s, &id, on, &why).await,
                            Err(code) => Err(code),
                        };
                        if got.is_ok() {
                            fetch_pi(item);
                            load_np();
                        }
                        done.try_run(got);
                    });
                },
            ),
        },
    };
    let pi_from = move |phone: bool, on_back: Callback<()>| {
        view! {
            <PictureScreen pictures=pi phone=phone offline=offline
                waiting=Signal::derive(move || rv.queue.with(|q| !q.is_empty()))
                thumbs=md_thumbs large=rv_large originals=originals tagging=tagging on_change=pi_change on_go=show_pi
                on_retry=Callback::new(move |_| if let Some(id) = pi.open.get_untracked() { show_pi.run(id) })
                on_back=on_back />
        }
    };
    let pi_screen = move |phone: bool| pi_from(phone, close_pi);
    let load_rv = move || {
        let Some((album, of)) = rv_open.get_untracked() else {
            return;
        };
        rv.state.set(ReviewState::Loading);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.media_review(&s, album.as_deref(), of.as_deref()).await,
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            // Stale: left, or another one opened, while it loaded.
            if rv_open.with_untracked(|o| *o != Some((album, of))) {
                return;
            }
            match got {
                Ok(r) => rv.show(r),
                Err(code) => rv.state.set(ReviewState::Error(code.as_str().into())),
            }
        });
    };
    let open_rv = move |album: Option<String>, of: Option<String>| {
        rv_open.set(Some((album, of)));
        rv_filter.clear();
        load_rv();
    };
    // Each account's own marks: what waited when the app was closed is sent now.
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.as_ref() != Some(&who) {
            rv_open.set(None);
            pi.open.set(None);
            pi_kept.set_value(Default::default());
            for u in rv_urls.get_untracked().values() {
                let _ = web_sys::Url::revoke_object_url(u);
            }
            rv_urls.set(Default::default());
            rv_asked.set_value(Vec::new());
            rv.state.set(ReviewState::Loading);
            rv.restore(who.as_deref().unwrap_or_default());
            rv.send(account);
        }
        who
    });
    let mu_screen = move |phone: bool| {
        view! {
            <UploadMedia uploads=mu phone=phone offline=offline today=wh_today.iso() on_send=mu_send
                on_retry=Callback::new(move |_| { mu.form.set(FormState::Loading); load_mu() })
                on_back=Callback::new(move |_| {
                    mu_open.set(false);
                    if mu.step.get_untracked() == Step::Sending && !mu.going() { mu.again() }
                })
                on_review=Some(Callback::new(move |_| {
                    let of = mu.session.get_untracked();
                    mu_open.set(false);
                    open_rv(Some(mu.album.get_untracked()), Some(of).filter(|s| s.len() == 36));
                    mu.again();
                })) />
        }
    };
    let rv_screen = move |phone: bool| {
        view! {
            <ReviewScreen reviews=rv phone=phone offline=offline thumbs=md_thumbs large=rv_large originals=originals tagging=tagging filter=rv_filter
                on_mark=Callback::new(move |_| rv.send(account))
                on_retry=Callback::new(move |_| load_rv())
                on_leave=Callback::new(move |album: Option<String>| {
                    rv_open.set(None);
                    let card = album.and_then(|id| md_state.with_untracked(|s| match s {
                        MediaState::Ready(h) => {
                            let folder = h.folders.iter().find(|f| f.id == id).map(|f| {
                                as_album(wameedh_supa::media::Step {
                                    id: f.id.clone(),
                                    name: f.name.clone(),
                                })
                            });
                            h.albums.iter().find(|a| a.id == id).cloned().or(folder)
                        }
                        _ => None,
                    }));
                    load_md();
                    match card {
                        Some(c) => md_pick.run(c),
                        None => load_walls(),
                    }
                }) />
        }
    };
    let reviews_too = move || account.powers.with(|p| p.get("pictures").edit);
    let hd_state = RwSignal::new(HiddenState::Loading);
    let hd_picked = RwSignal::new(Vec::<String>::new());
    let hd_busy = RwSignal::new(false);
    let hd_failed = RwSignal::new(None::<String>);
    let load_hd = move || {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.media_hidden(&s).await,
                Err(code) => Err(code),
            };
            hd_state.set(match got {
                Ok(g) => HiddenState::Ready(g),
                Err(code) => HiddenState::Error(code.as_str().into()),
            });
        });
    };
    Effect::new(move |was: Option<bool>| {
        let on = md_view.get() == MediaView::Hidden;
        if on && was != Some(true) {
            hd_picked.set(Vec::new());
            hd_failed.set(None);
            hd_state.set(HiddenState::Loading);
            load_hd();
        }
        on
    });
    let hd_show = Callback::new(move |items: Vec<String>| {
        hd_busy.set(true);
        hd_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    let change = serde_json::json!({ "hidden": false });
                    supa.media_mark(&s, &items, &change).await
                }
                _ => Err(wameedh_core::ErrorCode::D503),
            };
            hd_busy.set(false);
            match got {
                Ok(()) => {
                    hd_picked.set(Vec::new());
                    pi_kept.update_value(|k| k.retain(|id, _| !items.contains(id)));
                    load_hd();
                    load_md();
                    load_walls();
                }
                Err(code) => hd_failed.set(Some(code.as_str().into())),
            }
        });
    });
    let hd_screen = move |phone: bool| {
        view! {
            <HiddenPictures state=hd_state phone=phone edits=Signal::derive(reviews_too) picked=hd_picked busy=hd_busy
                failed=hd_failed thumbs=md_thumbs on_show=hd_show
                on_retry=Callback::new(move |_| { hd_state.set(HiddenState::Loading); load_hd() }) />
        }
    };
    let gn_state = RwSignal::new(NamesState::Loading);
    let gn_note = RwSignal::new(None::<NamesNote>);
    let gn_busy = RwSignal::new(None::<String>);
    let load_gn = move || {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.media_names(&s).await,
                Err(code) => Err(code),
            };
            gn_state.set(match got {
                Ok(l) => NamesState::Ready(l),
                Err(code) => NamesState::Error(code.as_str().into()),
            });
        });
    };
    let open_gn = Callback::new(move |_: ()| {
        leave_panes();
        gn_note.set(None);
        gn_state.set(NamesState::Loading);
        gn_open.set(true);
        load_gn();
    });
    let gn_settle = Callback::new(
        move |(id, who): (String, Option<wameedh_supa::people::FoundPerson>)| {
            if gn_busy.with_untracked(Option::is_some) {
                return;
            }
            gn_busy.set(Some(id.clone()));
            gn_note.set(None);
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => {
                        let person = who.as_ref().map(|p| p.id.as_str());
                        supa.settle_name(&s, &id, person).await
                    }
                    _ => Err(wameedh_core::ErrorCode::D503),
                };
                gn_busy.set(None);
                match got {
                    Ok(()) => {
                        gn_state.update(|s| {
                            if let NamesState::Ready(l) = s
                                && let Some(at) = l.iter().position(|g| g.id == id)
                            {
                                let g = l.remove(at);
                                pi_kept.update_value(|k| {
                                    k.remove(&g.item);
                                });
                            }
                        });
                        gn_note.set(who.map(|p| NamesNote::On(p.name)));
                        load_md();
                    }
                    Err(code) => gn_note.set(Some(NamesNote::Failed(code.as_str().into()))),
                }
            });
        },
    );
    let gn_screen = move |phone: bool| {
        view! {
            <GuestNames state=gn_state note=gn_note finder=gn_finder phone=phone thumbs=md_thumbs busy=gn_busy
                on_settle=gn_settle on_retry=Callback::new(move |_| { gn_state.set(NamesState::Loading); load_gn() })
                on_back=Callback::new(move |_| gn_open.set(false)) />
        }
    };
    let ex = Exporting::new();
    let ex_start = Callback::new(move |_: ()| {
        crate::screens::media_export::start(
            ex,
            ui.lang.get_untracked(),
            Signal::derive(move || account.session.get()),
        );
    });
    let md_tools = move || MediaTools {
        search: Some(ms),
        filter: Some(md_filter),
        hidden: account.powers.with(|p| p.sees("pictures")).then(|| {
            Callback::new(move |_| {
                ms.clear();
                md_view.set(MediaView::Hidden)
            })
        }),
        all: account.powers.with(|p| p.sees("pictures")).then(|| {
            Callback::new(move |_| {
                ms.clear();
                md_view.set(MediaView::All)
            })
        }),
        tags: reviews_too().then(|| {
            // Live, so new counts never draw the whole page again.
            let n = Signal::derive(move || {
                md_state.with(|s| match s {
                    MediaState::Ready(h) => h.tags,
                    _ => 0,
                })
            });
            (n, open_gn)
        }),
        review: reviews_too().then(|| Callback::new(move |_| open_rv(None, None))),
        upload: account
            .powers
            .with(|p| p.get("pictures").edit)
            .then_some(open_mu),
        limits: account.powers.with(|p| p.sees("media_settings")).then(|| {
            Callback::new(move |_| {
                leave_panes();
                open_md_limits.run(())
            })
        }),
        ..Default::default()
    };
    let dl_removed = RwSignal::new(std::collections::HashSet::<String>::new());
    let dl_note = RwSignal::new(None::<DeletedPictures>);
    let dl_for_good = move |ids: Vec<String>| {
        use wameedh_core::ErrorCode;
        leptos::task::spawn_local(async move {
            let (gone, why) = match account.server() {
                Ok((supa, s)) => supa.media_delete(&s, &ids).await,
                _ => (Vec::new(), Some(ErrorCode::D503)),
            };
            let kept: Vec<String> = ids.into_iter().filter(|i| !gone.contains(i)).collect();
            if !kept.is_empty() {
                dl_removed.update(|r| r.retain(|i| !kept.contains(i)));
                dl_note.set(Some(DeletedPictures {
                    ids: kept,
                    step: DeleteStep::Failed(why.unwrap_or(ErrorCode::D500)),
                }));
            }
            load_md();
            load_walls();
            if md_view.get_untracked() == MediaView::Hidden {
                load_hd();
            }
        });
    };
    // A picture for a text (Formatted text, "from Media").
    let fm_state = RwSignal::new(AllState::Loading);
    provide_context(FromMedia {
        state: fm_state,
        load: Callback::new(move |()| {
            if fm_state.with_untracked(|s| matches!(s, AllState::Error(_))) {
                fm_state.set(AllState::Loading);
            }
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.media_all(&s).await,
                    Err(code) => Err(code),
                };
                if got.is_ok() || fm_state.with_untracked(|s| !matches!(s, AllState::Ready(_))) {
                    fm_state.set(got.into());
                }
            });
        }),
        thumbs: md_thumbs,
        take: Callback::new(move |(id, done): (String, Taken)| {
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.media_large(&s, &id).await,
                    Err(code) => Err(code),
                };
                done.try_run(match got {
                    Ok(b) => picture_file(&b).ok_or_else(|| "F-415".to_string()),
                    Err(code) => Err(code.as_str().to_string()),
                });
            });
        }),
    });
    provide_context(Deleting {
        removed: dl_removed,
        note: dl_note,
        go: Callback::new(move |ids: Vec<String>| {
            // Some more before the last ones' Undo is over: those go now.
            if let Some(before) = dl_note.get_untracked()
                && before.step == DeleteStep::Undo
            {
                dl_for_good(before.ids);
            }
            // The wall opens where the picture was: on the one after it.
            if let [one] = ids.as_slice()
                && pi_last.with_untracked(|l| l.as_ref() == Some(one))
            {
                pi_last.set(pi.around.with_untracked(|v| {
                    let at = v.iter().position(|i| i == one)?;
                    v.get(at + 1).or(v.get(at.checked_sub(1)?)).cloned()
                }));
            }
            dl_removed.update(|r| r.extend(ids.iter().cloned()));
            let d = DeletedPictures {
                ids,
                step: DeleteStep::Undo,
            };
            dl_note.set(Some(d.clone()));
            let waits = d.clone();
            after_undo(
                move || dl_note.get_untracked().as_ref() == Some(&waits),
                move || {
                    dl_note.set(None);
                    dl_for_good(d.ids);
                },
            );
        }),
        undo: Callback::new(move |_| {
            if let Some(d) = dl_note.get_untracked() {
                dl_removed.update(|r| r.retain(|i| !d.ids.contains(i)));
            }
            dl_note.set(None);
        }),
    });
    let al_screen = move |phone: bool| {
        view! {
            <AllPictures state=al_state phone=phone filter=al_filter
                albums=Signal::derive(move || md_state.with(|s| album_names(ui.lang.get(), s))) thumbs=md_thumbs
                on_open=Callback::new(move |(id, all)| {
                    pi.around.set(all);
                    show_pi.run(id);
                })
                last=pi_last.try_update_untracked(Option::take).flatten()
                edits=Signal::derive(reviews_too)
                on_retry=Callback::new(move |_| { al_state.set(AllState::Loading); load_al() }) />
        }
    };
    let to_picture = Callback::new(move |(id, all): (String, Vec<String>)| {
        pi.around.set(all);
        show_pi.run(id);
    });
    // The open album's own buttons.
    let one_tools = move || MediaTools {
        review: reviews_too().then(|| {
            Callback::new(move |of| {
                open_rv(
                    md_open.with_untracked(|o| o.as_ref().map(|o| o.id.clone())),
                    of,
                )
            })
        }),
        export: Some(Callback::new(move |_| {
            md_album.with_untracked(|s| {
                if let AlbumState::Ready(a) = s {
                    let c = &a.card;
                    ex.show(ExportOf {
                        id: c.id.clone(),
                        name: c.name.clone(),
                        what: crate::screens::media::what_in(
                            ui.lang.get_untracked(),
                            c.pictures,
                            c.videos,
                            c.sessions,
                        ),
                        size: a.items.iter().filter_map(|i| i.size).sum(),
                    });
                }
            })
        })),
        ..md_tools()
    };
    let fd = folders::start(folders::Around {
        account,
        offline: Signal::derive(move || offline.get()),
        pc: Signal::derive(move || pc.get()),
        open: fd_open,
        album_open: md_open,
        album: md_album,
        pick: md_pick,
        load_media: Callback::new(move |_| load_md()),
        load_walls: Callback::new(move |_| load_walls()),
        thumbs: md_thumbs,
        tools: Callback::new(move |()| MediaTools {
            // Into this folder, unless files for somewhere else are already chosen.
            upload: reviews_too().then(|| {
                Callback::new(move |_| {
                    if mu.step.get_untracked() == Step::Where
                        && let Some(f) = md_open.get_untracked()
                    {
                        mu.album.set(f.id);
                        mu.session.set(String::new());
                    }
                    open_mu.run(());
                })
            }),
            ..one_tools()
        }),
        on_picture: to_picture,
        last_picture: pi_last,
    });
    let fd_enter = Callback::new(move |_: ()| {
        leave_panes();
        ms.clear();
        md_view.set(MediaView::Albums);
        // Already there: back to the outermost.
        if fd_open.get_untracked() {
            md_open.set(None);
        } else {
            fd.enter.run(());
        }
    });
    let md_home = move |phone: bool| {
        view! {
            <MediaHomeScreen state=md_state phone=phone offline=offline tools=MediaTools { folders: Some(fd_enter), ..md_tools() }
                in_folders=Signal::derive(move || fd_open.get() && md_view.get() == MediaView::Albums && !pane_open.get())
                open=Signal::derive(move || md_open.with(|o| o.as_ref().map(|o| o.id.clone())).filter(|_| md_view.get() == MediaView::Albums && !pane_open.get()))
                thumbs=md_thumbs no_posts=md_no_posts view=md_view all_view=ViewFn::from(move || al_screen(true)) hidden_view=ViewFn::from(move || hd_screen(true))
                today=wh_today.iso() on_album=Callback::new(move |c| { leave_panes(); md_view.set(MediaView::Albums); ms.clear(); md_pick.run(c) })
                on_no_posts=Callback::new(move |_| { leave_panes(); np_note.set(None); np_open.set(true) })
                on_retry=Callback::new(move |_| { md_state.set(MediaState::Loading); load_md() })
                inbox=nav.inbox on_inbox=nav.to_inbox />
        }
    };
    let md_one = move |phone: bool| {
        view! {
            <AlbumScreen state=md_album known=md_open phone=phone offline=offline
                tools=one_tools() thumbs=md_thumbs today=wh_today.iso()
                on_retry=Callback::new(move |_| {
                    if let Some(c) = md_open.get_untracked() {
                        md_album.set(AlbumState::Loading);
                        load_album(c.id);
                    }
                })
                on_open=Some(to_picture) session=Some(md_session)
                last=pi_last.try_update_untracked(Option::take).flatten()
                on_back=Callback::new(move |_| md_open.set(None)) />
        }
    };
    // A workshop's pictures, opened from its page: the same album, for whoever the workshop
    // was meant for, and back to the page.
    let wpg_shown = Memo::new(move |_| {
        let card = |p: &wameedh_supa::workshops::WorkshopPage| {
            let x = p.pictures.as_ref()?;
            Some(wameedh_supa::media::AlbumCard {
                id: p.id.clone(),
                kind: "workshop".into(),
                name: p.name.clone(),
                day: p.first_day.clone().unwrap_or_else(|| p.today.clone()),
                pictures: x.n.saturating_sub(x.videos),
                videos: x.videos,
                sessions: 0,
                strip: Vec::new(),
            })
        };
        wpg_album
            .get()
            .then(|| {
                wpg_state.with(|s| match s {
                    WpgState::Ready(p) => card(p),
                    _ => None,
                })
            })
            .flatten()
    });
    let wpg_album_open = Memo::new(move |_| wpg_shown.with(Option::is_some));
    Effect::new(move |was: Option<bool>| {
        let now = wpg_shown.get();
        let open = now.is_some();
        match now {
            Some(c) => {
                pi.open.set(None);
                md_pick.run(c);
            }
            None if was == Some(true) => {
                pi.open.set(None);
                md_open.set(None);
            }
            None => {}
        }
        open
    });
    provide_context(PageAlbum {
        thumbs: md_thumbs,
        open: Callback::new(move |_| wpg_album.set(true)),
    });
    let wpg_album_screen = move |phone: bool| {
        view! {
            <Show when=move || pi.open.with(Option::is_some) fallback=move || view! {
                <AlbumScreen state=md_album known=md_open phone=phone offline=offline alone=true
                    tools=MediaTools { filter: Some(md_filter), ..Default::default() }
                    thumbs=md_thumbs today=wh_today.iso()
                    on_retry=Callback::new(move |_| { md_album.set(AlbumState::Loading); load_walls() })
                    on_open=Some(Callback::new(move |(id, all)| {
                        pi.around.set(all);
                        show_pi.run(id);
                    })) session=Some(md_session)
                    last=pi_last.try_update_untracked(Option::take).flatten()
                    on_back=Callback::new(move |_| wpg_album.set(false)) />
            }>{pi_screen(phone)}</Show>
        }
    };
    let ms_open = Callback::new(move |(id, all): (String, Vec<String>)| {
        pi.around.set(all);
        show_pi.run(id);
    });
    let ms_retry = Callback::new(move |_| load_ms());
    let md_phone_open = Memo::new(move |_| {
        phone_tool.get() == Some(Tool::Media)
            && !pane_open.get()
            && (md_open.with(Option::is_some) || fd_open.get() || ms.open.get())
    });
    Effect::new(move |_| {
        if pc_section.get() == "media" || phone_tool.get() == Some(Tool::Media) {
            wpg_album.set(false);
            np_note.set(None);
            leave_panes();
            md_view.set(MediaView::Albums);
            mu_open.set(false);
            rv_open.set(None);
            pi.open.set(None);
            if fd_open.get_untracked() {
                fd_open.set(false);
                md_open.set(None);
            }
            ms.clear();
            ms.places.set(None);
            load_md();
            load_np();
        }
    });
    // Albums, All, Hidden or something searched for, chosen beside one of them.
    Effect::new(move |was: Option<()>| {
        md_view.track();
        ms.terms.track();
        if was.is_some() {
            leave_panes();
        }
    });
    // What the phone shows for Media under Manage, and the PC beside the sidebar.
    let media_phone = move || {
        view! {
                                        <Show when=move || np_open.get() fallback=move || view! {
                                            <Show when=move || md_limits.get() fallback=move || view! {
                                                <Show when=move || gn_open.get() fallback=move || md_home(true)>{gn_screen(true)}</Show>
                                            }>{ul_screen.run(true)}</Show>
                                        }>{np_screen(true)}</Show>
        }
    };
    let media_pc = move || {
        view! {
                                <Show when=move || pc_section.get() == "media" && mu_open.get()>{mu_screen(false)}</Show>
                                <Show when=move || pc_section.get() == "media" && rv_open.with(Option::is_some) && !mu_open.get()>{rv_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "media" && pi.open.with(Option::is_some) && !mu_open.get() && rv_open.with(Option::is_none)>{pi_screen(false)}</Show>
                            <Show when=move || pc_section.get() == "media" && !mu_open.get() && rv_open.with(Option::is_none) && pi.open.with(Option::is_none)>
                                <div class="md">
                                    {md_home(false)}
                                    <Show when=move || np_open.get()>{np_screen(false)}</Show>
                                    <Show when=move || md_limits.get()>{ul_screen.run(false)}</Show>
                                    <Show when=move || gn_open.get()>{gn_screen(false)}</Show>
                                    <Show when=move || !pane_open.get()>
                                        <Show when=move || ms.terms.with(Vec::is_empty) fallback=move || view! {
                                            <PictureResults search=ms phone=false thumbs=md_thumbs on_open=ms_open on_retry=ms_retry />
                                        }>
                                        {move || match md_view.get() {
                                            MediaView::All => al_screen(false).into_any(),
                                            MediaView::Hidden => hd_screen(false).into_any(),
                                            MediaView::Albums => view! {
                                                <Show when=move || !fd_open.get() fallback=move || fd.screen.run(false)>
                                                    <Show when=move || md_open.with(Option::is_some)>{md_one(false)}</Show>
                                                </Show>
                                            }.into_any(),
                                        }}
                                        </Show>
                                    </Show>
                                </div>
                                </Show>
        }
    };
    Section {
        ex,
        ex_start,
        fd_leave: fd.leave,
        fd_open,
        md_one: Callback::new(move |phone| {
            view! {
                <Show when=move || !fd_open.get() fallback=move || fd.screen.run(phone)>{md_one(phone)}</Show>
            }
            .into_any()
        }),
        md_open,
        md_phone_open,
        md_pick,
        md_state,
        md_thumbs,
        md_view,
        media_pc: Callback::new(move |()| media_pc().into_any()),
        media_phone: Callback::new(move |()| media_phone().into_any()),
        ms,
        ms_open,
        ms_retry,
        mu_open,
        mu_screen: Callback::new(move |phone| mu_screen(phone).into_any()),
        open_mu,
        open_rv: Callback::new(move |(album, session)| open_rv(album, session)),
        pi,
        pi_screen: Callback::new(move |phone| pi_screen(phone).into_any()),
        pi_from: Callback::new(move |(phone, back)| pi_from(phone, back).into_any()),
        rv_open,
        rv_screen: Callback::new(move |phone| rv_screen(phone).into_any()),
        show_pi,
        wpg_album_open,
        wpg_album_screen: Callback::new(move |phone| wpg_album_screen(phone).into_any()),
    }
}
