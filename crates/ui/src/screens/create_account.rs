//! P0.11 Create an account (Figma 29:2322 phone, 29:2597 PC; empty 29:2367, email
//! taken 29:2412, short password 29:2461, long text 29:2510, sending 131:18197, offline
//! 131:18240, each also on PC, in Frostlight, Arabic and French). Vision 4: three
//! things only (full name, email, password, decided 7 Dec); the rest comes in P0.13.
//! An account is not membership: the note above the button says so, calmly.
//!
//! The button waits until the three fields are filled. A password under 8 characters
//! is caught here, before anything is sent. Supabase answers "taken" for an email
//! that already has an account; anything else moves on to P0.12 with the email.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, IconButton, ServerError, SmallMark, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

pub const MIN_PASSWORD: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum SignupState {
    #[default]
    Idle,
    /// Sending: the button shows the spinner.
    Busy,
    /// An account already uses this email.
    Taken,
    /// The password is under 8 characters.
    Short,
    /// The server failed (D-500, D-503) or the code email didn't go out (N-500).
    Failed(wameedh_core::ErrorCode),
}

#[component]
pub fn CreateAccount(
    name: RwSignal<String>,
    email: RwSignal<String>,
    password: RwSignal<String>,
    state: RwSignal<SignupState>,
    #[prop(into)] offline: Signal<bool>,
    /// Name, email and password, once they pass the checks here.
    on_submit: Callback<(String, String, String)>,
    on_back: Callback<()>,
    on_log_in: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));

    let email_error = Signal::derive(move || {
        (state.get() == SignupState::Taken).then(|| t(ui.lang.get(), "signup-taken", None))
    });
    let password_error = Signal::derive(move || {
        (state.get() == SignupState::Short).then(|| t(ui.lang.get(), "signup-password-hint", None))
    });
    // Typing again clears the answer that was about that field (not on the first run,
    // which only reads the value).
    Effect::new(move |prev: Option<String>| {
        let now = email.get();
        if prev.is_some_and(|p| p != now) && state.get_untracked() == SignupState::Taken {
            state.set(SignupState::Idle);
        }
        now
    });
    Effect::new(move |prev: Option<String>| {
        let now = password.get();
        if prev.is_some_and(|p| p != now)
            && now.chars().count() >= MIN_PASSWORD
            && state.get_untracked() == SignupState::Short
        {
            state.set(SignupState::Idle);
        }
        now
    });

    let busy = Signal::derive(move || state.get() == SignupState::Busy);
    let incomplete = Signal::derive(move || {
        name.with(|v| v.trim().is_empty())
            || email.with(|v| v.trim().is_empty())
            || password.with(String::is_empty)
    });
    let waiting = Signal::derive(move || offline.get() || incomplete.get());

    let submit = move || {
        if busy.get_untracked() || waiting.get_untracked() {
            return;
        }
        if password.with_untracked(|p| p.chars().count() < MIN_PASSWORD) {
            state.set(SignupState::Short);
            return;
        }
        on_submit.run((
            name.get_untracked().trim().to_string(),
            email.get_untracked().trim().to_string(),
            password.get_untracked(),
        ));
    };

    view! {
        <div class="auth">
            <nav class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <form class="auth-panel" novalidate
                on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="auth-mark"><SmallMark /></span>
                <h1 class="auth-title t-large-title">{tr("signup-title")}</h1>
                <p class="auth-sub t-body">{tr("signup-sub")}</p>
                <ServerError code=Signal::derive(move || match state.get() { SignupState::Failed(c) => Some(c), _ => None }) not_sent="signup-not-sent" />
                <Show when=move || offline.get()>
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{tr("signup-offline")}</span>
                    </p>
                </Show>
                <TextField label=tr("signup-name") value=name helper=tr("signup-name-hint")
                    autocomplete="name" />
                <TextField label=tr("signup-email") value=email helper=tr("signup-email-hint")
                    error=email_error kind="email" inputmode="email" autocomplete="email" />
                <TextField label=tr("signup-password") value=password helper=tr("signup-password-hint")
                    error=password_error kind="password" autocomplete="new-password" />
                <div class="auth-fill"></div>
                <p class="auth-note t-caption">{tr("signup-note")}</p>
                <Button label=tr("signup-button") busy=busy disabled=waiting submit=true />
                <p class="auth-create t-label-regular">
                    {tr("signup-have-one")}" "
                    <a href="#" class="t-label"
                        on:click=move |ev| { ev.prevent_default(); on_log_in.run(()) }>{tr("login-title")}</a>
                </p>
            </form>
        </div>
    }
}

/// Where a finished sign-up leads.
#[derive(Debug, Clone, PartialEq)]
pub enum SignupOutcome {
    /// The account exists and a code went to this email: P0.12.
    Verify(String),
    Stay(SignupState),
    /// The standard error page (R4): D-503, D-500, A-429 when Supabase rate-limits.
    Error(wameedh_core::ErrorCode),
}

/// Creates the account in Supabase Auth; the database trigger makes its profile.
pub async fn attempt(
    name: String,
    email: String,
    password: String,
    lang: wameedh_core::Lang,
) -> SignupOutcome {
    use wameedh_core::ErrorCode;
    use wameedh_supa::auth::{AuthError, SignUp};
    let Some(config) = wameedh_supa::SupaConfig::from_build_env() else {
        return SignupOutcome::Error(ErrorCode::D503);
    };
    let supa = wameedh_supa::Supa::new(config);
    match supa
        .auth()
        .sign_up(&name, &email, &password, lang.tag())
        .await
    {
        Ok(SignUp::CodeSent) => SignupOutcome::Verify(email),
        Ok(SignUp::Taken) => SignupOutcome::Stay(SignupState::Taken),
        // The only refusal the checks here let through is a password Supabase finds
        // too weak; it says the same thing as the short one.
        Err(AuthError::Rejected) => SignupOutcome::Stay(SignupState::Short),
        Err(AuthError::Coded(code)) => SignupOutcome::Error(code),
        Err(AuthError::Network(_)) => SignupOutcome::Error(ErrorCode::D503),
    }
}
