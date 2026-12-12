//! P0.17 Me (Figma 32:3992 phone, 32:4414 PC): visitor 32:4095 (PC 591:3150), account
//! not a member 32:4155, profile not complete 32:4245, loading 32:4339, offline
//! 131:16220, error 131:16325, long text 131:16438. Sign in lives in Me (screen map): a
//! visitor gets Log in and Create an account; an account sees its name, then
//! "@username. L3, group 2" (each part only when it exists), a card while profile
//! questions are left (Finish opens P0.13), and its own rows. What Me last showed is
//! kept on the device, so it opens offline with the offline note on top. The member
//! card, titles, tickets, certificates and workshops attended join with their phases.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ListCard, ListRow, RowEnd, SectionHeader, SkeletonRow, StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::shell::InboxBell;
use crate::session::Account;

#[component]
pub fn Me(
    /// Phone: Me draws its own title row with the inbox bell (the shell is bare).
    phone: bool,
    #[prop(into)] inbox: Signal<u32>,
    on_inbox: Callback<()>,
    on_log_in: Callback<()>,
    on_create: Callback<()>,
    /// Finish on the "profile not complete" card: opens P0.13.
    on_finish: Callback<()>,
    /// The Edit profile row: opens P0.19.
    on_edit: Callback<()>,
    /// The Settings row: opens P0.20.
    on_settings: Callback<()>,
    #[prop(into)] offline: Signal<bool>,
    /// Extra blocks first in Me (the Add to Home Screen card in iPhone Safari).
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let account = expect_context::<Account>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let none_yet = tr("me-none-yet");
    let nothing = Callback::new(|_| ());

    let visitor = move || {
        view! {
            <p class="me-lead t-body">{tr("me-visitor-lead")}</p>
            <Button label=tr("login-title") on_click=on_log_in />
            <Button label=tr("signup-title") kind=ButtonKind::Secondary on_click=on_create />
            <ListCard>
                <ListRow title=tr("settings") end=RowEnd::Chevron on_click=on_settings />
                <ListRow title=tr("me-about") end=RowEnd::Chevron on_click=nothing />
            </ListCard>
        }
    };
    let signed_in = move || {
        let name = move || {
            account
                .profile
                .with(|p| p.as_ref().map(|p| p.full_name.clone()))
        };
        // "@amina.bk. L3, group 2": each part only when it exists.
        let handle = move || {
            let lang = ui.lang.get();
            account.profile.with(|p| {
                let p = p.as_ref()?;
                let mut parts = Vec::new();
                if let Some(u) = &p.username {
                    parts.push(format!("@{u}"));
                }
                match (&p.level, &p.group) {
                    (Some(l), Some(g)) => {
                        let mut a = fluent_bundle::FluentArgs::new();
                        a.set("level", l.clone());
                        a.set("group", g.clone());
                        parts.push(t(lang, "me-level-group", Some(&a)));
                    }
                    (Some(l), None) => parts.push(l.clone()),
                    (None, Some(g)) => {
                        let mut a = fluent_bundle::FluentArgs::new();
                        a.set("group", g.clone());
                        parts.push(t(lang, "me-group", Some(&a)));
                    }
                    (None, None) => {}
                }
                if parts.is_empty() {
                    return None;
                }
                // An Arabic line that opens with "@name" starts from the right.
                let mark = if lang == wameedh_core::Lang::Ar {
                    "\u{200E}"
                } else {
                    ""
                };
                Some(format!("{mark}{}", parts.join(". ")))
            })
        };
        let left = move || account.profile.with(|p| p.as_ref().map_or(0, |p| p.left));
        let left_text = Signal::derive(move || {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("n", left());
            t(ui.lang.get(), "me-left", Some(&a))
        });
        let loading = move || {
            account.profile.with(Option::is_none) && account.profile_error.with(Option::is_none)
        };
        let error_body = Signal::derive(move || {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set(
                "code",
                account.profile_error.get().map_or("D-503", |c| c.as_str()),
            );
            t(ui.lang.get(), "me-error-body", Some(&a))
        });
        let rows = move || {
            view! {
                <Show when=move || { left() > 0 }>
                    <div class="me-left">
                        <p class="t-label-regular">{left_text}</p>
                        <Button label=tr("me-finish") kind=ButtonKind::Quiet on_click=on_finish />
                    </div>
                </Show>
                <div class="me-group">
                    <SectionHeader title=tr("me-yours") />
                    <ListCard>
                        <ListRow title=tr("me-tickets") caption=none_yet end=RowEnd::Chevron on_click=nothing />
                        <ListRow title=tr("me-certificates") caption=none_yet end=RowEnd::Chevron on_click=nothing />
                    </ListCard>
                </div>
                <div class="me-group">
                    <SectionHeader title=tr("me-account") />
                    <ListCard>
                        <ListRow title=tr("me-edit-profile") end=RowEnd::Chevron on_click=on_edit />
                        <ListRow title=tr("settings") end=RowEnd::Chevron on_click=on_settings />
                    </ListCard>
                </div>
            }
        };
        view! {
            <Show when=move || offline.get()>
                <p class="form-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{tr("me-offline")}</span>
                </p>
            </Show>
            <Show when=move || !loading() fallback=|| view! {
                <div class="me-loading">
                    <SkeletonRow /><SkeletonRow /><SkeletonRow /><SkeletonRow /><SkeletonRow />
                </div>
            }>
                <div class="me-identity">
                    {move || name().map(|n| view! { <p class="me-name t-title">{n}</p> })}
                    {move || handle().map(|h| view! { <p class="me-handle t-body">{h}</p> })}
                </div>
                // Offline, what the device remembers stays; otherwise a failed load says so.
                <Show when=move || offline.get() || account.profile_error.with(Option::is_none) fallback=move || view! {
                    <StateBlock icon=Icon::Alert title=tr("me-error-title") body=error_body
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary
                                on_click=Callback::new(move |_| account.load_profile()) />
                        }.into_any()) />
                }>
                    {rows}
                </Show>
            </Show>
        }
    };

    view! {
        <div class="me" class:me-pc=!phone>
            <div class="me-head">
                <h1 class="me-title t-large-title">{tr("tab-me")}</h1>
                {phone.then(|| view! { <InboxBell count=inbox on_click=on_inbox /> })}
            </div>
            {children.map(|c| c())}
            <Show when=move || account.signed_in() fallback=visitor>
                {signed_in}
            </Show>
        </div>
    }
}
