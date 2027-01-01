//! Who is signed in on this device. The Supabase session is kept in local storage so
//! the app opens signed in; it is refreshed when it is about to run out, and dropped
//! when Supabase no longer accepts it. The profile is read after each sign-in.

use crate::screens::complete_profile::{CLUB_KEY, CONTACTS_KEY, PROFILE_KEY};
use leptos::prelude::*;
use wameedh_supa::auth::Session;
use wameedh_supa::card::MyCard;
use wameedh_supa::people::MyPowers;
use wameedh_supa::tickets::Ticket;
use wameedh_supa::{Profile, Supa, SupaConfig};

use crate::shared::undo::after_undo;

const SESSION_KEY: &str = "wameedh.session";
/// What Me last showed, kept so Me opens offline (with the account's id).
const ME_KEY: &str = "wameedh.me";
/// The powers last read, so Manage shows offline (with the account's id).
const POWERS_KEY: &str = "wameedh.powers";
/// The member card last read, so it shows offline ("The card still scans").
const CARD_KEY: &str = "wameedh.card";
/// P1.06 the tickets last read, so they open and scan offline.
const TICKETS_KEY: &str = "wameedh.tickets";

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
    /// They were asked for since the account opened (or couldn't be): what they don't open
    /// isn't there.
    pub powers_read: RwSignal<bool>,
    /// P0.18 the member card and Me's titles, read with the profile, kept on the device.
    pub card: RwSignal<Option<MyCard>>,
    /// P1.06 My tickets, kept on the device; the error shows only when none are.
    pub tickets: RwSignal<Option<Vec<Ticket>>>,
    pub tickets_error: RwSignal<Option<wameedh_core::ErrorCode>>,
}

impl Account {
    pub fn signed_in(&self) -> bool {
        self.session.with(Option::is_some)
    }

    /// What the QR on the card and the tickets holds.
    pub fn qr(&self) -> Option<String> {
        self.card
            .with(|c| c.as_ref().and_then(|c| c.qr().map(str::to_string)))
    }

