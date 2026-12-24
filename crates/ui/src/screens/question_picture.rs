//! The picture or GIF between an application form's questions (Figma 406:67175 in the
//! question's editor, 406:67443 and 453:42234 as applicants see it), with the states drawn
//! on 24 Dec: none yet, uploading, stopped, none chosen.
//!
//! In the editor it goes to the club's Drive as soon as it is chosen and belongs to the
//! question once the question is saved; one taken off, or never saved, goes to the Drive's
//! trash. Applicants see all of it at its own shape: a circuit they must read isn't cropped.

use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, UploadRow, UploadState};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::artwork;
use crate::screens::media::{Thumbs, when_seen};

const KINDS: [&str; 4] = ["image/jpeg", "image/png", "image/webp", "image/gif"];

/// The pictures of forms by their id (an empty address: it couldn't be had), and what sends
/// the one chosen in the editor.
#[derive(Clone, Copy)]
pub struct QuestionPictures {
    pub shown: Thumbs,
    pub send: Callback<()>,
}

/// The picture of the question being edited.
#[derive(Clone, Copy)]
pub struct PictureForm {
    pub picture: RwSignal<Option<String>>,
    /// The file on its way: its name and size, and how it goes.
    pub sending: RwSignal<Option<(String, UploadState)>>,
    pub file: StoredValue<Option<web_sys::File>, LocalStorage>,
    /// Changes with every file chosen, and when one is no longer wanted.
    pub turn: StoredValue<u32>,
    /// Save was pressed without one.
    pub missing: RwSignal<bool>,
}

impl PictureForm {
    pub fn new() -> Self {
        Self {
            picture: RwSignal::new(None),
            sending: RwSignal::new(None),
            file: StoredValue::new_local(None),
            turn: StoredValue::new(0),
            missing: RwSignal::new(false),
        }
    }
    /// Another question's editor opens, with the picture it has.
    pub fn fill(&self, picture: Option<String>) {
        self.turn.update_value(|n| *n += 1);
        self.picture.set(picture);
        self.sending.set(None);
        self.file.set_value(None);
        self.missing.set(false);
    }
    pub fn uploading(&self) -> bool {
        self.sending.with(|s| {
            s.as_ref()
                .is_some_and(|(_, st)| matches!(st, UploadState::Uploading(_)))
        })
    }
}

impl Default for PictureForm {
    fn default() -> Self {
        Self::new()
    }
}

/// Why it wasn't taken, and whether trying again can help.
pub fn refused(lang: Lang, code: &str) -> UploadState {
    match code {
        "F-415" => UploadState::Failed {
            caption: crate::controls::wrong_type(lang, &t(lang, "fq-picture-kinds", None), false),
            retry: false,
        },
        _ => artwork::refused(lang, code),
    }
}

fn check(mime: &str, size: f64) -> Option<&'static str> {
    if KINDS.contains(&mime) {
        artwork::check("image/png", size)
    } else {
        Some("F-415")
    }
}

/// The picture under the Type box: chosen, changed, removed.
#[component]
pub fn PictureEditor(form: PictureForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let pictures = use_context::<QuestionPictures>();
    let send = move || {
        if let Some(p) = pictures {
            p.send.run(());
        }
    };
    let input = NodeRef::<leptos::html::Input>::new();
    let choose = Callback::new(move |_| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        // The same file can be chosen again.
        i.set_value("");
        let Some(f) = file else { return };
        let why = check(&f.type_(), f.size());
        let mb = (f.size() / 1_000_000.0).max(0.1);
        form.turn.update_value(|n| *n += 1);
        form.missing.set(false);
        form.sending.set(Some(match why {
            Some("F-415") => (f.name(), refused(ui.lang.get_untracked(), "F-415")),
            Some(code) => (
                format!("{}, {mb:.1} MB", f.name()),
                refused(ui.lang.get_untracked(), code),
            ),
            None => (
                format!("{}, {mb:.1} MB", f.name()),
                UploadState::Uploading(0),
            ),
        }));
        if why.is_none() {
            form.file.set_value(Some(f));
            send();
        }
    };
    let row = move || {
        form.sending.with(Option::is_some).then(|| {
            view! {
                <UploadRow name=Signal::derive(move || form.sending.get().map(|s| s.0).unwrap_or_default())
                    state=Signal::derive(move || form.sending.get().map_or(UploadState::Saved, |s| s.1))
                    on_retry=Callback::new(move |_| send()) />
            }
        })
    };
    let uploading = Memo::new(move |_| form.uploading());
    let shown = move || {
        match form.picture.get() {
        Some(id) => view! {
            <QuestionPicture picture=id class="fq-picture" />
            <div class="wk-art-tools" class:wk-art-hidden=uploading>
                <Button label=tr("wk-art-change") kind=ButtonKind::Secondary on_click=choose />
                <Button label=tr("up-remove") kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| form.fill(None)) />
            </div>
        }
        .into_any(),
        None => (!uploading.get())
            .then(|| {
                view! {
                    <div class="wk-art-choose">
                        <Button label=tr("fq-picture-choose") kind=ButtonKind::Secondary on_click=choose />
                    </div>
                }
            })
            .into_any(),
    }
    };
    let missing = move || {
        form.missing.get().then(|| {
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{tr("fq-picture-missing")}</span>
                </p>
            }
        })
    };
    view! {
        <input type="file" accept=KINDS.join(",") hidden node_ref=input on:change=on_pick />
        {row}
        {shown}
        {missing}
        <p class="t-caption fq-note">{tr("fq-picture-note")}</p>
    }
}

