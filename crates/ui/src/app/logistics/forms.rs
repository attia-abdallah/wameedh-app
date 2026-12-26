//! Adding and editing an item (P9.03) or a category (P9.08). An item's photo is sent as soon
//! as it is picked; it becomes the item's when it is saved, and leaves the Drive when it isn't.

use super::super::Nav;
use super::Page;
use super::changes::Changes;
use crate::screens::logistics_categories::CategoryForm;
use crate::screens::logistics_form::{ItemForm, Picture, Sent, number, photo_refused, tidy};
use crate::screens::logistics_inventory::InventoryState;
use crate::screens::logistics_notice::Notice;
use crate::shared::drive::send_percent;
use leptos::prelude::*;
use std::future::Future;
use wameedh_core::ErrorCode;
use wameedh_supa::logistics::{Inventory, Item, ItemDraft, NotSaved};

#[derive(Clone, Copy)]
pub struct Forms {
    pub item: ItemForm,
    pub category: CategoryForm,
    pub send_photo: Callback<()>,
    pub drop_photo: Callback<()>,
    pub save: Callback<()>,
    pub remove: Callback<()>,
    pub save_category: Callback<()>,
    /// The one made in an item's form.
    pub save_new_category: Callback<()>,
}

impl Forms {
    pub fn add(&self, inv: &Inventory, category: Option<String>) {
        if !self.item.busy.get_untracked() {
            self.item.add(inv, category);
        }
    }

    pub fn edit(&self, item: Item) {
        if !self.item.busy.get_untracked() {
            self.item.edit(item);
        }
    }

    /// Another account is here.
    pub fn forget(&self) {
        self.item.picture.set(Picture::None);
        self.item.open.set(false);
        self.item.blocked.set(None);
        self.category.of.set(None);
    }
}

