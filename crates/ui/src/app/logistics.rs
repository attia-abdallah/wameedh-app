//! Logistics: the inventory (P9.01), read when it opens and kept on the device for offline;
//! an item's photo, changed, removed or saved.

use super::{Nav, Screen};
use crate::controls::UploadState;
use crate::prefs;
use crate::screens::logistics_inventory::{
    InventoryScreen, InventoryState, InventoryTools, PhotoActions, PhotoForm, refused,
};
use crate::screens::media::Thumbs;
use crate::screens::shell::Tool;
use crate::shared::drive::send_percent;
use crate::shared::kept::{keep, kept, time_now};
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use wameedh_core::ErrorCode;
use wameedh_supa::logistics::{Inventory, Item};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub inventory_screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(InventoryState::Loading);
    let read_at = RwSignal::new(String::new());
    // What shows is the copy kept on the device: the database couldn't be asked.
    let old = RwSignal::new(false);
    let open = RwSignal::new(None::<String>);
    let grid = RwSignal::new(prefs::inventory_grid());
    Effect::new(move |was: Option<bool>| {
        let now = grid.get();
        if was.is_some_and(|w| w != now) {
            prefs::store_inventory_grid(now);
        }
        now
    });

    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let still = move |id: &str| {
        account
            .session
            .with_untracked(|s| s.as_ref().is_some_and(|s| s.user.id == id))
    };
    // What was read stays on the page while it is read again.
    let read = move || async move {
        let (supa, s) = match account.server() {
            Ok(x) => x,
            Err(code) => {
                state.set(Err(code).into());
                return;
            }
        };
        let key = format!("wameedh.inventory.{}", s.user.id);
        let got = supa.logistics_inventory(&s).await;
        if !still(&s.user.id) {
            return;
        }
        match got {
            Ok(inv) => {
                keep(&key, &inv);
                read_at.set(time_now());
                old.set(false);
                state.set(InventoryState::Ready(inv));
            }
            Err(ErrorCode::D503) => {
                // The page already open is as recent as the copy.
                if state.with_untracked(|s| matches!(s, InventoryState::Ready(_))) {
                    old.set(true);
                } else if let Some((inv, at)) = kept::<Inventory>(&key) {
                    read_at.set(at);
                    old.set(true);
                    state.set(InventoryState::Ready(inv));
                } else {
                    state.set(Err(ErrorCode::D503).into());
                }
            }
            Err(code) => state.set(Err(code).into()),
        }
    };
    let load = move || leptos::task::spawn_local(read());
    let on_retry = Callback::new(move |_| {
        state.set(InventoryState::Loading);
        load();
    });

    // The photos: each asked for once, when it comes into view. One that couldn't be had
    // shows nothing, and is asked for again the next time the page opens.
    let urls = RwSignal::new(HashMap::<String, String>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let thumbs = Thumbs {
        urls,
        want: Callback::new(move |key: String| {
            if !asked
                .try_update_value(|a| a.insert(key.clone()))
                .unwrap_or(false)
            {
                return;
            }
            leptos::task::spawn_local(async move {
                let (Ok((supa, s)), Some((item, photo))) = (account.server(), key.split_once('/'))
                else {
                    return;
                };
                let got = supa.item_photo(&s, item, photo).await.ok();
                if !still(&s.user.id) {
                    return;
                }
                let url = got
                    .and_then(|b| crate::screens::public_profile::bytes_url(&b))
                    .unwrap_or_default();
                if url.is_empty() {
                    asked.update_value(|a| {
                        a.remove(&key);
                    });
                }
                urls.update(|m| {
                    m.insert(key, url);
                });
            });
        }),
    };
    let form = PhotoForm::new();
    // Another account on this device starts with nothing of the last one's.
    Effect::new(move |was: Option<Option<String>>| {
        let who = who();
        if was.is_some_and(|w| w != who) {
            for u in urls.get_untracked().values() {
                let _ = web_sys::Url::revoke_object_url(u);
            }
            urls.set(Default::default());
            asked.set_value(Default::default());
            open.set(None);
            form.sending.set(None);
            form.file.set_value(None);
            form.removed.set(Vec::new());
            form.failed.set(None);
            old.set(false);
            state.set(InventoryState::Loading);
        }
        who
    });
    // Opening Logistics, from the sidebar, the Manage tab or Ctrl K, reads it; the
    // connection coming back reads it again.
    Effect::new(move |_| {
        let shows = pc_section.get() == "logistics" || phone_tool.get() == Some(Tool::Logistics);
        if shows && !offline.get() && who().is_some() {
            if urls.with_untracked(|m| m.values().any(String::is_empty)) {
                urls.update(|m| m.retain(|_, u| !u.is_empty()));
            }
            load();
        } else if shows
            && who().is_some()
            && state.with_untracked(|s| !matches!(s, InventoryState::Ready(_)))
        {
            load();
        }
    });

    let send = Callback::new(move |id: String| {
        let Some(file) = form.file.get_value() else {
            return;
        };
        let of = id.clone();
        let say = move |st: UploadState| {
            form.sending.update(|s| {
                if let Some(s) = s.as_mut().filter(|s| s.item == of) {
                    s.state = st;
                }
            });
        };
        say(UploadState::Uploading(0));
        // A new one takes its place, so there is nothing left to remove.
        form.removed.update(|l| l.retain(|(i, _)| *i != id));
        leptos::task::spawn_local(async move {
            let got: Result<(), String> = async {
                let code = |c: ErrorCode| c.as_str().to_string();
                let (supa, s) = account.server().map_err(code)?;
                let small = crate::screens::upload_media::small_jpeg(&file).await;
                let url = supa
                    .item_photo_link(&s, &id, &file.name(), file.size() as u64)
                    .await
                    .map_err(code)?;
                let progress = say.clone();
                let sent =
                    send_percent(&url, &file, move |p| progress(UploadState::Uploading(p))).await?;
                supa.finish_item_photo(&s, &sent, small.as_deref())
                    .await
                    .map_err(code)
            }
            .await;
            match got {
                Ok(()) => {
                    read().await;
                    form.sending.update(|s| {
                        if s.as_ref().is_some_and(|s| s.item == id) {
                            *s = None;
                            form.file.set_value(None);
                        }
                    });
                }
                Err(code) => say(refused(ui.lang.get_untracked(), &code)),
            }
        });
    });
    let turn = StoredValue::new(0u32);
    let remove = Callback::new(move |id: String| {
        turn.update_value(|n| *n += 1);
        let mine = (id.clone(), turn.get_value());
        form.removed.update(|l| l.push(mine.clone()));
        let waits = mine.clone();
        after_undo(
            move || form.removed.with_untracked(|l| l.contains(&waits)),
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.remove_item_photo(&s, &id).await,
                        Err(code) => Err(code),
                    };
                    match got {
                        Ok(()) => read().await,
                        Err(code) => form.failed.set(Some((
                            id.clone(),
                            "inv-photo-not-removed",
                            code.as_str().to_string(),
                        ))),
                    }
                    form.removed.update(|l| l.retain(|x| *x != mine));
                });
            },
        );
    });
    let undo = Callback::new(move |id: String| {
        form.removed.update(|l| l.retain(|(i, _)| *i != id));
    });
    let save = Callback::new(move |i: Item| {
        let Some(photo) = i.photo.clone() else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.item_photo_original(&s, &i.id, &photo).await,
                Err(code) => Err(code),
            };
            let name = i.photo_name.unwrap_or_else(|| format!("{}.jpg", i.code));
            match got.map(|b| crate::screens::media_export::made(&b, "application/octet-stream")) {
                Ok(Some(blob)) => crate::screens::people::save_blob(&blob, &name),
                Ok(None) => form
                    .failed
                    .set(Some((i.id, "inv-photo-not-saved", "F-500".into()))),
                Err(code) => {
                    form.failed
                        .set(Some((i.id, "inv-photo-not-saved", code.as_str().into())))
                }
            }
        });
    });

    let waits = Signal::derive(move || offline.get() || old.get());
    let inventory_screen = move |phone: bool| {
        view! {
            // Lending, the item's page, editing, the loans and the categories come with their screens.
            <InventoryScreen state=state phone=phone offline=waits read_at=read_at open=open grid=grid
                tools=InventoryTools::default() thumbs=thumbs form=form
                photo=PhotoActions { save, send, remove, undo }
                on_retry=on_retry
                on_back=Callback::new(move |_| phone_tool.set(None)) />
        }
    };
    Section {
        inventory_screen: Callback::new(move |phone| inventory_screen(phone).into_any()),
    }
}
