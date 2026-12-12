//! P0.14 Forgot password (Figma 30:2927 phone, 132:57240 PC; sending 132:56981, no
//! account 30:3032, offline 132:57011; 2 code 30:2959, wrong code 132:57046, expired
//! 132:57089, too many tries 132:57132; 3 new password 30:3000, short password
//! 132:57174, saving 132:57210; each also on PC, in Frostlight, Arabic and French).
//! From "Forgot password?" on Log in. Screen map: identifier, email sent, code, new
//! password, signed in.
//!
//! The account's email never reaches the device (abdallah, 11 Dec): the server sends
//! the code and answers with the email partly hidden (am…bk@gmail.com), in full only
//! when the person typed it. The code is checked by the server too, which counts wrong
//! ones (five stop the code, A-429) and tells an expired code from a wrong one. The new
//! password logs this device in and every other device out.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, CodeField, IconButton, ServerError, SmallMark, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::verify_email::use_now;
use wameedh_supa::auth::Session;

/// Where the reset stands.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum ResetStep {
    #[default]
    Identifier,
    /// A code went to `email` (as it may be shown) for `account`.
    Code { account: String, email: String },
    /// The code was right: the session it opened sets the new password.
    NewPassword(Box<Session>),
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum ResetState {
    #[default]
    Idle,
    /// Sending, checking or saving: the button shows the spinner.
    Busy,
    /// No account uses this username, email or phone.
    Unknown,
    Wrong,
    Expired,
    /// Five wrong codes (A-429): a new code starts again.
    TooMany,
    /// The new password is under 8 characters.
    Short,
    /// The server failed (D-500, D-503) or the code email didn't go out (N-500).
    Failed(wameedh_core::ErrorCode),
}

pub const MIN_PASSWORD: usize = 8;

