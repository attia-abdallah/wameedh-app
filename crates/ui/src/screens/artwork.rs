//! P1.13 Artwork, the part of the workshop editor for its picture (23 Dec, PC 931:97708 to
//! 931:99227, phone 931:97935 to 931:99458): the picture as its box shows it with Change and
//! Remove; Choose a picture when there is none; the upload row while it goes to the club's
//! Drive, refused (F-413, F-415) or stopped (F-500). It saves by itself. Removed: Undo for
//! 6 seconds, then the server takes it away.
//!
//! Also the picture itself, wherever a workshop shows it (P1.01 All, P1.03).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, UploadRow, UploadState};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::{Thumbs, when_seen};

/// The most a picture may weigh, in MB (the server checks it again).
const LIMIT: u32 = 10;

/// The workshops' pictures, held like Media's; each is asked for by `picture_key`. One that
/// can't be had is an empty address, and shows nothing.
#[derive(Clone, Copy)]
pub struct WorkshopPictures(pub Thumbs);

/// A new picture has a new id, so an old copy is never shown for it.
pub fn picture_key(workshop: &str, picture: &str) -> String {
    format!("{workshop}/{picture}")
}

/// A workshop's picture, asked for once it comes into view.
#[component]
pub fn WorkshopPicture(
    workshop: String,
    picture: String,
    /// Where it is: it gives the size.
    class: &'static str,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Span>::new();
    let key = StoredValue::new(picture_key(&workshop, &picture));
    let pictures = use_context::<WorkshopPictures>();
    when_seen(
        node,
        Callback::new(move |_| {
            if let Some(p) = pictures {
                let key = key.get_value();
                if !p.0.urls.with_untracked(|u| u.contains_key(&key)) {
                    p.0.want.run(key);
                }
            }
        }),
    );
    let url = Memo::new(move |_| {
        pictures.and_then(|p| p.0.urls.with(|u| key.with_value(|k| u.get(k).cloned())))
    });
    view! {
        <span class=format!("wk-picture {class}") class:sk=move || url.get().is_none()
            class:wk-picture-none=move || url.get().is_some_and(|u| u.is_empty())
            aria-hidden="true" node_ref=node>
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" /> })}
        </span>
    }
}

/// An upload under way or that failed, for one workshop.
#[derive(Debug, Clone, PartialEq)]
pub struct Sending {
    pub workshop: String,
    /// "embedded-poster.png, 3.1 MB".
    pub name: String,
    pub state: UploadState,
}

/// Kept by the app, so an upload goes on while other parts are open.
#[derive(Clone, Copy)]
pub struct ArtworkForm {
    pub sending: RwSignal<Option<Sending>>,
    /// The file, for Retry.
    pub file: StoredValue<Option<web_sys::File>, LocalStorage>,
    /// Workshops whose picture was just removed, while Undo shows; each with its turn.
    pub removed: RwSignal<Vec<(String, u32)>>,
    /// A removal the server refused: the workshop and the code.
    pub failed: RwSignal<Option<(String, String)>>,
}

impl ArtworkForm {
    pub fn new() -> Self {
        Self {
            sending: RwSignal::new(None),
            file: StoredValue::new_local(None),
            removed: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
        }
    }
    pub fn is_removed(&self, workshop: &str) -> bool {
        self.removed
            .with(|l| l.iter().any(|(w, _)| w.as_str() == workshop))
    }
}

impl Default for ArtworkForm {
    fn default() -> Self {
        Self::new()
    }
}

