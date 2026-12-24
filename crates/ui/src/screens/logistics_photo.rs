//! An item's photo: beside the list (P9.01), on the item's page (P9.02) and in its form
//! (P9.03). Its options save, change or remove it: a menu on PC, a sheet on a phone (335:36003).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::logistics::Item;

use super::logistics_inventory::one_piece;
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, Sheet, UploadRow, UploadState,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::{Thumbs, when_seen};

/// The most a photo may weigh, in MB (the server checks it again).
pub const LIMIT: u32 = 25;
/// What the file picker offers.
pub const KINDS: &str = "image/jpeg,image/png,image/heic,image/heif,.heic,.heif";
/// A photo on its way, or that didn't get there, for one item.
#[derive(Debug, Clone, PartialEq)]
pub struct Sending {
    pub item: String,
    /// "uno-front.jpg, 3.1 MB".
    pub name: String,
    pub state: UploadState,
}

/// Kept by the section, so a photo goes on while another item is open.
#[derive(Clone, Copy)]
pub struct PhotoForm {
    pub sending: RwSignal<Option<Sending>>,
    /// The file, for Retry.
    pub file: StoredValue<Option<web_sys::File>, LocalStorage>,
    /// Items whose photo was just removed, while Undo shows; each with its turn.
    pub removed: RwSignal<Vec<(String, u32)>>,
    /// What the server refused: the item, the words' key and the code.
    pub failed: RwSignal<Option<(String, &'static str, String)>>,
}

impl PhotoForm {
    pub fn new() -> Self {
        Self {
            sending: RwSignal::new(None),
            file: StoredValue::new_local(None),
            removed: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
        }
    }
    pub fn is_removed(&self, item: &str) -> bool {
        self.removed.with(|l| l.iter().any(|(i, _)| i == item))
    }
}

/// What the item panel does; `phone` never sees it.
#[derive(Clone, Copy)]
pub struct PhotoActions {
    pub save: Callback<Item>,
    /// Sends `form.file` for this item.
    pub send: Callback<String>,
    pub remove: Callback<String>,
    pub undo: Callback<String>,
}

/// Why it was refused, and whether trying again can help.
pub fn refused(lang: Lang, code: &str) -> UploadState {
    let caption = match code {
        "F-413" => crate::controls::too_large(lang, LIMIT, None),
        "F-415" => crate::controls::wrong_type(lang, &t(lang, "inv-photo-kinds", None), false),
        "F-500" => crate::controls::stopped(lang),
        _ => {
            let mut a = FluentArgs::new();
            a.set("code", code.to_string());
            t(lang, "server-error", Some(&a))
        }
    };
    UploadState::Failed {
        caption,
        retry: !matches!(code, "F-413" | "F-415" | "A-403"),
    }
}

/// Refused before sending: another type, or over the limit. By the file's ending, as the
/// server does: browsers often give a HEIC no type.
pub fn check(name: &str, size: f64) -> Option<&'static str> {
    let end = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    if !matches!(end.as_str(), "jpg" | "jpeg" | "png" | "heic" | "heif") {
        Some("F-415")
    } else if size > f64::from(LIMIT) * 1_000_000.0 {
        Some("F-413")
    } else {
        None
    }
}

/// A new photo has a new id, so an old copy is never shown for it.
pub fn photo_key(item: &str, photo: &str) -> String {
    format!("{item}/{photo}")
}

/// An item's photo, asked for once it comes into view. One that can't be had shows nothing.
#[component]
pub fn ItemPhoto(
    item: String,
    photo: String,
    thumbs: Thumbs,
    /// Where it is: it gives the size.
    class: &'static str,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Span>::new();
    let key = StoredValue::new(photo_key(&item, &photo));
    when_seen(
        node,
        Callback::new(move |_| {
            let key = key.get_value();
            if !thumbs.urls.with_untracked(|u| u.contains_key(&key)) {
                thumbs.want.run(key);
            }
        }),
    );
    let url = Memo::new(move |_| thumbs.urls.with(|u| key.with_value(|k| u.get(k).cloned())));
    view! {
        <span class=format!("lg-photo {class}") class:sk=move || url.get().is_none() aria-hidden="true" node_ref=node>
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" /> })}
        </span>
    }
}

