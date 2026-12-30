//! P2.15 This browser's notifications: asking for them, telling the server where to send them
//! (`register_device`), and stopping them when the account leaves. The service worker
//! (assets/push.js) shows them. In the Android app, src-tauri/android does. In the Windows and
//! Linux apps, one shows while the app runs.

use js_sys::{Promise, Reflect};
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wameedh_core::Lang;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;
use wameedh_supa::inbox::Note;
use wameedh_supa::notify::Browser;
use wameedh_words::note::{plain, said, short};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;

use super::kept::{keep, kept};
use crate::screens::shell::is_web;
use crate::session::Account;

/// What the server was told about this browser or phone.
const KEY: &str = "wameedh.push";
/// The address an account left behind, for the server to forget.
const LEFT: &str = "wameedh.push-left";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Told {
    user: String,
    lang: Lang,
    address: String,
    day: String,
}

fn has(of: &JsValue, what: &str) -> bool {
    Reflect::has(of, &what.into()).unwrap_or(false)
}

/// A browser that can show them. An iPhone can once Wameedh is on its Home Screen.
fn able() -> bool {
    let w = window();
    is_web()
        && has(&w.navigator(), "serviceWorker")
        && has(&w, "PushManager")
        && has(&w, "Notification")
}

/// The Android app.
pub fn phone() -> bool {
    !is_web()
        && window()
            .navigator()
            .user_agent()
            .is_ok_and(|a| a.contains("Android"))
}

/// Asks the app around the page (src-tauri).
async fn native(command: &str, with: JsValue) -> Result<JsValue, JsValue> {
    let app = Reflect::get(&window(), &"__TAURI_INTERNALS__".into())?;
    let invoke: js_sys::Function = Reflect::get(&app, &"invoke".into())?.dyn_into()?;
    JsFuture::from(
        invoke
            .call2(&JsValue::NULL, &command.into(), &with)?
            .dyn_into::<Promise>()?,
    )
    .await
}

fn field(of: &JsValue, name: &str) -> Option<String> {
    Reflect::get(of, &name.into()).ok()?.as_string()
}

/// The note that was pressed on this phone, its session and the answer, once.
pub async fn pressed_here() -> [Option<String>; 3] {
    match native("plugin:notes|pressed", JsValue::UNDEFINED).await {
        Ok(p) => ["note", "session", "answer"].map(|k| field(&p, k)),
        Err(_) => [None, None, None],
    }
}

fn allowed() -> bool {
    able() && web_sys::Notification::permission() == web_sys::NotificationPermission::Granted
}

fn today() -> String {
    String::from(js_sys::Date::new_0().to_iso_string())
        .chars()
        .take(10)
        .collect()
}

fn forget_kept(key: &str) {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.remove_item(key);
        let _ = s.remove_item(&format!("{key}.at"));
    }
}

async fn done<T: JsCast>(p: Result<Promise, JsValue>) -> Result<T, JsValue> {
    JsFuture::from(p?).await?.dyn_into()
}

/// The browser or the phone asks its question, once: after an application is sent, and when a
/// switch in Settings is turned on. Once answered, it doesn't ask again.
pub fn ask(account: Account, lang: Lang) {
    if phone() {
        leptos::task::spawn_local(async move {
            let _ = native("plugin:notification|request_permission", JsValue::UNDEFINED).await;
            renew(account, lang);
        });
        return;
    }
    if !able() || web_sys::Notification::permission() == web_sys::NotificationPermission::Denied {
        return;
    }
    let asked = web_sys::Notification::request_permission();
    leptos::task::spawn_local(async move {
        if let Ok(p) = asked {
            let _ = JsFuture::from(p).await;
        }
        renew(account, lang);
    });
}

/// Tells the server where this browser is, when it may show notifications: at the first
/// time, in another account or language, and once a day, since a browser's address changes.
pub fn renew(account: Account, lang: Lang) {
    if phone() {
        leptos::task::spawn_local(renew_phone(account, lang));
        return;
    }
    if !allowed() {
        return;
    }
    let Ok((supa, s)) = account.server() else {
        return;
    };
    let same = kept::<Told>(KEY)
        .is_some_and(|(t, _)| t.user == s.user.id && t.lang == lang && t.day == today());
    if same {
        return;
    }
    leptos::task::spawn_local(async move {
        let Ok(key) = supa.push_key().await else {
            return;
        };
        // A browser without a push service (some refuse it): the Inbox still has every note.
        let Ok(b) = subscribed(&key).await else {
            return;
        };
        let here = account
            .session
            .with_untracked(|n| n.as_ref().is_some_and(|n| n.user.id == s.user.id));
        if here && supa.register_device(&s, &b, lang.tag()).await.is_ok() {
            keep(
                KEY,
                &Told {
                    user: s.user.id,
                    lang,
                    address: b.address,
                    day: today(),
                },
            );
        }
    });
}