/// One picture by its id, fetched when it comes on screen. `alt` when no caption says it.
#[component]
pub fn QuestionPicture(
    picture: String,
    class: &'static str,
    #[prop(optional, into)] alt: Signal<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let pictures = use_context::<QuestionPictures>();
    let node = NodeRef::<leptos::html::Span>::new();
    let id = StoredValue::new(picture);
    when_seen(
        node,
        Callback::new(move |_| {
            if let Some(p) = pictures {
                let id = id.get_value();
                if !p.shown.urls.with_untracked(|u| u.contains_key(&id)) {
                    p.shown.want.run(id);
                }
            }
        }),
    );
    let url = Memo::new(move |_| {
        pictures.and_then(|p| p.shown.urls.with(|u| id.with_value(|i| u.get(i).cloned())))
    });
    view! {
        <span class=format!("q-picture {class}") class:sk=move || url.get().is_none()
            class:q-picture-here=move || url.get().is_some_and(|u| !u.is_empty())
            class:q-picture-none=move || url.get().is_some_and(|u| u.is_empty()) node_ref=node>
            {move || match url.get() {
                Some(u) if u.is_empty() => view! {
                    <span class="t-caption" role="status">{t(ui.lang.get(), "af-picture-failed", None)}</span>
                }
                .into_any(),
                Some(u) => view! { <img src=u alt=alt /> }.into_any(),
                None => ().into_any(),
            }}
        </span>
    }
}

/// `#wf-qpicture*`: the drawn states of the picture being sent.
#[cfg(debug_assertions)]
pub fn sample(form: &PictureForm, state: &str) {
    let lang = expect_context::<Ui>().lang.get_untracked();
    let name = "circuit.png, 1.2 MB".to_string();
    match state {
        "pictureuploading" => form.sending.set(Some((name, UploadState::Uploading(62)))),
        "picturestopped" => form.sending.set(Some((name, refused(lang, "F-500")))),
        "picturebig" => form.sending.set(Some((
            "circuit.gif, 14.2 MB".into(),
            refused(lang, "F-413"),
        ))),
        "picturewrong" => form
            .sending
            .set(Some(("circuit.pdf".into(), refused(lang, "F-415")))),
        "picturemissing" => form.missing.set(true),
        _ => {}
    }
}

#[cfg(debug_assertions)]
pub fn debug_pictures() -> QuestionPictures {
    let urls = RwSignal::new(std::collections::HashMap::new());
    QuestionPictures {
        shown: Thumbs {
            urls,
            want: Callback::new(move |id: String| {
                // The whole photo, 1600 x 1067: Media's stand-ins are small squares.
                let u = crate::screens::public_profile::bytes_url(include_bytes!(
                    "../../assets/debug-media/circuit.jpg"
                ));
                urls.update(|m| {
                    m.insert(id, u.unwrap_or_default());
                });
            }),
        },
        send: Callback::new(|_| {}),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_or_gif_is_checked_before_it_is_sent() {
        assert_eq!(check("image/gif", 10_000_000.0), None);
        assert_eq!(check("image/webp", 5.0), None);
        assert_eq!(check("image/png", 10_000_001.0), Some("F-413"));
        assert_eq!(check("image/svg+xml", 5.0), Some("F-415"));
    }
}