/// The item's photo with its options, and what is going on with it. No photo shows nothing.
#[component]
pub fn PhotoBlock(
    item: Signal<Option<Item>>,
    #[prop(into)] edits: Signal<bool>,
    offline: Signal<bool>,
    phone: bool,
    thumbs: Thumbs,
    form: PhotoForm,
    photo: PhotoActions,
    /// The options are open.
    menu: RwSignal<bool>,
    /// Where it is: it gives the size.
    class: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let id =
        Memo::new(move |_| item.with(|i| i.as_ref().map(|i| i.id.clone()).unwrap_or_default()));
    let input = NodeRef::<leptos::html::Input>::new();
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        // Picking the same file again must count as a change.
        i.set_value("");
        let Some(f) = file else { return };
        let why = check(&f.name(), f.size());
        let mb = (f.size() / 1_000_000.0).max(0.1);
        let id = id.get_untracked();
        form.failed.set(None);
        form.sending.set(Some(Sending {
            item: id.clone(),
            name: match why {
                Some("F-415") => f.name(),
                _ => format!("{}, {mb:.1} MB", f.name()),
            },
            state: match why {
                Some(code) => refused(ui.lang.get_untracked(), code),
                None => UploadState::Uploading(0),
            },
        }));
        if why.is_none() {
            form.file.set_value(Some(f));
            photo.send.run(id);
        }
    };
    let sending = Memo::new(move |_| form.sending.get().filter(|s| s.item == id.get()));
    let has_row = Memo::new(move |_| sending.with(Option::is_some));
    let busy = Memo::new(move |_| {
        sending.with(|s| matches!(s, Some(s) if matches!(s.state, UploadState::Uploading(_))))
    });
    let removed = Memo::new(move |_| form.is_removed(&id.get()));
    // Its own memo: the photo stays drawn while the rest of the item changes.
    let picture = Memo::new(move |_| item.with(|i| i.as_ref().and_then(|i| i.photo.clone())));
    let act = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body"
                on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let changes = Memo::new(move |_| edits.get() && !offline.get() && !busy.get());
    // Offline there is nothing it could do.
    let has_actions = Memo::new(move |_| !offline.get());
    let save = Callback::new(move |_| {
        form.failed.set(None);
        if let Some(i) = item.get_untracked() {
            photo.save.run(i)
        }
    });
    let change = Callback::new(move |_| {
        if let Some(i) = input.get_untracked() {
            i.click()
        }
    });
    let remove = Callback::new(move |_| {
        form.failed.set(None);
        form.sending.set(None);
        photo.remove.run(id.get_untracked());
    });
    let photo_box = move || {
        let p = picture.get().filter(|_| !removed.get())?;
        let item_id = id.get_untracked();
        Some(view! {
            <span class="menu-anchor lg-panel-photo" on:keydown=move |ev| if ev.key() == "Escape" && !phone && menu.get_untracked() { ev.stop_propagation(); menu.set(false) }>
                <button type="button" class="lg-panel-picture" aria-haspopup=if phone { "dialog" } else { "menu" } aria-label=tr("inv-photo-options")
                    aria-expanded=move || menu.get().to_string()
                    disabled=move || !has_actions.get()
                    on:click=move |_| menu.update(|o| *o = !*o)>
                    <ItemPhoto item=item_id photo=p thumbs=thumbs class=class />
                </button>
                <Show when=move || !phone && menu.get() && has_actions.get()>
                    <div class="menu-away" on:click=move |_| menu.set(false)></div>
                    <div class="menu md-menu lg-photo-menu" role="menu" aria-label=tr("inv-photo-options")>
                        {act("inv-photo-save", save)}
                        {move || changes.get().then(|| view! {
                            {act("inv-photo-change", change)}
                            {act("inv-photo-remove", remove)}
                        })}
                    </div>
                </Show>
            </span>
        })
    };
    let sheet = phone.then(|| {
        let line = move |key: &'static str, go: Callback<()>| {
            view! {
                <ListRow title=tr(key) end=RowEnd::Chevron
                    on_click=Callback::new(move |_| { menu.set(false); go.run(()) }) />
            }
        };
        view! {
            <Sheet open=menu title=tr("inv-photo") form=true>
                <ListCard>
                    {line("inv-photo-save", save)}
                    {move || changes.get().then(|| view! {
                        {line("inv-photo-change", change)}
                        {line("inv-photo-remove", remove)}
                    })}
                </ListCard>
            </Sheet>
        }
    });
    let failed = move || {
        let (_, key, code) = form.failed.get().filter(|(i, ..)| *i == id.get())?;
        let mut a = FluentArgs::new();
        a.set("code", one_piece(&code));
        Some(view! {
            <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), key, Some(&a))}</span>
            </p>
        })
    };
    let row = move || {
        has_row.get().then(|| view! {
            <UploadRow name=Signal::derive(move || sending.get().map(|s| s.name).unwrap_or_default())
                state=Signal::derive(move || sending.get().map_or(UploadState::Saved, |s| s.state))
                on_retry=Callback::new(move |_| photo.send.run(id.get_untracked())) />
        })
    };
    let undo = move || {
        removed.get().then(|| view! {
            <div class="form-message t-label-regular lg-undo" role="status">
                <span>{tr("inv-photo-removed")}</span>
                <Button label=tr("rv-undo") kind=ButtonKind::Quiet on_click=Callback::new(move |_| photo.undo.run(id.get_untracked())) />
            </div>
        })
    };
    view! {
        <input type="file" accept=KINDS hidden node_ref=input on:change=on_pick />
        {photo_box}
        {row}
        {undo}
        {failed}
        {sheet}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_is_checked_before_it_is_sent() {
        assert_eq!(check("uno.HEIC", 5.0), None);
        assert_eq!(check("uno.jpg", 25_000_001.0), Some("F-413"));
        assert_eq!(check("uno.pdf", 5.0), Some("F-415"));
        assert_eq!(check("uno", 5.0), Some("F-415"));
    }
}
