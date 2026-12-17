//! P1.24 Upload states (PC 453:47038, phone 59:4444), the pattern every uploader uses:
//! a Surface row, radius 12, 16 in, the file's name and size over a caption.
//! - Uploading: the upload icon, "Uploading to the club's Drive, 62%".
//! - Saved: a check, "Saved", Remove at the end.
//! - Refused or stopped: an error border and icon, the caption in the error colour
//!   (too large, F-413; wrong type, F-415; stopped, F-500 with Retry at the end).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq)]
pub enum UploadState {
    /// Sent so far, 0 to 100.
    Uploading(u8),
    Saved,
    /// Refused before sending, or stopped: the caption says why; `retry` adds Retry.
    Failed {
        caption: String,
        retry: bool,
    },
}

/// "Too large. The limit is 10 MB", with the uploader's own way out after it.
pub fn too_large(lang: Lang, mb: u32, instead: Option<&str>) -> String {
    let mut a = FluentArgs::new();
    a.set("n", mb);
    let mut s = t(lang, "up-too-large", Some(&a));
    if let Some(k) = instead {
        s.push_str(&t(lang, "up-then", None));
        s.push_str(&t(lang, k, None));
    }
    s
}

/// "Not a PDF or image. Export it as PDF" (the second part when PDF is accepted).
pub fn wrong_type(lang: Lang, kinds: &str, pdf: bool) -> String {
    let mut a = FluentArgs::new();
    let article = match lang {
        Lang::En if kinds.starts_with(['a', 'e', 'i', 'o', 'u']) => "an",
        _ => "a",
    };
    a.set("article", article);
    a.set("kinds", kinds.to_string());
    let mut s = t(lang, "up-wrong-type", Some(&a));
    if pdf {
        s.push_str(&t(lang, "up-export-pdf", None));
    }
    s
}

/// "Upload stopped when the connection dropped. Try again" (F-500).
pub fn stopped(lang: Lang) -> String {
    t(lang, "up-stopped", None)
}

#[component]
pub fn UploadRow(
    /// "line-follower-report.pdf, 2.4 MB".
    #[prop(into)]
    name: Signal<String>,
    #[prop(into)] state: Signal<UploadState>,
    #[prop(optional)] on_remove: Option<Callback<()>>,
    #[prop(optional)] on_retry: Option<Callback<()>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let failed = move || matches!(state.get(), UploadState::Failed { .. });
    let icon = move || match state.get() {
        UploadState::Uploading(_) => Icon::Upload,
        UploadState::Saved => Icon::Check,
        UploadState::Failed { .. } => Icon::Alert,
    };
    let caption = move || {
        let lang = ui.lang.get();
        match state.get() {
            UploadState::Uploading(p) => {
                let mut a = FluentArgs::new();
                a.set("p", p);
                t(lang, "up-uploading", Some(&a))
            }
            UploadState::Saved => t(lang, "up-saved", None),
            UploadState::Failed { caption, .. } => caption,
        }
    };
    let end = move || match state.get() {
        UploadState::Saved => on_remove.map(|cb| {
            view! { <Button label=tr("up-remove") kind=ButtonKind::Quiet on_click=cb /> }.into_any()
        }),
        UploadState::Failed { retry: true, .. } => on_retry.map(|cb| {
            view! { <Button label=tr("up-retry") kind=ButtonKind::Quiet on_click=cb /> }.into_any()
        }),
        _ => None,
    };
    view! {
        <div class="upload-row" class:upload-failed=failed
            role=move || failed().then_some("alert")>
            {move || view! { <IconView icon=icon() size=20 /> }}
            <div class="upload-text">
                <span class="t-body upload-name" dir="auto">{name}</span>
                <span class="t-caption upload-caption">{caption}</span>
            </div>
            {end}
        </div>
    }
}