#[component]
pub fn ForgotPassword(
    step: RwSignal<ResetStep>,
    state: RwSignal<ResetState>,
    ident: RwSignal<String>,
    code: RwSignal<String>,
    password: RwSignal<String>,
    /// When a new code can be asked (milliseconds since 1970).
    #[prop(into)]
    resend_at: Signal<f64>,
    #[prop(into)] offline: Signal<bool>,
    on_send: Callback<()>,
    on_check: Callback<String>,
    on_save: Callback<()>,
    on_back: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let busy = Signal::derive(move || state.get() == ResetState::Busy);

    let identifier = move || {
        let error = Signal::derive(move || {
            (state.get() == ResetState::Unknown).then(|| t(ui.lang.get(), "reset-unknown", None))
        });
        // Typing again clears "no account".
        Effect::new(move |prev: Option<String>| {
            let now = ident.get();
            if prev.is_some_and(|p| p != now) && state.get_untracked() == ResetState::Unknown {
                state.set(ResetState::Idle);
            }
            now
        });
        let submit = move || {
            if !busy.get_untracked()
                && !offline.get_untracked()
                && !ident.get_untracked().trim().is_empty()
            {
                on_send.run(());
            }
        };
        view! {
            <form class="auth-panel" novalidate on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="auth-mark"><SmallMark /></span>
                <h1 class="auth-title t-large-title">{tr("reset-title")}</h1>
                <p class="auth-sub t-body">{tr("reset-sub")}</p>
                <ServerError code=Signal::derive(move || match state.get() { ResetState::Failed(c) => Some(c), _ => None }) not_sent="reset-not-sent" />
                <Show when=move || offline.get()>
                    <p class="form-message t-label-regular" role="status">
                        <IconView icon=Icon::Offline size=18 />
                        <span>{tr("reset-offline")}</span>
                    </p>
                </Show>
                <TextField label=tr("login-ident") value=ident error=error autocomplete="username" />
                <div class="auth-fill"></div>
                <Button label=tr("reset-send") busy=busy disabled=offline submit=true />
            </form>
        }
    };

    let code_step = move |email: String| {
        let now = use_now();
        let sub = Signal::derive(move || {
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("email", email.clone());
            t(ui.lang.get(), "verify-sub", Some(&a))
        });
        let error = Signal::derive(move || match state.get() {
            ResetState::Wrong => Some(t(ui.lang.get(), "verify-wrong", None)),
            ResetState::Expired => Some(t(ui.lang.get(), "verify-expired", None)),
            _ => None,
        });
        let wait_secs =
            Signal::derive(move || ((resend_at.get() - now.get()) / 1000.0).ceil().max(0.0) as u32);
        let wait_label = Signal::derive(move || {
            let s = wait_secs.get();
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("time", format!("{}:{:02}", s / 60, s % 60));
            t(ui.lang.get(), "verify-send-in", Some(&a))
        });
        let full = move || code.with(|c| c.chars().count()) == crate::controls::CODE_LENGTH;
        let blocked = Signal::derive(move || {
            offline.get()
                || !full()
                || matches!(
                    state.get(),
                    ResetState::Wrong | ResetState::Expired | ResetState::TooMany
                )
        });
        let submit = move || {
            if !busy.get_untracked() && !blocked.get_untracked() {
                on_check.run(code.get_untracked());
            }
        };
        // Typing again clears a wrong code; the sixth digit sends by itself.
        Effect::new(move |prev: Option<String>| {
            let c = code.get();
            if prev.is_some_and(|p| p != c) {
                if state.get_untracked() == ResetState::Wrong {
                    state.set(ResetState::Idle);
                }
                if full() {
                    submit();
                }
            }
            c
        });
        view! {
            <form class="auth-panel" novalidate on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="auth-mark"><SmallMark /></span>
                <h1 class="auth-title t-large-title">{tr("verify-title")}</h1>
                <p class="auth-sub t-body">{sub}</p>
                <ServerError code=Signal::derive(move || match state.get() { ResetState::Failed(c) => Some(c), _ => None }) not_sent="reset-not-sent" />
                {move || {
                    let (icon, id) = if offline.get() {
                        (Icon::Offline, "signup-offline")
                    } else if state.get() == ResetState::TooMany {
                        (Icon::Lock, "verify-many")
                    } else {
                        return None;
                    };
                    Some(view! {
                        <p class="form-message t-label-regular" role="status">
                            <IconView icon=icon size=18 />
                            <span>{tr(id)}</span>
                        </p>
                    })
                }}
                <CodeField label=tr("verify-code") value=code helper=tr("reset-hint") error=error />
                <div class="auth-actions t-label">
                    <Show when=move || { wait_secs.get() > 0 } fallback=move || view! {
                        <a href="#" class="auth-link-strong"
                            on:click=move |ev| { ev.prevent_default(); on_send.run(()) }>{tr("verify-send-new")}</a>
                    }>
                        <span class="auth-wait">{wait_label}</span>
                    </Show>
                </div>
                <div class="auth-fill"></div>
                <Button label=tr("reset-continue") busy=busy disabled=blocked submit=true />
            </form>
        }
    };

    let new_password = move || {
        let error = Signal::derive(move || {
            (state.get() == ResetState::Short)
                .then(|| t(ui.lang.get(), "signup-password-hint", None))
        });
        Effect::new(move |prev: Option<String>| {
            let now = password.get();
            if prev.is_some_and(|p| p != now) && state.get_untracked() == ResetState::Short {
                state.set(ResetState::Idle);
            }
            now
        });
        let submit = move || {
            if busy.get_untracked() || offline.get_untracked() {
                return;
            }
            if password.with_untracked(|p| p.chars().count() < MIN_PASSWORD) {
                state.set(ResetState::Short);
            } else {
                on_save.run(());
            }
        };
        view! {
            <form class="auth-panel" novalidate on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="auth-mark"><SmallMark /></span>
                <h1 class="auth-title t-large-title">{tr("reset-new-title")}</h1>
                <p class="auth-sub t-body">{tr("reset-new-sub")}</p>
                <ServerError code=Signal::derive(move || match state.get() { ResetState::Failed(c) => Some(c), _ => None }) not_sent="reset-not-sent" />
                <TextField label=tr("reset-new-label") value=password error=error
                    kind="password" autocomplete="new-password" />
                <div class="auth-fill"></div>
                <Button label=tr("reset-save") busy=busy disabled=offline submit=true />
            </form>
        }
    };

    view! {
        <div class="auth">
            <nav class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            {move || match step.get() {
                ResetStep::Identifier => identifier().into_any(),
                ResetStep::Code { email, .. } => code_step(email).into_any(),
                ResetStep::NewPassword(_) => new_password().into_any(),
            }}
        </div>
    }
}

/// Step 1: asks the server to send a code.
pub async fn send(identifier: String) -> Result<Option<(String, String)>, wameedh_core::ErrorCode> {
    use wameedh_supa::recover::Sent;
    let supa = crate::session::supa().ok_or(wameedh_core::ErrorCode::D503)?;
    Ok(match supa.send_reset_code(identifier.trim()).await? {
        Sent::Unknown => None,
        Sent::Sent { account, email } => Some((account, email)),
    })
}

/// Step 2: the server's answer to a code.
pub async fn check(
    account: String,
    code: String,
) -> Result<Result<Box<Session>, ResetState>, wameedh_core::ErrorCode> {
    use wameedh_supa::recover::Checked;
    let supa = crate::session::supa().ok_or(wameedh_core::ErrorCode::D503)?;
    Ok(match supa.check_reset_code(&account, &code).await? {
        Checked::Ok { session } => Ok(session),
        Checked::Wrong => Err(ResetState::Wrong),
        Checked::Expired => Err(ResetState::Expired),
        Checked::Locked => Err(ResetState::TooMany),
    })
}

/// Step 3: sets the new password and logs every other device out.
pub async fn save(session: Session, password: String) -> Result<Session, wameedh_core::ErrorCode> {
    use wameedh_supa::auth::AuthError;
    let supa = crate::session::supa().ok_or(wameedh_core::ErrorCode::D503)?;
    let auth = supa.auth();
    match auth.set_password(&session, &password).await {
        Ok(()) => {}
        Err(AuthError::Coded(c)) => return Err(c),
        Err(_) => return Err(wameedh_core::ErrorCode::D500),
    }
    let _ = auth.sign_out_others(&session).await;
    Ok(session)
}
