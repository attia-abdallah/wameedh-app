//! The copy a page keeps on the device, to show offline with when it was read. The key says
//! whose it is (`wameedh.media.<account>`), so nobody sees another account's.

use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;

use super::load::Load;
use crate::session::Account;

fn store() -> Option<web_sys::Storage> {
    window().local_storage().ok().flatten()
}

/// The time it is now, "14:05".
pub fn time_now() -> String {
    let d = js_sys::Date::new_0();
    format!("{:02}:{:02}", d.get_hours(), d.get_minutes())
}

/// Keeps `value`, with the time it is now.
pub fn keep(key: &str, value: &impl serde::Serialize) {
    if let (Some(st), Ok(j)) = (store(), serde_json::to_string(value)) {
        let _ = st.set_item(key, &j);
        let _ = st.set_item(&format!("{key}.at"), &time_now());
        let _ = st.set_item(&format!("{key}.on"), &crate::screens::tickets::today());
    }
}

/// What this device kept, and the time it was read ("14:05").
pub fn kept<T: serde::de::DeserializeOwned>(key: &str) -> Option<(T, String)> {
    let st = store()?;
    let v = serde_json::from_str(&st.get_item(key).ok()??).ok()?;
    let at = st.get_item(&format!("{key}.at")).ok().flatten();
    Some((v, at.unwrap_or_default()))
}

/// When it was read, its day too ("2026-12-08 21:40"); `said_when` writes it.
pub fn kept_when(key: &str) -> Option<String> {
    let st = store()?;
    let at = st.get_item(&format!("{key}.at")).ok()??;
    let on = st.get_item(&format!("{key}.on")).ok().flatten();
    Some(format!("{} {at}", on.unwrap_or_default()))
}

/// "Mon 8 Dec, 21:40"; only the time when the day isn't known.
pub fn said_when(lang: wameedh_core::Lang, at: &str) -> String {
    let (day, time) = at.split_once(' ').unwrap_or(("", at));
    match wameedh_core::date::Day::parse(day) {
        Some(d) => {
            let comma = crate::screens::contacts::comma(lang);
            format!("{}{comma}{time}", d.short_with_weekday(lang))
        }
        None => time.to_string(),
    }
}

impl Account {
    /// Reads a page into `into`, with the copy the device keeps under `key` (its account's).
    /// What already shows stays when it can't be read again; `still` says no when the page
    /// it was read for isn't open any more.
    pub fn read_kept<T>(
        self,
        into: RwSignal<Load<T>>,
        key: String,
        still: impl Fn() -> bool + 'static,
        ask: impl AsyncFnOnce(Supa, Session) -> Result<T, ErrorCode> + 'static,
    ) where
        T: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
    {
        let who = move || {
            self.session
                .with_untracked(|s| Some(s.as_ref()?.user.id.clone()))
        };
        let Some(me) = who() else { return };
        leptos::task::spawn_local(async move {
            let got = match self.server() {
                Ok((supa, s)) => ask(supa, s).await,
                Err(code) => Err(code),
            };
            if who().as_ref() != Some(&me) || !still() {
                return;
            }
            let new = shown_or_kept(got, &format!("wameedh.{key}.{me}"));
            let ready = |l: &Load<T>| matches!(l, Load::Ready(_));
            if ready(&new) || !into.with_untracked(ready) {
                into.set(new);
            }
        });
    }
}

/// Keeps what was read; without a connection, shows what was kept.
pub fn shown_or_kept<T>(got: Result<T, ErrorCode>, key: &str) -> Load<T>
where
    T: serde::Serialize + serde::de::DeserializeOwned,
{
    match got {
        Ok(v) => {
            keep(key, &v);
            Load::Ready(v)
        }
        Err(ErrorCode::D503) => match kept(key) {
            Some((v, _)) => Load::Ready(v),
            None => Err(ErrorCode::D503).into(),
        },
        Err(code) => Err(code).into(),
    }
}
