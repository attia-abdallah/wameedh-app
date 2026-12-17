//! P1.23 Publish (vision 7, "missing-info check, not blocking"). From the workshop editor's
//! Publish: when parts are missing, a dialog lists each with what publishing without it
//! means (PC 59:4298), Not yet or Publish anyway; publishing (140:14662) and not published
//! (140:14786, D-500 above the list). Then the published page (phone 59:4414): the check,
//! "Embedded Systems is published", how many can see it and when applications close, its
//! address with Share, Back to the workshop. With every part filled, Publish publishes
//! straight away.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::workshops::{Editor, PARTS, Published};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq)]
pub enum PublishState {
    Ready,
    Publishing,
    Failed(ErrorCode),
    Published(Published),
}

/// Publish's state, kept by the app so the editor and the dialog share it.
#[derive(Clone, Copy)]
pub struct PublishForm {
    /// The missing-parts dialog.
    pub open: RwSignal<bool>,
    pub state: RwSignal<PublishState>,
}

impl PublishForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            state: RwSignal::new(PublishState::Ready),
        }
    }
}

impl Default for PublishForm {
    fn default() -> Self {
        Self::new()
    }
}

/// The parts still missing, in the editor's order.
pub fn missing(e: &Editor) -> Vec<&'static str> {
    PARTS.iter().copied().filter(|p| !e.is_filled(p)).collect()
}

/// The missing-parts dialog (59:4298).
#[component]
pub fn PublishDialog(
    form: PublishForm,
    #[prop(into)] missing: Signal<Vec<&'static str>>,
    on_publish: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("n", missing.with(Vec::len));
        t(ui.lang.get(), "wp-missing", Some(&a))
    });
    let failed = move || match form.state.get() {
        PublishState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code.as_str());
            Some(view! {
                <p class="form-message form-message-error t-label-regular wp-banner" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "wp-failed", Some(&a))}</span>
                </p>
            })
        }
        _ => None,
    };
    let rows = move || {
        let lang = ui.lang.get();
        missing
            .get()
            .into_iter()
            .map(|p| {
                view! {
                    <div class="wp-row">
                        <span class="t-body wp-part">{t(lang, &format!("we-part-{p}"), None)}</span>
                        <span class="t-body wp-without">{t(lang, &format!("wp-without-{p}"), None)}</span>
                    </div>
                }
            })
            .collect_view()
    };
    let busy = Signal::derive(move || form.state.get() == PublishState::Publishing);
    view! {
        <Sheet open=form.open title=title form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    <Button label=tr("wp-not-yet") kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| form.open.set(false)) />
                    <Button label=tr("wp-anyway") kind=ButtonKind::Primary busy=busy on_click=on_publish />
                </div>
            }.into_any())>
            <div class="wp">
                {failed}
                <div class="wp-list">{rows}</div>
                <p class="t-body wp-body">{tr("wp-body")}</p>
            </div>
        </Sheet>
    }
}

/// The address the workshop is shared by.
pub fn address(slug: &str) -> String {
    format!("wameedh.tech/w/{slug}")
}

/// The phone's share sheet where there is one, else copied.
pub fn share(slug: &str) {
    let url = format!("https://{}", address(slug));
    let nav = window().navigator();
    if js_sys::Reflect::has(&nav, &"share".into()).unwrap_or(false) {
        let data = web_sys::ShareData::new();
        data.set_url(&url);
        let _ = nav.share_with_data(&data);
    } else {
        let _ = nav.clipboard().write_text(&url);
    }
}

/// The published page (59:4414).
#[component]
pub fn PublishedPage(
    editor: Editor,
    published: Published,
    phone: bool,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let name = editor.name.clone();
    let title = move || {
        let mut a = FluentArgs::new();
        a.set("name", name.clone());
        t(ui.lang.get(), "wp-published", Some(&a))
    };
    let see = published.see;
    let line = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("n", see);
        let mut line = t(lang, "wp-see", Some(&a));
        if let Some((k, a)) = crate::screens::workshop_editor::closing(lang, &editor) {
            line.push(' ');
            line.push_str(&t(lang, &format!("wp-closes-{k}"), Some(&a)));
        }
        line
    };
    let slug = published.slug.clone();
    let at = address(&slug);
    view! {
        <div class="wpp" class:wpp-phone=phone>
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <div class="wpp-body">
                <IconView icon=Icon::Check size=32 />
                <h1 class="t-large-title wpp-title">{title}</h1>
                <p class="t-body wpp-line">{line}</p>
                <div class="wpp-link">
                    <span class="t-code wpp-address" dir="ltr">{at}</span>
                    <IconButton icon=Icon::Share label=tr("wp-share")
                        on_click=Callback::new(move |_| share(&slug)) />
                </div>
                <Button label=tr("wp-back") kind=ButtonKind::Secondary on_click=on_back />
            </div>
        </div>
    }
}
