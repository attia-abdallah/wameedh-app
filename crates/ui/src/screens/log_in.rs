//! P0.10 Log in (Figma 29:2094 phone, 29:2275 PC; error 29:2135, loading 29:2186,
//! offline 29:2228, unknown account 131:17847, too many tries 131:17892, each also on PC,
//! in Frostlight, Arabic and French). Vision 4: logging in and creating an account are
//! two screens; the person logs in with a username, an email or a phone number, plus a
//! password (no two-factor, R88). Browsing needs no account, so this screen opens only
//! when something needs one, and Back returns there.
//!
//! What each answer shows, as drawn:
//! - wrong password: the message on top and the password field in error with the count
//!   ("1 of 5 tries"); both fields keep what was typed;
//! - unknown account: only the first field in error;
//! - too many tries (A-429, locked 15 minutes): a neutral message with the lock, and
//!   the button waits;
//! - offline: a neutral message, and the button waits until the connection is back.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, IconButton, ServerError, SmallMark, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

/// Wrong passwords allowed before the account waits 15 minutes (A-429).
pub const MAX_TRIES: u8 = 5;

/// Where a log in attempt stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum LoginState {
    #[default]
    Idle,
    /// Waiting for the answer: the button shows the spinner.
    Busy,
    /// The password didn't match; `tries` wrong ones so far.
    Wrong { tries: u8 },
    /// No account uses this username, email or phone.
    Unknown,
    /// A-429: too many wrong passwords.
    Locked,
    /// The server failed (D-500, D-503) or the code email didn't go out (N-500).
    Failed(wameedh_core::ErrorCode),
}

#[component]
pub fn LogIn(
    ident: RwSignal<String>,
    password: RwSignal<String>,
    state: RwSignal<LoginState>,
    #[prop(into)] offline: Signal<bool>,
    /// Both fields as typed; the caller sets `state` from the answer.
    on_submit: Callback<(String, String)>,
    on_back: Callback<()>,
    on_forgot: Callback<()>,
    on_create: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));

    let ident_error = Signal::derive(move || {
        (state.get() == LoginState::Unknown).then(|| t(ui.lang.get(), "login-unknown", None))
    });
    let password_error = Signal::derive(move || match state.get() {
        LoginState::Wrong { tries } => {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("n", tries);
            a.set("max", MAX_TRIES);
            Some(t(ui.lang.get(), "login-wrong-field", Some(&a)))
        }
        _ => None,
    });
    // One message at most, above the fields: offline first, since nothing else can
    // be true until the connection is back.
    let message = move || {
        if offline.get() {
            return Some((Icon::Offline, "login-offline", false));
        }
        match state.get() {
            LoginState::Wrong { .. } => Some((Icon::Alert, "login-wrong", true)),
            LoginState::Locked => Some((Icon::Lock, "login-locked", false)),
            _ => None,
        }
    };
    let busy = Signal::derive(move || state.get() == LoginState::Busy);
    let waiting = Signal::derive(move || offline.get() || state.get() == LoginState::Locked);

    let submit = move || {
        if busy.get_untracked() || waiting.get_untracked() {
            return;
        }
        on_submit.run((ident.get_untracked(), password.get_untracked()));
    };

    view! {
        <div class="auth">
            <nav class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <form class="auth-panel" novalidate
                on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="auth-mark"><SmallMark /></span>
                <h1 class="auth-title t-large-title">{tr("login-title")}</h1>
                <p class="auth-sub t-body">{tr("login-sub")}</p>
                <ServerError code=Signal::derive(move || match state.get() { LoginState::Failed(c) => Some(c), _ => None }) not_sent="server-error" />
                {move || message().map(|(icon, id, error)| view! {
                    <p class="form-message t-label-regular" class:form-message-error=error role="status">
                        <IconView icon=icon size=18 />
                        <span>{tr(id)}</span>
                    </p>
                })}
                <TextField label=tr("login-ident") value=ident error=ident_error
                    autocomplete="username" />
                <TextField label=tr("login-password") value=password error=password_error
                    kind="password" autocomplete="current-password" />
                <a href="#" class="auth-forgot t-label"
                    on:click=move |ev| { ev.prevent_default(); on_forgot.run(()) }>{tr("login-forgot")}</a>
                <div class="auth-fill"></div>
                <Button label=tr("login-title") busy=busy disabled=waiting submit=true />
                <p class="auth-create t-label-regular">
                    {tr("login-no-account")}" "
                    <a href="#" class="t-label"
                        on:click=move |ev| { ev.prevent_default(); on_create.run(()) }>{tr("login-create")}</a>
                </p>
            </form>
        </div>
    }
}

