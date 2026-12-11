//! Who is signed in on this device. The Supabase session is kept in local storage so
//! the app opens signed in; it is refreshed when it is about to run out, and dropped
//! when Supabase no longer accepts it. The profile is read after each sign-in.

use leptos::prelude::*;
use wameedh_supa::auth::Session;
use wameedh_supa::{Profile, Supa, SupaConfig};

const SESSION_KEY: &str = "wameedh.session";

/// Shared through the context: `None` is a visitor.
#[derive(Clone, Copy)]
pub struct Account {
    pub session: RwSignal<Option<Session>>,
    pub profile: RwSignal<Option<Profile>>,
}

impl Account {
    pub fn signed_in(&self) -> bool {
        self.session.with(Option::is_some)
    }

    /// Keeps a new session (after Log in, a verified code or a new password) and
    /// reads the profile that goes with it.
    pub fn sign_in(&self, session: Session) {
        store(Some(&session));
        self.session.set(Some(session));
        self.load_profile();
    }

    /// Reads the profile again (after P0.13 saves a username, Me shows it).
    pub fn load_profile(&self) {
        let (session, profile) = (self.session, self.profile);
        let Some(s) = session.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            if let Some(supa) = supa()
                && let Ok(p) = supa.my_profile(&s).await
            {
                profile.set(Some(p));
            }
        });
    }
}

pub fn supa() -> Option<Supa> {
    SupaConfig::from_build_env().map(Supa::new)
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn store(session: Option<&Session>) {
    let Some(s) = storage() else { return };
    match session.and_then(|v| serde_json::to_string(v).ok()) {
        Some(json) => {
            let _ = s.set_item(SESSION_KEY, &json);
        }
        None => {
            let _ = s.remove_item(SESSION_KEY);
        }
    }
}

/// Makes the account context from what this device remembers, refreshing the session
/// first when it has less than a minute left.
pub fn provide_account() -> Account {
    let stored: Option<Session> = storage()
        .and_then(|s| s.get_item(SESSION_KEY).ok().flatten())
        .and_then(|json| serde_json::from_str(&json).ok());
    let account = Account {
        session: RwSignal::new(stored.clone()),
        profile: RwSignal::new(None),
    };
    provide_context(account);
    if let Some(s) = stored {
        let now = (js_sys::Date::now() / 1000.0) as i64;
        if s.expires_at.is_some_and(|t| t - now < 60) {
            leptos::task::spawn_local(async move {
                let fresh = match supa() {
                    Some(supa) => supa.auth().refresh(&s.refresh_token).await.ok(),
                    None => None,
                };
                match fresh {
                    Some(fresh) => account.sign_in(fresh),
                    None => {
                        store(None);
                        account.session.set(None);
                    }
                }
            });
        } else {
            account.load_profile();
        }
    }
    account
}
