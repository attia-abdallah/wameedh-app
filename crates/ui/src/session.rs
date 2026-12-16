//! Who is signed in on this device. The Supabase session is kept in local storage so
//! the app opens signed in; it is refreshed when it is about to run out, and dropped
//! when Supabase no longer accepts it. The profile is read after each sign-in.

use leptos::prelude::*;
use wameedh_supa::auth::Session;
use wameedh_supa::card::MyCard;
use wameedh_supa::people::MyPowers;
use wameedh_supa::{Profile, Supa, SupaConfig};

const SESSION_KEY: &str = "wameedh.session";
/// What Me last showed, kept so Me opens offline (with the account's id).
const ME_KEY: &str = "wameedh.me";
/// The powers last read, so Manage shows offline (with the account's id).
const POWERS_KEY: &str = "wameedh.powers";
/// The member card last read, so it shows offline ("The card still scans").
const CARD_KEY: &str = "wameedh.card";

/// Shared through the context: `None` is a visitor.
#[derive(Clone, Copy)]
pub struct Account {
    pub session: RwSignal<Option<Session>>,
    pub profile: RwSignal<Option<Profile>>,
    /// Me's data didn't load (D-503, D-500): Me shows its error with Try again.
    pub profile_error: RwSignal<Option<wameedh_core::ErrorCode>>,
    /// P0.22: suspended, session ended or account closed, shown over everything.
    pub standing: RwSignal<Option<crate::screens::standing::Standing>>,
    /// P0.20 Log out, for the 6 seconds its Undo shows: what Undo brings back.
    pub logging_out: RwSignal<Option<(Session, Option<Profile>)>>,
    /// Club-wide powers, read with the profile: they decide which Manage tools,
    /// options and widgets show (the database checks again on every action).
    pub powers: RwSignal<MyPowers>,
    /// P0.18 the member card and Me's titles, read with the profile, kept on the device.
    pub card: RwSignal<Option<MyCard>>,
}

/// How long "You're logged out. Undo" stays (decision 12 Dec).
pub const UNDO_FOR: std::time::Duration = std::time::Duration::from_secs(6);

impl Account {
    pub fn signed_in(&self) -> bool {
        self.session.with(Option::is_some)
    }

    /// Keeps a new session (after Log in, a verified code or a new password) and
    /// reads the profile that goes with it.
    pub fn sign_in(&self, session: Session) {
        store(Some(&session));
        self.profile.set(remembered_me(&session.user.id));
        self.powers.set(remembered_powers(&session.user.id));
        self.card.set(recalled(CARD_KEY, &session.user.id));
        self.session.set(Some(session));
        self.load_profile();
    }

    /// Forgets the session and Me's saved copy on this device only.
    pub fn forget(&self) {
        store(None);
        if let Some(s) = storage() {
            let _ = s.remove_item(ME_KEY);
            let _ = s.remove_item(POWERS_KEY);
            let _ = s.remove_item(CARD_KEY);
        }
        self.session.set(None);
        self.profile.set(None);
        self.powers.set(MyPowers::default());
        self.card.set(None);
        self.profile_error.set(None);
    }

    /// P0.20 Sign out: forgets the session and what Me showed on this device, then
    /// tells Supabase (best effort: offline, the device is signed out anyway).
    pub fn sign_out(&self) {
        let session = self.session.get_untracked();
        self.forget();
        if let Some(s) = session {
            tell_signed_out(s);
        }
    }

    /// P0.20 Log out with Undo (decision 12 Dec): the device is signed out at once,
    /// and Supabase hears of it only when the 6 seconds of Undo are over.
    pub fn log_out_with_undo(&self) {
        let Some(s) = self.session.get_untracked() else {
            return;
        };
        let profile = self.profile.get_untracked();
        self.forget();
        self.logging_out.set(Some((s.clone(), profile)));
        let pending = self.logging_out;
        set_timeout(
            move || {
                let still = pending
                    .get_untracked()
                    .is_some_and(|(p, _)| p.access_token == s.access_token);
                if still {
                    pending.set(None);
                    tell_signed_out(s);
                }
            },
            UNDO_FOR,
        );
    }