/// Why the server or the Drive refused it, and whether trying again can help.
pub fn refused(lang: Lang, code: &str) -> UploadState {
    let caption = match code {
        "F-413" => crate::controls::too_large(lang, LIMIT, None),
        "F-415" => crate::controls::wrong_type(lang, &t(lang, "wk-art-kinds", None), false),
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

/// Refused before sending: another type, or over the limit.
pub fn check(mime: &str, size: f64) -> Option<&'static str> {
    if !matches!(mime, "image/jpeg" | "image/png") {
        Some("F-415")
    } else if size > f64::from(LIMIT) * 1_000_000.0 {
        Some("F-413")
    } else {
        None
    }
}

#[component]
pub fn Artwork(
    form: ArtworkForm,
    workshop: String,
    /// Its picture's id.
    picture: Option<String>,
    phone: bool,
    can_edit: bool,
    #[prop(into)] offline: Signal<bool>,
    /// Sends `form.file` for this workshop.
    on_send: Callback<String>,
    on_remove: Callback<String>,
    on_undo: Callback<String>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let id = StoredValue::new(workshop);
    let picture = StoredValue::new(picture);
    let input = NodeRef::<leptos::html::Input>::new();
    let choose = Callback::new(move |_| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let on_pick = move |_| {
        let file = input
            .get_untracked()
            .and_then(|i| i.files())
            .and_then(|f| f.get(0));
        // Picking the same file again must count as a change.
        if let Some(i) = input.get_untracked() {
            i.set_value("");
        }
        let Some(f) = file else { return };
        let why = check(&f.type_(), f.size());
        let mb = (f.size() / 1_000_000.0).max(0.1);
        form.failed.set(None);
        form.sending.set(Some(Sending {
            workshop: id.get_value(),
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
            on_send.run(id.get_value());
        }
    };
    let sending = Memo::new(move |_| {
        form.sending
            .get()
            .filter(|s| id.with_value(|id| *id == s.workshop))
    });
    let uploading = Memo::new(move |_| {
        sending.with(|s| {
            s.as_ref()
                .is_some_and(|s| matches!(s.state, UploadState::Uploading(_)))
        })
    });
    let removed = Memo::new(move |_| id.with_value(|id| form.is_removed(id)));
    let failed = move || {
        let (w, code) = form.failed.get()?;
        (id.with_value(|id| *id == w)).then(|| {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "wk-art-not-removed", Some(&a))}</span>
                </p>
            }
        })
    };
    let has = move || picture.with_value(Option::is_some) && !removed.get();
    let row = move || {
        sending.with(Option::is_some).then(|| {
            view! {
                <UploadRow name=Signal::derive(move || sending.get().map(|s| s.name).unwrap_or_default())
                    state=Signal::derive(move || sending.get().map_or(UploadState::Saved, |s| s.state))
                    on_retry=Callback::new(move |_| on_send.run(id.get_value())) />
            }
        })
    };
    let shown = move || {
        has().then(|| {
            view! {
                <WorkshopPicture workshop=id.get_value() picture=picture.get_value().unwrap_or_default()
                    class="wk-art-picture" />
                {can_edit.then(|| view! {
                    <div class="wk-art-tools" class:wk-art-hidden=uploading>
                        <Button label=tr("wk-art-change") kind=ButtonKind::Secondary disabled=offline on_click=choose />
                        <Button label=tr("up-remove") kind=ButtonKind::Secondary disabled=offline
                            on_click=Callback::new(move |_| {
                                form.failed.set(None);
                                form.sending.set(None);
                                on_remove.run(id.get_value());
                            }) />
                    </div>
                })}
            }
        })
    };
    let undo = move || {
        removed.get().then(|| {
            view! {
                <div class="wk-art-tools" role="status">
                    <span class="t-label-regular">{tr("wk-art-removed")}</span>
                    <Button label=tr("rv-undo") kind=ButtonKind::Secondary
                        on_click=Callback::new(move |_| on_undo.run(id.get_value())) />
                </div>
            }
        })
    };
    let pick = move || {
        (can_edit && !has() && !uploading.get()).then(|| {
            view! {
                <div class="wk-art-choose"><Button label=tr("wk-art-choose") disabled=offline on_click=choose /></div>
            }
        })
    };
    let limits = move || {
        let key = match (can_edit, offline.get(), uploading.get()) {
            (true, true, _) => "wk-art-offline",
            (true, _, true) => return None,
            (true, ..) => "wk-art-limits",
            (false, ..) if has() => return None,
            (false, ..) => "wk-art-media",
        };
        Some(view! { <p class="t-caption wk-art-limits">{t(ui.lang.get(), key, None)}</p> })
    };
    view! {
        <div class="wb" class:wb-phone=phone>
            {phone.then(|| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                </nav>
            })}
            <h2 class=if phone { "t-large-title wb-title" } else { "t-title wb-title" }>{tr("we-part-artwork")}</h2>
            <input type="file" accept="image/jpeg,image/png" hidden node_ref=input on:change=on_pick />
            {failed}
            {row}
            {shown}
            {undo}
            {pick}
            {limits}
        </div>
    }
}

/// `#wk-*`.
#[cfg(debug_assertions)]
pub fn sample(form: &ArtworkForm, state: &str) {
    let sending = |name: &str, state: UploadState| {
        form.sending.set(Some(Sending {
            workshop: "w".into(),
            name: name.into(),
            state,
        }));
    };
    let lang = expect_context::<Ui>().lang.get_untracked();
    match state {
        "uploading" | "changing" => {
            sending("embedded-poster.png, 3.1 MB", UploadState::Uploading(62))
        }
        "stopped" => sending("embedded-poster.png, 3.1 MB", refused(lang, "F-500")),
        "big" => sending("embedded-poster.png, 14.2 MB", refused(lang, "F-413")),
        "wrong" => sending("embedded-poster.pdf", refused(lang, "F-415")),
        "refused" => sending("embedded-poster.png, 3.1 MB", refused(lang, "F-502")),
        "removed" => form.removed.set(vec![("w".into(), 0)]),
        "notremoved" => form.failed.set(Some(("w".into(), "D-503".into()))),
        _ => {}
    }
}

/// The design's stand-in pictures: a sample's picture is its number.
#[cfg(debug_assertions)]
pub fn debug_pictures() -> WorkshopPictures {
    let from = crate::screens::media::debug_thumbs();
    let urls = RwSignal::new(std::collections::HashMap::new());
    WorkshopPictures(Thumbs {
        urls,
        want: Callback::new(move |key: String| {
            let n = key
                .rsplit_once('/')
                .map(|(_, n)| n.to_string())
                .unwrap_or_default();
            from.want.run(n.clone());
            let u = from
                .urls
                .with_untracked(|u| u.get(&n).cloned())
                .unwrap_or_default();
            urls.update(|m| {
                m.insert(key, u);
            });
        }),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_is_checked_before_it_is_sent() {
        assert_eq!(check("image/png", 10_000_000.0), None);
        assert_eq!(check("image/jpeg", 10_000_001.0), Some("F-413"));
        assert_eq!(check("application/pdf", 5.0), Some("F-415"));
    }

    #[test]
    fn trying_again_shows_only_when_it_can_help() {
        let retry = |code| {
            matches!(
                refused(Lang::En, code),
                UploadState::Failed { retry: true, .. }
            )
        };
        assert!(retry("F-500") && retry("F-502") && retry("D-503"));
        assert!(!retry("F-413") && !retry("F-415") && !retry("A-403"));
    }
}
