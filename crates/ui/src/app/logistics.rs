//! Logistics: the inventory (P9.01), read when it opens and kept on the device for offline;
//! an item's page (P9.02) with its history; the categories (P9.08); an item's photo, changed,
//! removed or saved. `changes` writes off, removes and merges, each with its Undo; `forms`
//! adds and edits.

mod changes;
mod forms;

use super::{Nav, Screen};
use crate::controls::UploadState;
use crate::prefs;
use crate::screens::logistics_categories::{CategoriesScreen, CategoryActions};
use crate::screens::logistics_form::{FormActions, ItemFormView, RemoveBlocked};
use crate::screens::logistics_inventory::{Find, InventoryScreen, InventoryState, InventoryTools};
use crate::screens::logistics_item::{HistoryState, ItemActions, ItemPage};
use crate::screens::logistics_photo::{PhotoActions, PhotoForm, refused};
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
    pub screen: Screen,
    /// On a phone, an item's page and the form take the whole screen, without the tabs.
    pub full: Signal<bool>,
    pub page: RwSignal<Page>,
}

/// What is open in Logistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Inventory,
    /// An item's own page, by its id.
    Item(String),
    Categories,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        pc,
        ui,
        ..
    } = nav;
    // What the database said; `shown` is that with what waits for its Undo.
    let state = RwSignal::new(InventoryState::Loading);
    let page = RwSignal::new(Page::Inventory);
    let find = Find::new();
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
    // The history of the item whose page is open; it stays while it is read again.
    let history = RwSignal::new((String::new(), HistoryState::Loading));
    let read_history = move |id: String| {
        if history.with_untracked(|(of, _)| *of != id) {
            history.set((id.clone(), HistoryState::Loading));
        }
        leptos::task::spawn_local(async move {
            let (got, me) = match account.server() {
                Ok((supa, s)) => (supa.item_history(&s, &id).await, Some(s.user.id)),
                Err(code) => (Err(code), None),
            };
            if me.is_some_and(|me| !still(&me)) {
                return;
            }
            history.update(|(of, h)| {
                // Read before and not now: what was read is still true.
                if *of == id && !(got.is_err() && matches!(h, HistoryState::Ready(_))) {
                    *h = got.into();
                }
            });
        });
    };
    let history_again = Callback::new(move |_| {
        if let Page::Item(id) = page.get_untracked() {
            read_history(id);
        }
    });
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
    let read = move || async move {
        read().await;
        history_again.run(());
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
    let changes = changes::start(nav, state, read);
    let shown = changes.shown;
    // Going somewhere else leaves behind what was said, but not an Undo.
    let go = move |to: Page| {
        changes.said.update(|s| {
            if s.as_ref().is_some_and(|(_, turn)| turn.is_none()) {
                *s = None;
            }
        });
        if page.get_untracked() != to {
            page.set(to);
        }
    };
    let forms = forms::start(nav, changes, read, open, page, Callback::new(go));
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
            page.set(Page::Inventory);
            find.clear();
            changes.forget();
            forms.forget();
            history.set((String::new(), HistoryState::Loading));
            form.sending.set(None);
            form.file.set_value(None);
            form.removed.set(Vec::new());
            form.failed.set(None);
            old.set(false);
            state.set(InventoryState::Loading);
        }
        who
    });
    // Choosing Logistics again closes what was open in it.
    Effect::new(move |was: Option<bool>| {
        let shows = pc_section.get() == "logistics" || phone_tool.get() == Some(Tool::Logistics);
        if shows && was.is_some() {
            go(Page::Inventory);
        }
        shows
    });
    // On a phone the list comes back where it was left.
    let left_at = StoredValue::new(0);
    Effect::new(move |was: Option<bool>| {
        let on_list = page.with(|p| *p == Page::Inventory) && !forms.item.open.get();
        if !pc.get_untracked()
            && let Some(app) = document().scrolling_element()
        {
            match (was, on_list) {
                (Some(false), true) => {
                    let y = left_at.get_value();
                    request_animation_frame(move || app.set_scroll_top(y));
                }
                (Some(true), false) => app.set_scroll_top(0),
                _ => {}
            }
        }
        on_list
    });
    Effect::new(move |_| {
        if let Page::Item(id) = page.get() {
            read_history(id);
        }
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
                    .item_photo_link(&s, Some(&id), &file.name(), file.size() as u64)
                    .await
                    .map_err(code)?;
                let progress = say.clone();
                let sent =
                    send_percent(&url, &file, move |p| progress(UploadState::Uploading(p))).await?;
                supa.finish_item_photo(&s, &sent, small.as_deref(), None)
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
    let leave = move || {
        if let Some(app) = document().scrolling_element() {
            left_at.set_value(app.scroll_top());
        }
    };
    let ready = move || {
        shown.with_untracked(|s| match s {
            InventoryState::Ready(inv) => Some(inv.clone()),
            _ => None,
        })
    };
    let tools = InventoryTools {
        inventory: Some(Callback::new(move |_| go(Page::Inventory))),
        categories: Some(Callback::new(move |_| go(Page::Categories))),
        add: Some(Callback::new(move |_| {
            let Some(inv) = ready() else { return };
            leave();
            // The category being looked at, else the open item's.
            let of = Some(find.category.get_untracked())
                .filter(|c| !c.is_empty())
                .or_else(|| inv.item(&open.get_untracked()?)?.category.clone());
            forms.add(&inv, of);
        })),
        item: Some(Callback::new(move |id: String| {
            leave();
            go(Page::Item(id));
        })),
        edit: Some(Callback::new(move |id: String| {
            if let Some(i) = ready().and_then(|inv| inv.item(&id).cloned()) {
                forms.edit(i);
            }
        })),
        // Lending and the loans, a file and its template come with their screens.
        ..Default::default()
    };
    let photo = PhotoActions {
        save,
        send,
        remove,
        undo,
    };
    let said = Signal::derive(move || changes.said.get());
    let to_list = Callback::new(move |_| go(Page::Inventory));
    let one = move |phone: bool| {
        match page.get() {
        Page::Inventory => view! {
            <InventoryScreen state=shown phone=phone offline=waits read_at=read_at open=open grid=grid find=find
                tools=tools thumbs=thumbs form=form photo=photo said=said on_undo=changes.undo on_retry=on_retry
                on_back=Callback::new(move |_| phone_tool.set(None)) />
        }
        .into_any(),
        Page::Item(id) => {
            let of = id.clone();
            let of2 = id.clone();
            let actions = ItemActions {
                write_off: Callback::new(move |(n, why): (u32, String)| {
                    changes.write_off(&id, n, why)
                }),
                undo: changes.undo,
                on_retry,
                history_retry: Callback::new(move |_| {
                    history.update(|(_, h)| *h = HistoryState::Loading);
                    history_again.run(());
                }),
                on_back: to_list,
            };
            let events = Signal::derive(move || {
                history.with(|(of, h)| match h {
                    HistoryState::Ready(l) if *of == of2 => {
                        HistoryState::Ready(changes.with_waiting(&of2, l.clone()))
                    }
                    h if *of == of2 => h.clone(),
                    _ => HistoryState::Loading,
                })
            });
            view! {
                <ItemPage state=shown item=Signal::stored(of) history=events said=said phone=phone offline=waits
                    read_at=read_at tools=tools thumbs=thumbs form=form photo=photo actions=actions />
            }
            .into_any()
        }
        Page::Categories => view! {
            <CategoriesScreen state=shown phone=phone offline=waits read_at=read_at said=said tools=tools
                form=forms.category actions=CategoryActions {
                    save: forms.save_category,
                    merge: changes.merge,
                    remove: changes.remove_category,
                    undo: changes.undo,
                    on_retry,
                    on_back: Callback::new(move |_| phone_tool.set(None)),
                } />
        }
        .into_any(),
    }
    };
    let form_view = move |phone: bool| {
        view! {
            <ItemFormView form=forms.item state=shown phone=phone offline=waits thumbs=thumbs
                actions=FormActions { send: forms.send_photo, drop: forms.drop_photo, save: forms.save, remove: forms.remove } />
        }
        .into_any()
    };
    let form_open = Memo::new(move |_| forms.item.open.get());
    let screen = move |phone: bool| {
        view! {
            {move || if phone && form_open.get() { form_view(true) } else { one(phone) }}
            {(!phone).then(|| form_view(false))}
            <RemoveBlocked blocked=forms.item.blocked on_loans=None />
        }
    };
    Section {
        screen: Callback::new(move |phone| screen(phone).into_any()),
        full: Signal::derive(move || form_open.get() || page.with(|p| matches!(p, Page::Item(_)))),
        page,
    }
}