/// Where a finished attempt leads.
#[derive(Debug, Clone, PartialEq)]
pub enum LoginOutcome {
    /// Signed in: the app keeps the session and goes back where the account was asked.
    SignedIn(Box<wameedh_supa::auth::Session>),
    /// The password was right but the email is not verified yet: P0.12, with this email.
    Verify(String),
    /// The standard error page (R4) with this code: A-410 closed account, D-503 and
    /// D-500 when Supabase can't answer.
    Error(wameedh_core::ErrorCode),
    /// Stay on this screen in this state.
    Stay(LoginState),
    /// An admin closed the account (A-410, R138): P0.22 with what sign-in learned.
    Closed(crate::screens::standing::Standing),
}

/// One log in attempt against Supabase (P0.10): the database finds the account and
/// counts wrong passwords (`public.check_login`), then Supabase Auth opens the session.
pub async fn attempt(identifier: String, password: String) -> LoginOutcome {
    use wameedh_core::ErrorCode;
    use wameedh_supa::auth::{AuthError, LoginCheck, LoginResult};
    let Some(config) = wameedh_supa::SupaConfig::from_build_env() else {
        return LoginOutcome::Error(ErrorCode::D503);
    };
    let supa = wameedh_supa::Supa::new(config);
    match supa.auth().log_in(identifier.trim(), &password).await {
        Ok(LoginResult::Session(s)) => LoginOutcome::SignedIn(s),
        Ok(LoginResult::Refused(check)) => match check {
            LoginCheck::Wrong { tries, .. } => LoginOutcome::Stay(LoginState::Wrong { tries }),
            LoginCheck::Unknown => LoginOutcome::Stay(LoginState::Unknown),
            LoginCheck::Locked => LoginOutcome::Stay(LoginState::Locked),
            LoginCheck::Unverified { email } => LoginOutcome::Verify(email),
            LoginCheck::Closed {
                username,
                email,
                closed_on,
                other,
            } => LoginOutcome::Closed(crate::screens::standing::Standing::Closed {
                who: username.map(|u| format!("@{u}")).or(email),
                closed_on,
                other,
            }),
            // `log_in` turns a right password into a session.
            LoginCheck::Ok { .. } => LoginOutcome::Error(ErrorCode::D500),
        },
        Err(AuthError::Coded(ErrorCode::A429)) => LoginOutcome::Stay(LoginState::Locked),
        Err(AuthError::Coded(code)) => LoginOutcome::Error(code),
        // Supabase Auth refused right after the database accepted: treat as wrong.
        Err(AuthError::Rejected) => LoginOutcome::Stay(LoginState::Wrong { tries: 1 }),
        Err(AuthError::Network(_)) => LoginOutcome::Error(ErrorCode::D503),
    }
}

/// Whether the device has a connection, kept up to date by the browser's events.
pub fn offline_signal() -> Signal<bool> {
    let offline = RwSignal::new(!window().navigator().on_line());
    let _ = window_event_listener(leptos::ev::online, move |_| offline.set(false));
    let _ = window_event_listener(leptos::ev::offline, move |_| offline.set(true));
    offline.into()
}