    /// Keeps a new session (after Log in, a verified code or a new password) and
    /// reads the profile that goes with it.
    pub fn sign_in(&self, session: Session) {
        store(Some(&session));
        self.profile.set(remembered_me(&session.user.id));
        self.powers.set(remembered_powers(&session.user.id));
        self.powers_read.set(false);
        self.card.set(recalled(CARD_KEY, &session.user.id));
        self.tickets.set(recalled(TICKETS_KEY, &session.user.id));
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
            let _ = s.remove_item(TICKETS_KEY);
            for key in [PROFILE_KEY, CONTACTS_KEY, CLUB_KEY] {
                let _ = s.remove_item(key);
                let _ = s.remove_item(&format!("{key}.at"));
                let _ = s.remove_item(&format!("{key}.on"));
            }
        }
        self.session.set(None);
        self.profile.set(None);
        self.powers.set(MyPowers::default());
        self.card.set(None);
        self.tickets.set(None);
        self.tickets_error.set(None);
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
        let token = s.access_token.clone();
        after_undo(
            move || {
                pending
                    .get_untracked()
                    .is_some_and(|(p, _)| p.access_token == token)
            },
            move || {
                pending.set(None);
                tell_signed_out(s);
            },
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
        let read = self.powers_read;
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
        self.load_tickets();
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
                    read.set(true);
                    if let Ok(mut c) = supa.my_card(&s).await {
                        c.code = match supa.my_code(&s).await {
                            Ok(code) => code,
                            // Not read this time: the one the device keeps still works.
                            Err(_) => recalled::<MyCard>(CARD_KEY, &s.user.id).and_then(|k| k.code),
                        };
                        remember(CARD_KEY, &s.user.id, &c);
                        card.set(Some(c));
                    }
                    // R12: a suspension not yet read shows once, over everything.
                    if let Ok(Some(x)) = supa.my_suspension(&s).await {
                        standing.set(Some(crate::screens::standing::Standing::Suspended(x)));
                    }
                }
                Err(e) => {
                    error.set(Some(match e {
                        wameedh_supa::auth::AuthError::Coded(code) => code,
                        _ => wameedh_core::ErrorCode::D503,
                    }));
                    read.set(true);
                }
            }
        });
    }

    /// P1.06: reads the tickets again; what the device keeps shows until they come.
    pub fn load_tickets(&self) {
        let account = *self;
        let Some(s) = account.session.get_untracked() else {
            return;
        };
        account.tickets_error.set(None);
        leptos::task::spawn_local(async move {
            let got = match supa() {
                Some(supa) => supa.my_tickets(&s).await,
                None => Err(wameedh_core::ErrorCode::D503),
            };
            // Someone else may have signed in meanwhile.
            let same = account
                .session
                .with_untracked(|now| now.as_ref().is_some_and(|n| n.user.id == s.user.id));
            if !same {
                return;
            }
            match got {
                Ok(list) => {
                    remember(TICKETS_KEY, &s.user.id, &list);
                    account.tickets.set(Some(list));
                }
                Err(code) => account.tickets_error.set(Some(code)),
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
            crate::shared::push::forget(&supa, &s).await;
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

/// Less than a minute left on the session's token.
fn expiring(s: &Session) -> bool {
    let now = (js_sys::Date::now() / 1000.0) as i64;
    s.expires_at.is_some_and(|t| t - now < 60)
}

thread_local! {
    /// A refresh is under way: the refresh token works once, so a second refresh at the
    /// same time would be refused and log the device out.
    static REFRESHING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Trades the refresh token for a new session. Refused means a new password elsewhere
/// logged this device out (P0.14) or an admin closed the account (A-410): P0.22 says
/// which. No connection keeps the session; the next try refreshes it.
fn refresh(account: Account, s: Session) {
    if REFRESHING.with(|r| r.replace(true)) {
        return;
    }
    leptos::task::spawn_local(async move {
        use crate::screens::standing::Standing;
        use wameedh_supa::auth::AuthError;
        let result = match supa() {
            Some(supa) => Some(supa.auth().refresh(&s.refresh_token).await),
            None => None,
        };
        REFRESHING.with(|r| r.set(false));
        match result {
            Some(Ok(fresh)) => account.sign_in(fresh),
            Some(Err(
                e @ (AuthError::Rejected | AuthError::Coded(wameedh_core::ErrorCode::A410)),
            )) => {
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
            _ => {}
        }
    });
}

/// The token lasts an hour, and the app stays open longer (abdallah, 16 Dec: the audit
/// log answered A-401): refresh a minute before it runs out, and when the window comes
/// back after sleep, when the timer may not have run.
fn keep_fresh(account: Account) {
    let timer = StoredValue::new_local(None::<leptos::leptos_dom::helpers::TimeoutHandle>);
    Effect::new(move |_| {
        if let Some(h) = timer.get_value() {
            h.clear();
        }
        let Some(s) = account.session.get() else {
            timer.set_value(None);
            return;
        };
        let Some(t) = s.expires_at else { return };
        let now = (js_sys::Date::now() / 1000.0) as i64;
        let wait = (t - now - 60).max(0) as u64;
        let handle = set_timeout_with_handle(
            move || {
                // Only if this is still the session (a new one has its own timer).
                if let Some(cur) = account.session.get_untracked()
                    && cur.access_token == s.access_token
                {
                    refresh(account, cur);
                }
            },
            std::time::Duration::from_secs(wait),
        )
        .ok();
        timer.set_value(handle);
    });
    let check = move || {
        if let Some(s) = account.session.get_untracked()
            && expiring(&s)
        {
            refresh(account, s);
        }
    };
    let on_focus = window_event_listener(leptos::ev::focus, move |_| check());
    let on_visible = window_event_listener(leptos::ev::visibilitychange, move |_| check());
    std::mem::forget((on_focus, on_visible));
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
        powers_read: RwSignal::new(false),
        card: RwSignal::new(stored.as_ref().and_then(|s| recalled(CARD_KEY, &s.user.id))),
        tickets: RwSignal::new(
            stored
                .as_ref()
                .and_then(|s| recalled(TICKETS_KEY, &s.user.id)),
        ),
        tickets_error: RwSignal::new(None),
    };
    provide_context(account);
    if let Some(s) = stored {
        if expiring(&s) {
            refresh(account, s);
        } else {
            account.load_profile();
        }
    }
    keep_fresh(account);
    account
}
