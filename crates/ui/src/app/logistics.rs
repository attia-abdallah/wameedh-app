//! Logistics: the inventory (P9.01), read when it opens and kept on the device for offline;
//! an item's page (P9.02) with its history; the categories (P9.08); an item's photo, changed,
//! removed or saved. `loans` has the loans (P9.04 to P9.07); `changes` writes off, removes and
//! merges, each with its Undo; `forms` adds and edits; `files` adds a stock sheet (P9.10);
//! `components` has the public list (P9.11).

mod changes;
pub mod components;
mod files;
mod forms;
mod loans;
mod reminder;

use super::{Nav, Route, Screen};
use crate::controls::UploadState;
use crate::prefs;
use crate::screens::logistics_back::BackView;
use crate::screens::logistics_borrower::{BorrowerActions, BorrowerScreen, LinkView};
use crate::screens::logistics_categories::{CategoriesScreen, CategoryActions};
use crate::screens::logistics_correct::CorrectView;
use crate::screens::logistics_export::{ExportView, InventoryExport};
use crate::screens::logistics_file::{FileActions, FileScreen, save_template};
use crate::screens::logistics_form::{FormActions, ItemFormView, RemoveBlocked};
use crate::screens::logistics_group::GroupEdit;
use crate::screens::logistics_inventory::{Find, InventoryScreen, InventoryState, InventoryTools};
use crate::screens::logistics_item::{HistoryState, ItemActions, ItemPage};
use crate::screens::logistics_lend::LendView;
use crate::screens::logistics_loans::{LoansActions, LoansScreen};
use crate::screens::logistics_photo::{PhotoActions, PhotoForm, refused};
use crate::screens::media::Thumbs;
use crate::screens::shell::{TabId, Tool};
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
    /// The items' photos, for My loans too.
    pub thumbs: Thumbs,
    /// The public components, in Club too (P9.11).
    pub components: components::PublicList,
    /// Opens an item from another section, with what its Back does.
    pub item_from: Callback<(String, Callback<()>)>,
    /// Opens Lend with nothing picked, for Ctrl K.
    pub lend: Callback<()>,
}

/// What is open in Logistics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Page {
    Inventory,
    /// An item's own page, by its id.
    Item(String),
    Categories,
    /// Adding a stock sheet, or what one added, by its id.
    File(Option<String>),
    /// Where the public list is changed (P9.11).
    Components,
    Loans,
    /// A borrower's page, by its id.
    Borrower(String),
}

/// Where Back goes: the pages behind the one that is open, the last one the nearest. Going
/// back to it takes it out; the two lists start again.
fn step(trail: &mut Vec<Page>, from: Page, to: &Page) {
    use Page::{Borrower, File, Inventory, Loans};
    if matches!(to, Inventory | Loans) {
        trail.clear();
    } else if trail.last() == Some(to) {
        trail.pop();
    } else if !matches!(
        (&from, to),
        // The same page with what it became.
        (File(_), File(_)) | (Borrower(_), Borrower(_))
    ) {
        trail.push(from);
    }
}

