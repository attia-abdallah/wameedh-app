//! P0.12 Verify your email (Figma 29:2645 phone, 29:2816 PC; just sent 29:2690,
//! wrong code 29:2728, expired 29:2772, verifying 131:18497, resent 131:18538, offline
//! 131:18583, too many tries 131:18631, each also on PC, in Frostlight, Arabic and
//! French). After Create an account, or a log in whose email was never verified.
//!
//! The code pastes into all six boxes at once and fills from autofill; the sixth digit
//! verifies by itself. Supabase answers a wrong and an expired code the same way, so the
//! screen tells them apart by time: past 10 minutes the code has expired. A new code can
//! be asked once a minute (Supabase's limit), counted down in place of the link. Errors
//! sit under the boxes (abdallah, 11 Dec).

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, CodeField, IconButton, ServerError, SmallMark};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

/// How long a code works (P0.12, `otp_expiry` in supabase/config.toml).
pub const CODE_LIFE_MS: f64 = 10.0 * 60.0 * 1000.0;
/// How long before a new code can be asked.
pub const RESEND_WAIT_MS: f64 = 60.0 * 1000.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum VerifyState {
    #[default]
    Idle,
    /// Checking the code: the button shows the spinner.
    Busy,
    Wrong,
    Expired,
    /// Supabase's limit on tries (A-429): a new code starts again.
    TooMany,
    /// The server failed (D-500, D-503) or the code email didn't go out (N-500).
    Failed(wameedh_core::ErrorCode),
}

/// The milliseconds clock, ticking each second while the screen is open.
pub(crate) fn use_now() -> Signal<f64> {
    let now = RwSignal::new(js_sys::Date::now());
    if let Ok(handle) = set_interval_with_handle(
        move || now.set(js_sys::Date::now()),
        std::time::Duration::from_secs(1),
    ) {
        on_cleanup(move || handle.clear());
    }
    now.into()
}

#[component]
pub fn VerifyEmail(
    #[prop(into)] email: Signal<String>,
    code: RwSignal<String>,
    state: RwSignal<VerifyState>,
    /// A new code was just sent: the message says the old one no longer works.
    resent: RwSignal<bool>,
    /// When a new code can be asked (milliseconds since 1970).
    #[prop(into)]
    resend_at: Signal<f64>,
    #[prop(into)] offline: Signal<bool>,
    on_verify: Callback<String>,
    on_resend: Callback<()>,
    on_change_email: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let now = use_now();

    let sub = Signal::derive(move || {
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("email", email.get());
        t(ui.lang.get(), "verify-sub", Some(&args))
    });
    let error = Signal::derive(move || match state.get() {
        VerifyState::Wrong => Some(t(ui.lang.get(), "verify-wrong", None)),
        VerifyState::Expired => Some(t(ui.lang.get(), "verify-expired", None)),
        _ => None,
    });
    // One message at a time: offline, then the A-429 lock, then "a new code is coming".
    let message = move || {
        if offline.get() {
            return Some((Icon::Offline, "signup-offline", ""));
        }
        if state.get() == VerifyState::TooMany {
            return Some((Icon::Lock, "verify-many", ""));
        }
        resent
            .get()
            .then_some((Icon::Check, "verify-resent", "form-message-success"))
    };
    let wait_secs =
        Signal::derive(move || ((resend_at.get() - now.get()) / 1000.0).ceil().max(0.0) as u32);
    let wait_label = Signal::derive(move || {
        let s = wait_secs.get();
        let mut args = fluent_bundle::FluentArgs::new();
        args.set("time", format!("{}:{:02}", s / 60, s % 60));
        t(ui.lang.get(), "verify-send-in", Some(&args))
    });

    let busy = Signal::derive(move || state.get() == VerifyState::Busy);
    let blocked = Signal::derive(move || {
        offline.get() || matches!(state.get(), VerifyState::Expired | VerifyState::TooMany)
    });
    let submit = move || {
        let c = code.get_untracked();
        if c.chars().count() == crate::controls::CODE_LENGTH
            && !busy.get_untracked()
            && !blocked.get_untracked()
        {
            on_verify.run(c);
        }
    };
    // Typing again clears a wrong-code answer; the sixth digit sends by itself.
    Effect::new(move |prev: Option<String>| {
        let now_code = code.get();
        if prev.is_some_and(|p| p != now_code) {
            if state.get_untracked() == VerifyState::Wrong {
                state.set(VerifyState::Idle);
            }
            if now_code.chars().count() == crate::controls::CODE_LENGTH {
                submit();
            }
        }
        now_code
    });

    view! {
        <div class="auth">
            <nav class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <form class="auth-panel" novalidate
                on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="auth-mark"><SmallMark /></span>
                <h1 class="auth-title t-large-title">{tr("verify-title")}</h1>
                <p class="auth-sub t-body">{sub}</p>
                <ServerError code=Signal::derive(move || match state.get() { VerifyState::Failed(c) => Some(c), _ => None }) not_sent="reset-not-sent" />
                {move || message().map(|(icon, id, extra)| view! {
                    <p class=format!("form-message t-label-regular {extra}") role="status">
                        <IconView icon=icon size=18 />
                        <span>{tr(id)}</span>
                    </p>
                })}
                <CodeField label=tr("verify-code") value=code helper=tr("verify-hint") error=error />
                <div class="auth-actions t-label">
                    <Show when=move || { wait_secs.get() > 0 } fallback=move || view! {
                        <a href="#" class="auth-link-strong"
                            on:click=move |ev| { ev.prevent_default(); on_resend.run(()) }>{tr("verify-send-new")}</a>
                    }>
                        <span class="auth-wait">{wait_label}</span>
                    </Show>
                    <a href="#" class="auth-link"
                        on:click=move |ev| { ev.prevent_default(); on_change_email.run(()) }>{tr("verify-change")}</a>
                </div>
                <div class="auth-fill"></div>
                <Button label=tr("verify-button") busy=busy disabled=blocked submit=true />
            </form>
        </div>
    }
}

