//! P0.21 Delete account (Figma 32:4703 phone, 135:29886 PC; confirm 131:16068 /
//! 135:30087, deleting 131:16097, error 131:16136, deleted 131:16179). Reached from
//! the last row of Settings. It says what is removed and what is kept (R11: the
//! profile goes, certificates stay valid on the verify page), then the person types
//! their username (their email when they have none: decided 12 Dec) to unlock the
//! button, and confirms once more in a sheet (a dialog on PC). Phone keeps the field
//! and the button at the foot of the screen.

use leptos::prelude::*;
use wameedh_core::ErrorCode;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, SectionHeader, Sheet, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeleteState {
    Full,
    Deleting,
    Error(ErrorCode),
    /// Deleted; true when the email copy went out.
    Deleted(bool),
}

#[component]
pub fn DeleteAccount(
    state: RwSignal<DeleteState>,
    /// The confirm sheet (P0.21 confirm).
    confirming: RwSignal<bool>,
    /// What unlocks the button: the username, or the email without one.
    #[prop(into)]
    expected: Signal<String>,
    /// The account has a username (the field's label says which to type).
    #[prop(into)]
    has_username: Signal<bool>,
    #[prop(optional)] typed: Option<RwSignal<String>>,
    on_back: Callback<()>,
    /// "Delete for good": the screen moves to Deleting and the parent calls the server.
    on_delete: Callback<String>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let typed = typed.unwrap_or_else(|| RwSignal::new(String::new()));
    let matches = Signal::derive(move || {
        let want = expected.get();
        !want.is_empty() && typed.get().trim().eq_ignore_ascii_case(want.trim())
    });
    let label = Signal::derive(move || {
        let id = if has_username.get() {
            "delete-confirm-username"
        } else {
            "delete-confirm-email"
        };
        t(ui.lang.get(), id, None)
    });
    let error = move || match state.get() {
        DeleteState::Error(code) => {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("code", code.as_str());
            Some(t(ui.lang.get(), "delete-error", Some(&a)))
        }
        _ => None,
    };
    let busy = Signal::derive(move || state.get() == DeleteState::Deleting);
    let confirm = Callback::new(move |_| {
        confirming.set(false);
        state.set(DeleteState::Deleting);
        on_delete.run(typed.get_untracked().trim().to_string());
    });

    view! {
        <div class="delete">
            <nav class="auth-nav delete-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <div class="delete-body">
                <Show when=move || matches!(state.get(), DeleteState::Deleted(_))
                    fallback=move || view! {
                        <form class="delete-column" novalidate
                            on:submit=move |ev| { ev.prevent_default(); if matches.get_untracked() { confirming.set(true) } }>
                            <h1 class="delete-title t-large-title">{tr("delete-title")}</h1>
                            <p class="delete-lead t-body-strong">{tr("delete-cant-undo")}</p>
                            {move || error().map(|text| view! {
                                <p class="form-message form-message-error t-label-regular" role="alert">
                                    <IconView icon=Icon::Alert size=18 />
                                    <span>{text}</span>
                                </p>
                            })}
                            <SectionHeader title=tr("delete-removed") />
                            <p class="delete-list t-body">{tr("delete-removed-profile")}</p>
                            <SectionHeader title=tr("delete-kept") />
                            <p class="delete-list t-body">{tr("delete-kept-certificates")}</p>
                            <div class="delete-foot">
                                <TextField label=label value=typed autocomplete="off" disabled=busy />
                                <Button label=tr("delete-button") kind=ButtonKind::Destructive submit=true
                                    busy=busy disabled=Signal::derive(move || !matches.get()) />
                            </div>
                        </form>
                    }>
                    <div class="delete-column">
                        <h1 class="delete-title t-large-title">{tr("delete-done-title")}</h1>
                        <p class="delete-done t-body">{move || {
                            let id = if state.get() == DeleteState::Deleted(true) { "delete-done-body" } else { "delete-done-body-no-email" };
                            t(ui.lang.get(), id, None)
                        }}</p>
                        <div class="delete-close">
                            <Button label=tr("delete-close") kind=ButtonKind::Secondary on_click=on_close />
                        </div>
                    </div>
                </Show>
            </div>
            <Sheet open=confirming title=tr("delete-sheet-title") body=tr("delete-sheet-body") form=true actions_start=true confirm_dialog=true
                actions=Box::new(move || view! {
                    <Button label=tr("delete-keep") kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| confirming.set(false)) />
                    <Button label=tr("delete-for-good") kind=ButtonKind::Destructive on_click=confirm />
                }.into_any()) />
        </div>
    }
}
