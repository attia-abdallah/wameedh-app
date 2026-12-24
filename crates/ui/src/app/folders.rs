//! Folders in Media (P5.15): the outermost ones, one of them open, making, changing and
//! deleting them. Media starts it, and an open folder is Media's open album.

use leptos::prelude::*;
use wameedh_supa::media::{AlbumCard, Step};

use super::Screen;
use super::finder::answer;
use crate::screens::folders::{
    FolderDeleting, FolderForm, FolderScreen, FolderSheet, FoldersScreen, FoldersState,
};
use crate::screens::media::{AlbumState, MediaTools, Thumbs};
use crate::screens::workshop_management::DeleteStep;
use crate::session::Account;
use crate::shared::kept::shown_or_kept;
use crate::shared::undo::after_undo;

/// What of Media it works with.
#[derive(Clone, Copy)]
pub struct Around {
    pub account: Account,
    pub offline: Signal<bool>,
    pub pc: Signal<bool>,
    /// Folders is open: the list, or the folder in `album_open`.
    pub open: RwSignal<bool>,
    pub album_open: RwSignal<Option<AlbumCard>>,
    pub album: RwSignal<AlbumState>,
    pub pick: Callback<AlbumCard>,
    pub load_media: Callback<()>,
    /// The open album and All, after something in them changed.
    pub load_walls: Callback<()>,
    pub thumbs: Thumbs,
    pub tools: Callback<(), MediaTools>,
    pub on_picture: Callback<(String, Vec<String>)>,
    pub last_picture: RwSignal<Option<String>>,
}

#[derive(Clone, Copy)]
pub struct Section {
    /// Opens Folders from Media.
    pub enter: Callback<()>,
    /// Back to the albums; PC opens the one that was open.
    pub leave: Callback<()>,
    pub screen: Screen,
}

/// A folder as the open album knows it, before it is loaded.
pub fn as_album(f: Step) -> AlbumCard {
    AlbumCard {
        id: f.id,
        kind: "folder".into(),
        name: f.name,
        day: String::new(),
        pictures: 0,
        videos: 0,
        sessions: 0,
        strip: Vec::new(),
    }
}

pub fn start(around: Around) -> Section {
    let Around {
        account,
        offline,
        pc,
        open,
        album_open,
        album,
        pick,
        load_media,
        load_walls,
        thumbs,
        tools,
        on_picture,
        last_picture,
    } = around;
    let state = RwSignal::new(FoldersState::Loading);
    // The album that was open beside the list, for when Folders closes.
    let before = RwSignal::new(None::<AlbumCard>);
    let form = FolderForm::new();
    answer(account, form.finder, move || form.open.get());
    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let load = Callback::new(move |_: ()| {
        leptos::task::spawn_local(async move {
            let asked = untrack(who);
            let key = format!("wameedh.folders.{}", asked.clone().unwrap_or_default());
            let got = match account.server() {
                Ok((supa, s)) => supa.media_folders(&s).await,
                Err(code) => Err(code),
            };
            if untrack(who) == asked {
                state.set(shown_or_kept(got, &key));
            }
        });
    });
    let retry = Callback::new(move |_: ()| {
        state.set(FoldersState::Loading);
        load.run(());
    });
    let changed = move || {
        load.run(());
        load_media.run(());
        load_walls.run(());
    };
    // Read when Folders opens, by its row or by its address.
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if now && was != Some(true) {
            load.run(());
        }
        now
    });
    let removed = RwSignal::new(std::collections::HashSet::<String>::new());
    let note = RwSignal::new(None::<(Step, DeleteStep)>);
    // Another account on this device starts with none of the last one's folders.
    Effect::new(move |was: Option<Option<String>>| {
        let now = who();
        if was.is_some_and(|w| w != now) {
            state.set(FoldersState::Loading);
            before.set(None);
            open.set(false);
            form.open.set(false);
            note.set(None);
        }
        now
    });
    let enter = Callback::new(move |_: ()| {
        before.set(album_open.get_untracked().filter(|a| a.kind != "folder"));
        album_open.set(None);
        open.set(true);
    });
    let leave = Callback::new(move |_: ()| {
        open.set(false);
        album_open.set(None);
        if !pc.get_untracked() {
            return;
        }
        match before.get_untracked() {
            Some(a) => pick.run(a),
            // Media opens its first album.
            None => load_media.run(()),
        }
    });
    let go = Callback::new(move |f: Step| pick.run(as_album(f)));
    // The folder this one is in, or the list.
    let up = Callback::new(move |_: ()| {
        let parent = album.with_untracked(|a| match a {
            AlbumState::Ready(a) => {
                let path = &a.folder.as_ref()?.path;
                path.len().checked_sub(2).map(|at| path[at].clone())
            }
            _ => None,
        });
        match parent {
            Some(f) => go.run(f),
            None => album_open.set(None),
        }
    });
    let save = Callback::new(move |_: ()| {
        if form.busy.get_untracked() {
            return;
        }
        form.busy.set(true);
        form.failed.set(None);
        let typed = form.typed();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_folder(&s, &typed).await,
                Err(code) => Err(code),
            };
            form.busy.set(false);
            match got {
                Ok(_) => {
                    form.open.set(false);
                    changed();
                }
                Err(code) => form.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let for_good = move |f: Step| {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_folder(&s, &f.id).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(()) => changed(),
                Err(code) => {
                    removed.update(|r| {
                        r.remove(&f.id);
                    });
                    note.set(Some((f, DeleteStep::Failed(code))));
                }
            }
        });
    };
    let deleting = FolderDeleting {
        removed,
        note,
        go: Callback::new(move |f: Step| {
            // Another before the last one's Undo is over: that one goes now.
            if let Some((last, DeleteStep::Undo)) = note.get_untracked() {
                for_good(last);
            }
            up.run(());
            removed.update(|r| {
                r.insert(f.id.clone());
            });
            let now = Some((f.clone(), DeleteStep::Undo));
            note.set(now.clone());
            after_undo(
                move || note.get_untracked() == now,
                move || {
                    note.set(None);
                    for_good(f);
                },
            );
        }),
        undo: Callback::new(move |_| {
            if let Some((f, _)) = note.get_untracked() {
                removed.update(|r| {
                    r.remove(&f.id);
                });
            }
            note.set(None);
        }),
    };
    let inside =
        Memo::new(move |_| album_open.with(|a| a.as_ref().is_some_and(|a| a.kind == "folder")));
    let screen = move |phone: bool| {
        view! {
            <Show when=move || inside.get() fallback=move || view! {
                <FoldersScreen state=state phone=phone offline=offline form=form deleting=deleting thumbs=thumbs
                    on_folder=go on_retry=retry on_back=leave />
            }>
                <FolderScreen state=album known=album_open phone=phone offline=offline tools=tools.run(()) form=form
                    deleting=deleting thumbs=thumbs on_folder=go on_open=on_picture
                    last=last_picture.try_update_untracked(Option::take).flatten()
                    on_retry=Callback::new(move |_| { album.set(AlbumState::Loading); load_walls.run(()) })
                    on_back=up />
            </Show>
            <FolderSheet form=form on_save=save />
        }
    };
    Section {
        enter,
        leave,
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
