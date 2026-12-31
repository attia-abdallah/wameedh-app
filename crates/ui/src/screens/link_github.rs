//! P2.20 Link GitHub (R144; Figma 416:59649: phone 416:59650, PC 416:59885), from Settings.
//! What it's for and Link GitHub; once linked, the account and the day, and Unlink, which
//! asks first. What GitHub answered shows as a line under the title. "Repositories you're
//! in" comes with the projects (phase 6).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::auth::LinkedGithub;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ListCard, ListRow, RowEnd, Sheet, SkeletonRow};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::handover::day_with_weekday;
use crate::screens::media::PaneHead;
use crate::shared::drive::open_link;
use crate::shared::load::{Load, load_error};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GithubNote {
    /// GitHub's page is opening.
    Waiting,
    /// G-409: that GitHub account belongs to another Wameedh account.
    Used,
    /// They said no on GitHub's page.
    Cancelled,
    /// G-502, or why it couldn't be asked.
    Failed(String),
    NotUnlinked(String),
}

#[component]
pub fn LinkGithub(
    state: RwSignal<Load<Option<LinkedGithub>>>,
    note: RwSignal<Option<GithubNote>>,
    /// "Unlink GitHub?" is open.
    asking: RwSignal<bool>,
    #[prop(into)] busy: Signal<bool>,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
    on_link: Callback<()>,
    on_unlink: Callback<()>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let waiting = Memo::new(move |_| note.with(|n| *n == Some(GithubNote::Waiting)));
    // Back from GitHub's page with no answer (it was closed): the button can be pressed again.
    let came_back = RwSignal::new(false);
    let focus = window_event_listener(leptos::ev::focus, move |_| came_back.set(true));
    let shown = window_event_listener(leptos::ev::pageshow, move |_| came_back.set(true));
    on_cleanup(move || {
        focus.remove();
        shown.remove();
    });
    let press = Callback::new(move |()| {
        came_back.set(false);
        on_link.run(());
    });
    let link_busy = Signal::derive(move || busy.get() || (waiting.get() && !came_back.get()));
    let line = move || {
        let lang = ui.lang.get();
        note.get().filter(|n| *n != GithubNote::Waiting).map(|n| {
            let (key, code) = match &n {
                GithubNote::Waiting => ("lg-waiting", None),
                GithubNote::Used => ("lg-used", None),
                GithubNote::Cancelled => ("lg-cancelled", None),
                GithubNote::Failed(c) => ("lg-failed", Some(c.clone())),
                GithubNote::NotUnlinked(c) => ("lg-not-unlinked", Some(c.clone())),
            };
            let mut a = FluentArgs::new();
            a.set("code", code.unwrap_or_default());
            let words = t(lang, key, Some(&a));
            if n == GithubNote::Cancelled {
                view! {
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Alert size=18 /><span>{words}</span>
                    </p>
                }
                .into_any()
            } else {
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{words}</span>
                    </p>
                }
                .into_any()
            }
        })
    };
    let link = move || {
        let label = Signal::derive(move || {
            let key = match note.get() {
                Some(GithubNote::Used) => "lg-link-another",
                Some(GithubNote::Failed(_)) => "lg-try-again",
                _ => "lg-link",
            };
            t(ui.lang.get(), key, None)
        });
        view! {
            <p class="t-body lg-why">{tr("lg-why")}</p>
            <Show when=move || waiting.get()><p class="t-body lg-why" role="status">{tr("lg-waiting")}</p></Show>
            <div class:ul-bar=phone class="lg-do"><Button label=label busy=link_busy disabled=offline on_click=press /></div>
        }
    };
    let linked = move |g: LinkedGithub| {
        let lang = ui.lang.get();
        let day = g.since.as_deref().map(|d| day_with_weekday(lang, d));
        let page = format!("https://github.com/{}", g.login);
        view! {
            <ListCard>
                <ListRow title=tr("lg-account") caption=Signal::stored(g.login.clone()) end=RowEnd::Chevron
                    on_click=Callback::new(move |_| { open_link(&page); }) />
                {day.map(|d| view! { <ListRow title=tr("lg-linked") caption=Signal::stored(d) end=RowEnd::Nothing /> })}
            </ListCard>
            <div class:ul-bar=phone class="lg-do">
                <Button label=tr("lg-unlink") kind=ButtonKind::Secondary disabled=offline
                    on_click=Callback::new(move |_| {
                        note.set(None);
                        asking.set(true);
                    }) />
            </div>
        }
    };
    let body = move || match state.get() {
        Load::Loading => view! { <ListCard><SkeletonRow /><SkeletonRow /></ListCard> }.into_any(),
        Load::Error(code) => load_error(ui.lang.get(), "lg-error", code, on_retry),
        Load::Ready(None) => link().into_any(),
        Load::Ready(Some(g)) => linked(g).into_any(),
    };
    view! {
        <section class=if phone { "ul ul-phone lg" } else { "ul lg md-album md-album-pc" }>
            <PaneHead title=Signal::stored("GitHub".to_string()) phone=phone on_back=on_back />
            {line}
            <Show when=move || offline.get()>
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 /><span>{tr("lg-offline")}</span>
                </p>
            </Show>
            {body}
        </section>
        <Sheet open=asking title=tr("lg-unlink-title") body=tr("lg-unlink-body")
            form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <div class="lg-ask">
                    <Button label=tr("edit-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| asking.set(false)) />
                    <Button label=tr("lg-unlink") kind=ButtonKind::Destructive busy=busy disabled=offline on_click=on_unlink />
                </div>
            }.into_any())>
        </Sheet>
    }
}

/// `#lg-*`: Figma's rayan-b.
#[cfg(debug_assertions)]
#[component]
pub fn LinkGithubPreview(state: String, phone: bool) -> impl IntoView {
    let linked = matches!(state.as_str(), "linked" | "unlink" | "notunlinked");
    let nothing = Callback::new(|_: ()| ());
    let st = RwSignal::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(linked.then(|| LinkedGithub {
            identity: String::new(),
            login: "rayan-b".into(),
            since: Some("2026-12-08".into()),
        })),
    });
    let note = RwSignal::new(match state.as_str() {
        "waiting" => Some(GithubNote::Waiting),
        "used" => Some(GithubNote::Used),
        "cancelled" => Some(GithubNote::Cancelled),
        "failed" => Some(GithubNote::Failed("G-502".into())),
        "notunlinked" => Some(GithubNote::NotUnlinked("D-503".into())),
        _ => None,
    });
    view! {
        <LinkGithub state=st note=note asking=RwSignal::new(state == "unlink") busy=false
            offline=Signal::stored(state == "offline") phone=phone
            on_link=nothing on_unlink=nothing on_retry=nothing on_back=nothing />
    }
}
