//! P0.21 Delete account (Figma 32:4703 phone, 135:29886 PC; code 131:16068 / 135:30087,
//! deleting 131:16097, error 131:16136, deleted 131:16179). Reached from the last row
//! of Settings. It says what is removed and what is kept (R11: the profile goes,
//! certificates stay valid on the verify page). abdallah, 12 Dec: typing and an email
//! code, and a way out on every step. The person types their username (their email when
//! they have none) and asks for a code; the code step takes the 6 digits (10 minutes,
//! 5 tries, as P0.12) and deletes. "Keep my account" sits beside the destructive
//! button on both steps; the back arrow on the code step returns to the typing step,
//! where a new code can be asked.

use leptos::prelude::*;
use wameedh_core::ErrorCode;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, CodeField, IconButton, SectionHeader, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DeleteState {
    /// Step 1: type the username.
    Full,
    /// "Email me a code" is on its way.
    Sending,
    /// Step 1 failed (N-500 when Gmail refused, D-503 offline).
    NotSent(ErrorCode),
    /// Step 2: the code went out.
    Code,
    Wrong,
    Expired,
    TooMany,
    Deleting,
    /// Step 2 failed; nothing changed.
    Error(ErrorCode),
    /// Deleted; true when the email copy went out.
    Deleted(bool),
}

impl DeleteState {
    pub fn on_code_step(self) -> bool {
        matches!(
            self,
            Self::Code
                | Self::Wrong
                | Self::Expired
                | Self::TooMany
                | Self::Deleting
                | Self::Error(_)
        )
    }
}

#[component]
pub fn DeleteAccount(
    state: RwSignal<DeleteState>,
    /// Where the code went, as the server masks it ("am…k@gmail.com").
    #[prop(into)]
    sent_to: Signal<String>,
    /// What unlocks the button: the username, or the email without one.
    #[prop(into)]
    expected: Signal<String>,
    /// The account has a username (the field's label says which to type).
    #[prop(into)]
    has_username: Signal<bool>,
    #[prop(optional)] typed: Option<RwSignal<String>>,
    #[prop(optional)] code: Option<RwSignal<String>>,
    /// The back arrow on the typing step, and "Keep my account" on both steps.
    on_back: Callback<()>,
    /// "Email me a code": the screen moves to Sending and the parent calls the server.
    on_send: Callback<String>,
    /// "Delete for good": (typed, code); the screen moves to Deleting.
    on_delete: Callback<(String, String)>,
    on_close: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let typed = typed.unwrap_or_else(|| RwSignal::new(String::new()));
    let code = code.unwrap_or_else(|| RwSignal::new(String::new()));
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
    let coded = move |id: &'static str, code: ErrorCode| {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("code", code.as_str());
        t(ui.lang.get(), id, Some(&a))
    };
    let message = move || match state.get() {
        DeleteState::Error(c) => Some(coded("delete-error", c)),
        DeleteState::NotSent(ErrorCode::N500) => Some(t(ui.lang.get(), "reset-not-sent", None)),
        DeleteState::NotSent(c) => Some(coded("server-error", c)),
        _ => None,
    };
    let code_error = Signal::derive(move || match state.get() {
        DeleteState::Wrong => Some(t(ui.lang.get(), "verify-wrong", None)),
        DeleteState::Expired => Some(t(ui.lang.get(), "delete-expired", None)),
        DeleteState::TooMany => Some(t(ui.lang.get(), "delete-many", None)),
        _ => None,
    });
    let helper = Signal::derive(move || {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("email", sent_to.get());
        t(ui.lang.get(), "delete-code-sent", Some(&a))
    });
    let code_step = Signal::derive(move || state.get().on_code_step());
    let sending = Signal::derive(move || state.get() == DeleteState::Sending);
    let deleting = Signal::derive(move || state.get() == DeleteState::Deleting);
    let blocked =
        Signal::derive(move || matches!(state.get(), DeleteState::Expired | DeleteState::TooMany));
    let code_full = Signal::derive(move || code.with(|c| c.chars().count() == 6));
    let back = Callback::new(move |_| {
        if code_step.get_untracked() && !deleting.get_untracked() {
            code.set(String::new());
            state.set(DeleteState::Full);
        } else {
            on_back.run(());
        }
    });
    let submit = move || {
        if code_step.get_untracked() {
            if code_full.get_untracked() && !blocked.get_untracked() && !deleting.get_untracked() {
                state.set(DeleteState::Deleting);
                on_delete.run((
                    typed.get_untracked().trim().to_string(),
                    code.get_untracked(),
                ));
            }
        } else if matches.get_untracked() && !sending.get_untracked() {
            state.set(DeleteState::Sending);
            on_send.run(typed.get_untracked().trim().to_string());
        }
    };
    // A new digit after a refusal clears it, as on P0.12.
    Effect::new(move |prev: Option<String>| {
        let now = code.get();
        if prev.is_some_and(|p| p != now) && state.get_untracked() == DeleteState::Wrong {
            state.set(DeleteState::Code);
        }
        now
    });

    view! {
        <div class="delete">
            <nav class="auth-nav delete-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
            </nav>
            <div class="delete-body">
                <Show when=move || matches!(state.get(), DeleteState::Deleted(_))
                    fallback=move || view! {
                        <form class="delete-column" novalidate
                            on:submit=move |ev| { ev.prevent_default(); submit() }>
                            <h1 class="delete-title t-large-title">{tr("delete-title")}</h1>
                            <p class="delete-lead t-body-strong">{tr("delete-cant-undo")}</p>
                            {move || message().map(|text| view! {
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
                                <Show when=move || code_step.get()
                                    fallback=move || view! { <TextField label=label value=typed autocomplete="off" disabled=sending /> }>
                                    <CodeField label=tr("verify-code") value=code helper=helper error=code_error />
                                </Show>
                                <div class="delete-actions">
                                    <Button label=tr("delete-keep") kind=ButtonKind::Quiet
                                        disabled=Signal::derive(move || deleting.get() || sending.get()) on_click=on_back />
                                    <Show when=move || code_step.get()
                                        fallback=move || view! {
                                            <Button label=tr("delete-send-code") kind=ButtonKind::Destructive submit=true
                                                busy=sending disabled=Signal::derive(move || !matches.get()) />
                                        }>
                                        <Button label=tr("delete-for-good") kind=ButtonKind::Destructive submit=true
                                            busy=deleting disabled=Signal::derive(move || !code_full.get() || blocked.get()) />
                                    </Show>
                                </div>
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
        </div>
    }
}