/// The phone's address costs nothing to ask, so a new one is told at once.
async fn renew_phone(account: Account, lang: Lang) {
    let allowed = native(
        "plugin:notification|is_permission_granted",
        JsValue::UNDEFINED,
    )
    .await;
    if !allowed.is_ok_and(|a| a.is_truthy()) {
        return;
    }
    let Ok((supa, s)) = account.server() else {
        return;
    };
    // None: a build without Firebase, or Google can't be reached.
    let Some(address) = native("plugin:notes|address", JsValue::UNDEFINED)
        .await
        .ok()
        .and_then(|a| field(&a, "address"))
    else {
        return;
    };
    let told = Told {
        user: s.user.id.clone(),
        lang,
        address,
        day: today(),
    };
    let here = account
        .session
        .with_untracked(|n| n.as_ref().is_some_and(|n| n.user.id == s.user.id));
    if here
        && kept::<Told>(KEY).is_none_or(|(t, _)| t != told)
        && supa
            .register_phone(&s, &told.address, lang.tag())
            .await
            .is_ok()
    {
        keep(KEY, &told);
    }
}

async fn subscribed(key: &str) -> Result<Browser, JsValue> {
    let worker = window().navigator().service_worker();
    let _: web_sys::ServiceWorkerRegistration = done(Ok(worker.register("/push.js"))).await?;
    let ready: web_sys::ServiceWorkerRegistration = done(worker.ready()).await?;
    let pushes = ready.push_manager()?;
    let how = web_sys::PushSubscriptionOptionsInit::new();
    how.set_user_visible_only(true);
    how.set_application_server_key_opt_str(Some(key));
    let got = match done::<web_sys::PushSubscription>(pushes.subscribe_with_options(&how)).await {
        Ok(s) => s,
        // Subscribed with a key the server no longer has.
        Err(_) => {
            let old: web_sys::PushSubscription = done(pushes.get_subscription()).await?;
            JsFuture::from(old.unsubscribe()?).await?;
            done(pushes.subscribe_with_options(&how)).await?
        }
    };
    let keys = got.to_json()?.get_keys();
    Ok(Browser {
        address: got.endpoint(),
        p256dh: keys
            .as_ref()
            .and_then(|k| k.get_p256dh())
            .unwrap_or_default(),
        auth: keys.as_ref().and_then(|k| k.get_auth()).unwrap_or_default(),
    })
}

/// Nobody is signed in here any more: this browser or phone stops at once, also without a
/// connection.
pub fn leave() {
    if phone() {
        leptos::task::spawn_local(async {
            let _ = native("plugin:notes|leave", JsValue::UNDEFINED).await;
        });
    }
    let Some((told, _)) = kept::<Told>(KEY) else {
        return;
    };
    keep(LEFT, &told.address);
    forget_kept(KEY);
    if !able() {
        return;
    }
    leptos::task::spawn_local(async move {
        let worker = window().navigator().service_worker();
        if let Ok(r) =
            done::<web_sys::ServiceWorkerRegistration>(Ok(worker.get_registration())).await
            && let Ok(pushes) = r.push_manager()
            && let Ok(s) = done::<web_sys::PushSubscription>(pushes.get_subscription()).await
            && let Ok(p) = s.unsubscribe()
        {
            let _ = JsFuture::from(p).await;
        }
    });
}

/// The server forgets this browser too, before the session ends.
pub async fn forget(supa: &Supa, s: &Session) {
    if let Some((address, _)) = kept::<String>(LEFT) {
        let _ = supa.forget_device(s, &address).await;
        forget_kept(LEFT);
    }
}

/// The switch a note goes with (`app.note_type` in the database); none: always shown.
pub fn switch_of(kind: &str) -> Option<&'static str> {
    matches!(
        kind,
        "result" | "reminder" | "seat" | "task" | "workshop_message"
    )
    .then_some("applied")
}

/// In the Windows and Linux apps: a new note as the system's own notification.
pub fn toast(lang: Lang, note: &Note) {
    if is_web() || phone() {
        return;
    }
    let s = said(lang, note);
    let what = serde_json::json!({ "options": {
        "title": short(&s.title, 200),
        "body": short(&plain(&s.body), 400),
    }});
    if let Ok(what) = js_sys::JSON::parse(&what.to_string()) {
        leptos::task::spawn_local(async move {
            let _ = native("plugin:notification|notify", what).await;
        });
    }
}

#[cfg(test)]
mod tests {
    use super::switch_of;

    #[test]
    fn what_someone_applied_to_has_its_switch() {
        assert_eq!(switch_of("reminder"), Some("applied"));
        assert_eq!(switch_of("message"), None);
    }
}
