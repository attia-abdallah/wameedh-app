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
use crate::controls::{Button, IconButton, SmallMark, TextField};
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
        <div class="login">
            <nav class="login-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
            </nav>
            <form class="login-panel" novalidate
                on:submit=move |ev| { ev.prevent_default(); submit() }>
                <span class="login-mark"><SmallMark /></span>
                <h1 class="login-title t-large-title">{tr("login-title")}</h1>
                <p class="login-sub t-body">{tr("login-sub")}</p>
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
                <a href="#" class="login-forgot t-label"
                    on:click=move |ev| { ev.prevent_default(); on_forgot.run(()) }>{tr("login-forgot")}</a>
                <div class="login-fill"></div>
                <Button label=tr("login-title") busy=busy disabled=waiting submit=true />
                <p class="login-create t-label-regular">
                    {tr("login-no-account")}" "
                    <a href="#" class="t-label"
                        on:click=move |ev| { ev.prevent_default(); on_create.run(()) }>{tr("login-create")}</a>
                </p>
            </form>
        </div>
    }
}