    /// Undo on "You're logged out": the session and Me come back as they were.
    pub fn undo_log_out(&self) {
        let Some((s, profile)) = self.logging_out.get_untracked() else {
            return;
        };
        self.logging_out.set(None);
        store(Some(&s));
        if let Some(p) = &profile {
            remember_me(&s.user.id, p);
        }
        self.profile.set(profile);
        self.session.set(Some(s));
        // forget() dropped the saved powers: read them again.
        self.load_profile();
    }

    /// Reads the profile again (after P0.13 saves a username, Me shows it).
    pub fn load_profile(&self) {
        let (session, profile, error, standing, powers, card) = (
            self.session,
            self.profile,
            self.profile_error,
            self.standing,
            self.powers,
            self.card,
        );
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
                    if let Ok(mine) = supa.my_powers(&s).await {
                        remember(POWERS_KEY, &s.user.id, &mine);
                        powers.set(mine);
                    }
                    if let Ok(c) = supa.my_card(&s).await {
                        remember(CARD_KEY, &s.user.id, &c);
                        card.set(Some(c));
                    }
                    // R12: a suspension not yet read shows once, over everything.
                    if let Ok(Some(x)) = supa.my_suspension(&s).await {
                        standing.set(Some(crate::screens::standing::Standing::Suspended(x)));
                    }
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

fn tell_signed_out(s: Session) {
    if let Some(supa) = supa() {
        leptos::task::spawn_local(async move {
            let _ = supa.auth().sign_out(&s).await;
        });
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn remember_me(user: &str, p: &Profile) {
    if let (Some(s), Ok(json)) = (storage(), serde_json::to_string(&(user, p))) {
        let _ = s.set_item(ME_KEY, &json);
    }
}

fn remember(key: &str, user: &str, value: &impl serde::Serialize) {
    if let (Some(s), Ok(json)) = (storage(), serde_json::to_string(&(user, value))) {
        let _ = s.set_item(key, &json);
    }
}

/// The powers this device last read for this account; none when it never did.
fn remembered_powers(user: &str) -> MyPowers {
    storage()
        .and_then(|s| s.get_item(POWERS_KEY).ok().flatten())
        .and_then(|json| serde_json::from_str::<(String, MyPowers)>(&json).ok())
        .filter(|(who, _)| who == user)
        .map(|(_, p)| p)
        .unwrap_or_default()
}

/// What this device last kept under `key` for this account.
fn recalled<T: serde::de::DeserializeOwned>(key: &str, user: &str) -> Option<T> {
    let json = storage()?.get_item(key).ok()??;
    let (who, v): (String, T) = serde_json::from_str(&json).ok()?;
    (who == user).then_some(v)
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
        standing: RwSignal::new(None),
        logging_out: RwSignal::new(None),
        powers: RwSignal::new(
            stored
                .as_ref()
                .map(|s| remembered_powers(&s.user.id))
                .unwrap_or_default(),
        ),
        card: RwSignal::new(stored.as_ref().and_then(|s| recalled(CARD_KEY, &s.user.id))),
    };
    provide_context(account);
    if let Some(s) = stored {
        let now = (js_sys::Date::now() / 1000.0) as i64;
        if s.expires_at.is_some_and(|t| t - now < 60) {
            leptos::task::spawn_local(async move {
                use crate::screens::standing::Standing;
                use wameedh_supa::auth::AuthError;
                let Some(supa) = supa() else { return };
                match supa.auth().refresh(&s.refresh_token).await {
                    Ok(fresh) => account.sign_in(fresh),
                    // Refused: a new password elsewhere logged this device out (P0.14),
                    // or an admin closed the account (A-410): P0.22 says which.
                    Err(
                        e @ (AuthError::Rejected | AuthError::Coded(wameedh_core::ErrorCode::A410)),
                    ) => {
                        let who = account
                            .profile
                            .get_untracked()
                            .and_then(|p| p.username)
                            .map(|u| format!("@{u}"))
                            .or_else(|| s.user.email.clone());
                        account.forget();
                        account.standing.set(Some(match e {
                            AuthError::Rejected => Standing::SessionEnded,
                            _ => Standing::Closed {
                                who,
                                closed_on: None,
                                other: false,
                            },
                        }));
                    }
                    // No connection or Supabase down: keep the session and what this
                    // device remembers; it refreshes on the next opening.
                    Err(_) => {}
                }
            });
        } else {
            account.load_profile();
        }
    }
    account
}