pub fn start<F: Future<Output = ()> + 'static>(
    nav: Nav,
    changes: Changes,
    read: impl Fn() -> F + Copy + Send + Sync + 'static,
    open: RwSignal<Option<String>>,
    page: RwSignal<Page>,
    go: Callback<Page>,
) -> Forms {
    let Nav {
        account, pc, ui, ..
    } = nav;
    let form = ItemForm::new();
    let category = CategoryForm::new();
    // Each opening of the form is a turn: a photo that gets there after it was closed goes.
    let turn = StoredValue::new(0u32);
    let ready = move || {
        changes.shown.with_untracked(|s| match s {
            InventoryState::Ready(inv) => inv.clone(),
            _ => Inventory::default(),
        })
    };

    // Off the Drive; what was shown of it on this device too.
    let leave = move |p: Picture| {
        let Picture::New(sent) = p else { return };
        if let Some(u) = &sent.url {
            let _ = web_sys::Url::revoke_object_url(u);
        }
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                let _ = supa.leave_item_photo(&s, &sent.drive_id).await;
            }
        });
    };
    let drop_photo = Callback::new(move |_| {
        leave(form.picture.get_untracked());
        form.picture.set(Picture::None);
    });
    // Closed without saving: nothing is left on the Drive.
    Effect::new(move |was: Option<bool>| {
        let now = form.open.get();
        if now != was.unwrap_or(false) && !form.busy.get_untracked() {
            turn.update_value(|n| *n += 1);
            if !now {
                form.sending.set(None);
                form.queued.set(false);
                drop_photo.run(());
            }
        }
        now
    });

    // `then` is told its id once it is saved, or None when it isn't.
    let save_in = move |category: CategoryForm, then: Callback<Option<String>>| {
        if category.busy.get_untracked() {
            return;
        }
        let Some(of) = category.of.get_untracked() else {
            return;
        };
        category.tried.set(true);
        category.refused.set(None);
        if untrack(|| category.problems(&ready()).any()) {
            return then.run(None);
        }
        let name = tidy(&category.name.get_untracked());
        let code = category.code.with_untracked(|c| c.trim().to_uppercase());
        category.busy.set(true);
        leptos::task::spawn_local(async move {
            changes.send_all().await;
            let id = of.map(|c| c.id);
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.save_item_category(&s, id.as_deref(), &name, &code)
                        .await
                }
                Err(code) => Err(code.into()),
            };
            if !matches!(got, Err(NotSaved::Error(_))) {
                read().await;
            }
            category.busy.set(false);
            match got {
                Ok(id) => {
                    category.of.set(None);
                    then.try_run(Some(id));
                }
                Err(why) => {
                    category.refused.set(Some(why));
                    then.try_run(None);
                }
            }
        });
    };
    let save_category =
        Callback::new(move |_| save_in(category, Callback::new(|_: Option<String>| ())));
    // Made in the item's form: it is picked, and Add goes on if it waited for it.
    let go_on = StoredValue::new(None::<Callback<()>>);
    let picked = Callback::new(move |id: Option<String>| {
        let waited = form.queued.get_untracked();
        form.queued.set(false);
        let Some(id) = id else { return };
        form.category.set(id);
        if let Some(save) = go_on.get_value().filter(|_| waited) {
            save.run(());
        }
    });
    let save_new_category = Callback::new(move |_| save_in(form.new_category, picked));

    let save = Callback::new(move |_| {
        if form.busy.get_untracked() || form.queued.get_untracked() {
            return;
        }
        form.tried.set(true);
        form.refused.set(None);
        let inv = ready();
        let p = untrack(|| form.problems(&inv));
        if p.any() {
            return;
        }
        let new = form.new_category;
        if new.of.with_untracked(Option::is_some) {
            let empty = |s: RwSignal<String>| s.with_untracked(|s| s.trim().is_empty());
            if empty(new.name) && empty(new.code) {
                new.of.set(None);
            } else {
                form.queued.set(true);
                return save_new_category.run(());
            }
        }
        if form.sending.with_untracked(Option::is_some) {
            form.queued.set(true);
            return;
        }
        let was = form.item.get_untracked();
        let total = form.total.with_untracked(|t| number(t)).unwrap_or(0);
        let draft = ItemDraft {
            id: was.as_ref().map(|i| i.id.clone()),
            name: tidy(&form.name.get_untracked()),
            category: Some(form.category.get_untracked()).filter(|c| !c.is_empty()),
            code: form.own_code(),
            // Unchanged, what others counted meanwhile stays.
            total: was
                .as_ref()
                .is_none_or(|i| i.total != total)
                .then_some(total),
            description: form.description.with_untracked(|d| d.trim().to_string()),
            fields: form.rows(),
        };
        let picture = form.picture.get_untracked();
        form.busy.set(true);
        leptos::task::spawn_local(async move {
            changes.send_all().await;
            let got: Result<String, NotSaved> = async {
                let (supa, s) = account.server()?;
                match &p.same {
                    Some(to) => {
                        supa.add_to_item(&s, &to.id, &draft).await?;
                        Ok(to.id.clone())
                    }
                    None => supa.save_item(&s, &draft).await,
                }
            }
            .await;
            let id = match got {
                Ok(id) => id,
                Err(why) => {
                    // Someone else took it: the list says so too.
                    if !matches!(why, NotSaved::Error(_)) {
                        read().await;
                    }
                    form.refused.set(Some(why));
                    form.busy.set(false);
                    if !form.open.get_untracked() {
                        form.open.set(true);
                    }
                    return;
                }
            };
            // The item that had the code keeps its own photo.
            let has = p
                .same
                .as_ref()
                .map(|t| inv.item(&t.id).is_some_and(|i| i.photo.is_some()));
            let had = was.as_ref().is_some_and(|i| i.photo.is_some());
            let photo = match (&picture, account.server()) {
                (Picture::New(n), Ok((supa, s))) if has != Some(true) => {
                    let done = supa
                        .finish_item_photo(&s, &n.drive_id, n.small.as_deref(), Some(&id))
                        .await;
                    if let Some(u) = n.url.as_ref().filter(|_| done.is_ok()) {
                        let _ = web_sys::Url::revoke_object_url(u);
                    }
                    if done.is_err() {
                        leave(picture.clone());
                    }
                    done
                }
                (Picture::New(_), Ok(_)) => {
                    leave(picture.clone());
                    Ok(())
                }
                (Picture::None, Ok((supa, s))) if had => supa.remove_item_photo(&s, &id).await,
                (_, Err(code)) => Err(code),
                _ => Ok(()),
            };
            read().await;
            form.picture.set(Picture::None);
            form.busy.set(false);
            form.open.set(false);
            if was.is_none() {
                if pc.get_untracked() {
                    go.run(Page::Inventory);
                    open.set(Some(id.clone()));
                } else {
                    go.run(Page::Item(id.clone()));
                }
            }
            let notice = match (photo, p.same) {
                (Err(code), _) => Some(Notice::WithoutPhoto {
                    name: draft.name,
                    code: code.as_str().into(),
                }),
                (_, Some(to)) => Some(Notice::AddedTo {
                    n: total,
                    dropped: (to.name.to_lowercase() != draft.name.to_lowercase())
                        .then_some(draft.name),
                    name: to.name,
                    code: to.code,
                }),
                _ => None,
            };
            if let Some(n) = notice {
                changes.said.set(Some((n, None)));
            }
        });
    });
    go_on.set_value(Some(save));
    let send_photo = Callback::new(move |_| {
        let Some(file) = form.file.get_value() else {
            return;
        };
        let mine = turn.get_value();
        leptos::task::spawn_local(async move {
            let id = form
                .item
                .with_untracked(|i| i.as_ref().map(|i| i.id.clone()));
            let small = crate::screens::upload_media::small_jpeg(&file).await;
            let got: Result<String, String> = async {
                let code = |c: ErrorCode| c.as_str().to_string();
                let (supa, s) = account.server().map_err(code)?;
                let url = supa
                    .item_photo_link(&s, id.as_deref(), &file.name(), file.size() as u64)
                    .await
                    .map_err(code)?;
                send_percent(&url, &file, |_| ())
                    .await
                    .map_err(str::to_string)
            }
            .await;
            let still = turn.get_value() == mine && form.open.get_untracked();
            match got {
                Ok(drive_id) => {
                    // One this device can't draw shows its name.
                    let url = small
                        .as_ref()
                        .filter(|_| still)
                        .and_then(|_| web_sys::Url::create_object_url_with_blob(&file).ok());
                    let new = Picture::New(Sent {
                        drive_id,
                        small,
                        name: file.name(),
                        url,
                    });
                    if !still {
                        return leave(new);
                    }
                    leave(form.picture.get_untracked());
                    form.picture.set(new);
                    form.sending.set(None);
                    form.file.set_value(None);
                    if form.queued.get_untracked() {
                        form.queued.set(false);
                        save.run(());
                    }
                }
                Err(_) if !still => (),
                Err(code) => {
                    form.photo_error.set(Some(photo_refused(
                        ui.lang.get_untracked(),
                        &code,
                        file.size() / 1_000_000.0,
                    )));
                    form.queued.set(false);
                    form.sending.set(None);
                    form.file.set_value(None);
                }
            }
        });
    });
    let remove = Callback::new(move |_| {
        let Some(i) = form.item.get_untracked() else {
            return;
        };
        form.open.set(false);
        // As it is now, not as it was when the form opened.
        let lent = ready().item(&i.id).map_or(i.lent, |i| i.lent);
        if lent > 0 {
            form.blocked.set(Some((i.name, lent)));
            return;
        }
        if page.with_untracked(|p| *p == Page::Item(i.id.clone())) {
            go.run(Page::Inventory);
        }
        changes.remove(i.id, i.name);
    });

    Forms {
        item: form,
        category,
        send_photo,
        drop_photo,
        save,
        remove,
        save_category,
        save_new_category,
    }
}