pub fn start(
    nav: Nav,
    tasks: super::tasks::Section,
    catalogue: RwSignal<wameedh_supa::people::Catalogue>,
) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        pc,
        route,
        tab,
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
    // The loans are read with it.
    let tick = RwSignal::new(0u32);
    let read = move || async move {
        tick.update(|n| *n += 1);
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
    let exporting = InventoryExport::new();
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
    let trail = StoredValue::new(Vec::<Page>::new());
    // Who opened an item from another section, for the Back of its first page.
    let elsewhere = StoredValue::new(None::<Callback<()>>);
    Effect::new(move |was: Option<Page>| {
        let now = page.get();
        if let Some(was) = was.filter(|w| *w != now) {
            trail.update_value(|t| step(t, was, &now));
            if matches!(now, Page::Inventory | Page::Loans) {
                elsewhere.set_value(None);
            }
        }
        now
    });
    let back = Callback::new(move |_: ()| {
        if let Some(to) = trail.with_value(|t| t.last().cloned()) {
            return go(to);
        }
        if let Some(there) = elsewhere.try_update_value(Option::take).flatten() {
            return there.run(());
        }
        go(match page.get_untracked() {
            Page::Borrower(_) => Page::Loans,
            _ => Page::Inventory,
        });
    });
    let item_from = Callback::new(move |(id, there): (String, Callback<()>)| {
        route.set(Route::Tabs);
        if pc.get_untracked() {
            pc_section.set("logistics");
        } else {
            tab.set(TabId::Manage);
        }
        // Choosing a section closes what was open in it: the item opens after that.
        let next = std::time::Duration::ZERO;
        set_timeout(
            move || {
                if !pc.get_untracked() {
                    phone_tool.set(Some(Tool::Logistics));
                }
                set_timeout(
                    move || {
                        go(Page::Item(id));
                        // After the page's own Effect: there is nothing behind it here.
                        request_animation_frame(move || {
                            trail.try_update_value(Vec::clear);
                            elsewhere.try_update_value(|e| *e = Some(there));
                        });
                    },
                    next,
                );
            },
            next,
        );
    });
    let forms = forms::start(nav, changes, read, open, page, Callback::new(go));
    let sheets = files::start(nav, changes, read, page, Callback::new(go));
    let public = components::start(nav, page, open, thumbs, catalogue);
    let lent = loans::start(
        nav,
        changes,
        page,
        tick,
        Callback::new(go),
        tasks.start_with,
    );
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
            sheets.forget();
            public.forget.run(());
            exporting.close();
            lent.forget.run(());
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
        let on_list = page.with(|p| *p == Page::Inventory)
            && ![forms.item.open, lent.lend.open, lent.back.open]
                .iter()
                .any(|o| o.get());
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
    Effect::new(move |_| match page.get() {
        Page::Item(id) => read_history(id),
        Page::File(Some(id)) => sheets.load.run(id),
        _ => {}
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
        loans: Some(Callback::new(move |_| go(Page::Loans))),
        lend: Some(Callback::new(move |id: String| {
            leave();
            lent.open_lend.run(Some(id));
        })),
        add_more: Some(Callback::new(move |(id, n): (String, u32)| {
            changes.add_more(id, n)
        })),
        loan: Some(Callback::new(move |id| lent.open_back.run((id, None)))),
        told: Some(lent.told),
        public: Some(public.of_item),
        export: Some(Callback::new(move |_| {
            leave();
            exporting.start(find);
        })),
        components: {
            let open = Callback::new(move |_| go(Page::Components));
            Signal::derive(move || {
                let may = account.powers.with(|p| p.get("components").edit);
                may.then_some(open)
            })
        },
        from_file: Some(sheets.open),
        template: Some(Callback::new(move |_| {
            save_template(ui.lang.get_untracked())
        })),
    };
    let photo = PhotoActions {
        save,
        send,
        remove,
        undo,
    };
    let said = Signal::derive(move || changes.said.get());
    let to_list = Callback::new(move |_| go(Page::Inventory));
    let loans_wait = Signal::derive(move || offline.get() || lent.old.get());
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
                on_back: back,
                file: Some(Callback::new(move |id| go(Page::File(Some(id))))),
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
            <CategoriesScreen state=shown phone=phone offline=waits read_at=read_at said=said
                form=forms.category actions=CategoryActions {
                    save: forms.save_category,
                    merge: changes.merge,
                    remove: changes.remove_category,
                    undo: changes.undo,
                    on_retry,
                    on_back: back,
                } />
        }
        .into_any(),
        Page::Components => public.managing.run(phone),
        Page::File(id) => {
            let done = id.is_some();
            view! {
                <FileScreen form=sheets.form state=shown done=done phone=phone offline=waits read_at=read_at said=said
                    thumbs=thumbs actions=FileActions {
                        choose: sheets.choose,
                        add: sheets.add,
                        cancel: sheets.cancel,
                        to_inventory: to_list,
                        on_back: back,
                        undo: sheets.undo,
                        on_retry: Callback::new(move |_| match &id {
                            Some(id) => sheets.load.run(id.clone()),
                            None => on_retry.run(()),
                        }),
                        send_photos: sheets.send_photos,
                        notice_undo: changes.undo,
                    } />
            }
            .into_any()
        }
        Page::Loans => view! {
            <LoansScreen state=lent.list moves=lent.moves show=lent.show words=lent.words phone=phone offline=loans_wait
                read_at=lent.read_at said=said tools=tools today=crate::screens::tickets::today() actions=LoansActions {
                    take_back: lent.open_back,
                    item: Callback::new(move |id: String| go(Page::Item(id))),
                    correct: Callback::new(move |m| lent.correct.start(m)),
                    borrower: Callback::new(move |id: String| go(Page::Borrower(id))),
                    lend: Callback::new(move |_| lent.open_lend.run(None)),
                    undo: changes.undo,
                    on_retry: lent.on_retry,
                    on_back: Callback::new(move |_| phone_tool.set(None)),
                } />
        }
        .into_any(),
        Page::Borrower(_) => view! {
            <BorrowerScreen state=lent.borrower edits=lent.edits phone=phone offline=loans_wait said=said thumbs=thumbs
                today=crate::screens::tickets::today() receipt=lent.receipt actions=BorrowerActions { on_back: back, ..lent.on_borrower } />
        }
        .into_any(),
    }
    };
    let form_view = move |phone: bool| {
        view! {
            <ItemFormView form=forms.item state=shown phone=phone offline=waits thumbs=thumbs
                actions=FormActions { send: forms.send_photo, drop: forms.drop_photo, save: forms.save, save_category: forms.save_new_category,
                    remove: forms.remove } />
        }
        .into_any()
    };
    let lend_view = move |phone: bool| {
        view! {
            <LendView form=lent.lend state=shown phone=phone offline=loans_wait today=crate::screens::tickets::today()
                thumbs=thumbs on_lend=lent.send_lend />
        }
        .into_any()
    };
    let back_view = move |phone: bool| {
        view! {
            <BackView form=lent.back state=shown pardons=lent.pardons phone=phone offline=loans_wait
                today=crate::screens::tickets::today() thumbs=thumbs on_go=lent.send_back />
        }
        .into_any()
    };
    let correct_view = move |phone: bool| {
        view! {
            <CorrectView form=lent.correct state=shown phone=phone offline=loans_wait today=crate::screens::tickets::today()
                thumbs=thumbs on_go=lent.send_correct />
        }
        .into_any()
    };
    let link_view = move |phone: bool| {
        view! { <LinkView form=lent.link phone=phone offline=loans_wait on_link=lent.send_link /> }
            .into_any()
    };
    let group_view = move |phone: bool| {
        view! { <GroupEdit form=lent.group phone=phone offline=loans_wait on_save=lent.send_group /> }
            .into_any()
    };
    // On a phone each form is the page.
    let over = Memo::new(move |_| {
        [
            (forms.item.open, "item"),
            (lent.lend.open, "lend"),
            (lent.back.open, "back"),
            (lent.correct.open, "correct"),
            (lent.link.open, "link"),
            (lent.group.open, "group"),
        ]
        .into_iter()
        .find(|(o, _)| o.get())
        .map(|(_, k)| k)
    });
    let to_loans = Callback::new(move |_: ()| go(Page::Loans));
    let screen = move |phone: bool| {
        view! {
            {move || match over.get().filter(|_| phone) {
                Some("item") => form_view(true),
                Some("lend") => lend_view(true),
                Some("back") => back_view(true),
                Some("correct") => correct_view(true),
                Some("link") => link_view(true),
                Some(_) => group_view(true),
                None => one(phone),
            }}
            {(!phone).then(|| view! { {form_view(false)}{lend_view(false)}{back_view(false)}{correct_view(false)}{link_view(false)}{group_view(false)}})}
            <ExportView export=exporting state=shown thumbs=thumbs />
            {lent.reminder.view()}
            <RemoveBlocked blocked=forms.item.blocked on_loans=Some(to_loans) />
        }
    };
    Section {
        screen: Callback::new(move |phone| screen(phone).into_any()),
        full: Signal::derive(move || {
            over.get().is_some()
                || page.with(|p| matches!(p, Page::Item(_) | Page::File(_) | Page::Borrower(_)))
        }),
        page,
        thumbs,
        components: public,
        item_from,
        lend: Callback::new(move |_| lent.open_lend.run(None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_goes_where_you_came_from() {
        let item = || Page::Item("i".into());
        let who = || Page::Borrower("b".into());
        let mut t = vec![];
        step(&mut t, Page::Loans, &who());
        step(&mut t, who(), &item());
        assert_eq!(t, [Page::Loans, who()]);
        step(&mut t, item(), &who());
        assert_eq!(t, [Page::Loans], "back on the borrower, Loans is next");
        // Linked to an account, a borrower becomes another one.
        step(&mut t, who(), &Page::Borrower("c".into()));
        step(&mut t, Page::File(None), &Page::File(Some("f".into())));
        assert_eq!(t, [Page::Loans]);
        step(&mut t, who(), &Page::Inventory);
        assert!(t.is_empty());
    }
}
