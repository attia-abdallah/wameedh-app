//! A page that is read from the database: loading, an error with its code, or ready.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::{ErrorCode, Lang};
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;

use crate::controls::{Button, ButtonKind, StateBlock};
use crate::i18n::t;
use crate::icons::Icon;
use crate::session::{Account, supa};

/// Each screen names its own: `pub type AuditState = Load<Vec<AuditEntry>>;`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Load<T> {
    Loading,
    /// The error's code, `D-503`.
    Error(String),
    Ready(T),
}

impl<T> From<Result<T, ErrorCode>> for Load<T> {
    fn from(got: Result<T, ErrorCode>) -> Self {
        match got {
            Ok(v) => Load::Ready(v),
            Err(code) => Load::Error(code.as_str().into()),
        }
    }
}

impl Account {
    /// The database and the session to ask it with; D-503 without them.
    pub fn server(&self) -> Result<(Supa, Session), ErrorCode> {
        match (supa(), self.session.get_untracked()) {
            (Some(supa), Some(s)) => Ok((supa, s)),
            _ => Err(ErrorCode::D503),
        }
    }

    /// Asks the database and puts the answer, or its error, in `into`. What `into` shows
    /// meanwhile is the caller's: `Load::Loading`, or what was already there.
    pub fn read<T: Send + Sync + 'static>(
        self,
        into: RwSignal<Load<T>>,
        ask: impl AsyncFnOnce(Supa, Session) -> Result<T, ErrorCode> + 'static,
    ) {
        leptos::task::spawn_local(async move {
            let got = match self.server() {
                Ok((supa, s)) => ask(supa, s).await,
                Err(code) => Err(code),
            };
            into.set(got.into());
        });
    }
}

/// "The pictures didn't load", what the server's error means, and Try again.
pub fn load_error(lang: Lang, title: &str, code: String, on_retry: Callback<()>) -> AnyView {
    let mut a = FluentArgs::new();
    a.set("code", code);
    let again = t(lang, "me-retry", None);
    view! {
        <StateBlock icon=Icon::Alert title=t(lang, title, None) body=t(lang, "server-error", Some(&a))
            action=Box::new(move || view! {
                <Button label=again kind=ButtonKind::Secondary on_click=on_retry />
            }.into_any()) />
    }
    .into_any()
}