/// What a code check found.
#[derive(Debug, Clone, PartialEq)]
pub enum VerifyOutcome {
    Verified(Box<wameedh_supa::auth::Session>),
    Stay(VerifyState),
    /// The standard error page (R4): D-503 and D-500 when Supabase can't answer.
    Error(wameedh_core::ErrorCode),
}

/// Checks a sign-up code; `sent_at` tells a wrong code from an expired one.
/// `change`: the code went to a new address from Edit profile (P0.19), not sign-up.
pub async fn attempt(email: String, code: String, sent_at: f64, change: bool) -> VerifyOutcome {
    use wameedh_core::ErrorCode;
    use wameedh_supa::auth::{AuthError, CodeKind};
    let Some(supa) = crate::session::supa() else {
        return VerifyOutcome::Error(ErrorCode::D503);
    };
    match supa
        .auth()
        .verify_code(
            &email,
            &code,
            if change {
                CodeKind::EmailChange
            } else {
                CodeKind::Signup
            },
        )
        .await
    {
        Ok(session) => VerifyOutcome::Verified(Box::new(session)),
        Err(AuthError::Rejected) if js_sys::Date::now() - sent_at > CODE_LIFE_MS => {
            VerifyOutcome::Stay(VerifyState::Expired)
        }
        Err(AuthError::Rejected) => VerifyOutcome::Stay(VerifyState::Wrong),
        Err(AuthError::Coded(ErrorCode::A429)) => VerifyOutcome::Stay(VerifyState::TooMany),
        Err(AuthError::Coded(code)) => VerifyOutcome::Error(code),
        Err(AuthError::Network(_)) => VerifyOutcome::Error(ErrorCode::D503),
    }
}

/// Asks Supabase for a new sign-up code (or email-change code, `change`).
pub async fn resend(email: String, change: bool) -> bool {
    match crate::session::supa() {
        Some(supa) if change => supa.auth().resend_email_change_code(&email).await.is_ok(),
        Some(supa) => supa.auth().resend_signup_code(&email).await.is_ok(),
        None => false,
    }
}
