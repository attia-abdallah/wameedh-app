//! P0.17 Me, its visitor and "account, not a member" states (Figma 32:4095 and
//! 32:4155 phone; PC visitor 591:3150, drawn 11 Dec from the PC Me 32:4414). Sign in
//! lives in Me (screen map): a visitor gets Log in and Create an account; an account
//! sees its name and its own rows. The member card, titles, level and group, points
//! and the loading, offline and error states come with the rest of P0.17.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, ListCard, ListRow, RowEnd, SectionHeader};
use crate::i18n::t;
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
                <ListRow title=tr("settings") end=RowEnd::Chevron on_click=nothing />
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
        let handle = move || {
            account
                .profile
                .with(|p| p.as_ref().and_then(|p| p.username.clone()))
                .map(|u| format!("@{u}"))
        };
        view! {
            <div class="me-identity">
                {move || name().map(|n| view! { <p class="me-name t-title">{n}</p> })}
                {move || handle().map(|h| view! { <p class="me-handle t-body">{h}</p> })}
            </div>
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
                    <ListRow title=tr("me-edit-profile") end=RowEnd::Chevron on_click=nothing />
                    <ListRow title=tr("settings") end=RowEnd::Chevron on_click=nothing />
                </ListCard>
            </div>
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
