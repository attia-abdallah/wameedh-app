//! Who is signed in on this device. The Supabase session is kept in local storage so
//! the app opens signed in; it is refreshed when it is about to run out, and dropped
//! when Supabase no longer accepts it. The profile is read after each sign-in.

use leptos::prelude::*;
use wameedh_supa::auth::Session;
use wameedh_supa::{Profile, Supa, SupaConfig};

const SESSION_KEY: &str = "wameedh.session";
/// What Me last showed, kept so Me opens offline (with the account's id).
const ME_KEY: &str = "wameedh.me";

/// Shared through the context: `None` is a visitor.
#[derive(Clone, Copy)]
pub struct Account {
    pub session: RwSignal<Option<Session>>,
    pub profile: RwSignal<Option<Profile>>,
    /// Me's data didn't load (D-503, D-500): Me shows its error with Try again.
    pub profile_error: RwSignal<Option<wameedh_core::ErrorCode>>,
}

impl Account {
    pub fn signed_in(&self) -> bool {
        self.session.with(Option::is_some)
    }

    /// Keeps a new session (after Log in, a verified code or a new password) and
    /// reads the profile that goes with it.
    pub fn sign_in(&self, session: Session) {
        store(Some(&session));
        self.profile.set(remembered_me(&session.user.id));
        self.session.set(Some(session));
        self.load_profile();
    }

    /// P0.20 Sign out: forgets the session and what Me showed on this device, then
    /// tells Supabase (best effort: offline, the device is signed out anyway).
    pub fn sign_out(&self) {
        let session = self.session.get_untracked();
        store(None);
        if let Some(s) = storage() {
            let _ = s.remove_item(ME_KEY);
        }
        self.session.set(None);
        self.profile.set(None);
        self.profile_error.set(None);
        if let (Some(supa), Some(s)) = (supa(), session) {
            leptos::task::spawn_local(async move {
                let _ = supa.auth().sign_out(&s).await;
            });
        }
    }

    /// Reads the profile again (after P0.13 saves a username, Me shows it).
    pub fn load_profile(&self) {
        let (session, profile, error) = (self.session, self.profile, self.profile_error);
        let Some(s) = session.get_untracked() else {
            return;
        };
        error.set(None);
        leptos::task::spawn_local(async move {
            let Some(supa) = supa() else {
                error.set(Some(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.me(&s).await {
                Ok(p) => {
                    remember_me(&s.user.id, &p);
                    profile.set(Some(p));
                }
                Err(wameedh_supa::auth::AuthError::Coded(code)) => error.set(Some(code)),
                Err(_) => error.set(Some(wameedh_core::ErrorCode::D503)),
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

fn remember_me(user: &str, p: &Profile) {
    if let (Some(s), Ok(json)) = (storage(), serde_json::to_string(&(user, p))) {
        let _ = s.set_item(ME_KEY, &json);
    }
}

/// What Me last showed for this account, if this device remembers it.
fn remembered_me(user: &str) -> Option<Profile> {
    let json = storage()?.get_item(ME_KEY).ok()??;
    let (who, p): (String, Profile) = serde_json::from_str(&json).ok()?;
    (who == user).then_some(p)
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
        profile: RwSignal::new(stored.as_ref().and_then(|s| remembered_me(&s.user.id))),
        profile_error: RwSignal::new(None),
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
