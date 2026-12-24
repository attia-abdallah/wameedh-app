//! The copy a page keeps on the device, to show offline with when it was read. The key says
//! whose it is (`wameedh.media.<account>`), so nobody sees another account's.

use leptos::prelude::*;
use wameedh_core::ErrorCode;

use super::load::Load;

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
    }
}

/// What this device kept, and the time it was read ("14:05").
pub fn kept<T: serde::de::DeserializeOwned>(key: &str) -> Option<(T, String)> {
    let st = store()?;
    let v = serde_json::from_str(&st.get_item(key).ok()??).ok()?;
    let at = st.get_item(&format!("{key}.at")).ok().flatten();
    Some((v, at.unwrap_or_default()))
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
