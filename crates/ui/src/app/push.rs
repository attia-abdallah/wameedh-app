//! Notifications (P2.15): the three switches of Settings, kept on the account; this browser
//! registered while someone is signed in; and what a pressed notification opens.

use super::{Nav, Route};
use crate::prefs;
use crate::shared::push;
use leptos::prelude::*;
use wameedh_supa::notify::SWITCHES;
use wasm_bindgen::prelude::Closure;
use wasm_bindgen::{JsCast, JsValue};

/// A notification that was pressed: its note, and the answer when one of a reminder's two
/// buttons was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pressed {
    pub note: String,
    /// The session, and whether they come.
    pub answer: Option<(String, bool)>,
}

impl Pressed {
    fn new(note: Option<String>, session: Option<String>, answer: Option<String>) -> Option<Self> {
        let id = |s: &String| {
            !s.is_empty()
                && s.len() <= 60
                && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')
        };
        let coming = match answer.as_deref() {
            Some("yes") => Some(true),
            Some("no") => Some(false),
            _ => None,
        };
        Some(Self {
            note: note.filter(id)?,
            answer: session.filter(id).zip(coming),
        })
    }
}

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// Workshops you applied to, new ones, club news.
    pub switches: [RwSignal<bool>; 3],
    /// The switch that wasn't saved went back: the error's code.
    pub failed: RwSignal<Option<String>>,
    /// The addresses open it.
    pub pressed: RwSignal<Option<Pressed>>,
    /// Something came while the app is open: the bell and the list.
    pub came: RwSignal<u32>,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        route,
        ui,
        ..
    } = nav;
    let user = Memo::new(move |_| {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    });
    let switches = SWITCHES.map(|k| RwSignal::new(prefs::notify(k)));
    // What the account has, as far as this device knows.
    let saved = StoredValue::new(SWITCHES.map(prefs::notify));
    let failed = RwSignal::new(None::<String>);
    let pressed = RwSignal::new(None::<Pressed>);
    let came = RwSignal::new(0u32);

    let show = move |i: usize, on: bool| {
        saved.update_value(|s| s[i] = on);
        prefs::store_notify(SWITCHES[i], on);
        if switches[i].get_untracked() != on {
            switches[i].set(on);
        }
    };
    let read = move || {
        let Ok((supa, s)) = account.server() else {
            return;
        };
        let before = saved.get_value();
        leptos::task::spawn_local(async move {
            if let Ok(off) = supa.my_notify_off(&s).await
                && user.get_untracked().as_ref() == Some(&s.user.id)
                // One was pressed meanwhile: it is newer.
                && saved.get_value() == before
            {
                for (i, k) in SWITCHES.iter().enumerate() {
                    show(i, !off.iter().any(|o| o == k));
                }
            }
        });
    };
    for (i, on) in switches.into_iter().enumerate() {
        Effect::new(move |_| {
            let wanted = on.get();
            if saved.with_value(|s| s[i] == wanted) {
                return;
            }
            saved.update_value(|s| s[i] = wanted);
            failed.set(None);
            if wanted {
                push::ask(account, ui.lang.get_untracked());
            }
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok((supa, s)) => supa.set_notify(&s, SWITCHES[i], wanted).await,
                    Err(code) => Err(code),
                };
                // Pressed again since: that one says.
                if saved.with_value(|s| s[i] != wanted) {
                    return;
                }
                match got {
                    Ok(()) => prefs::store_notify(SWITCHES[i], wanted),
                    Err(code) => {
                        show(i, !wanted);
                        failed.set(Some(code.as_str().into()));
                    }
                }
            });
        });
    }
    let in_settings = Memo::new(move |_| match route.get() {
        Route::Settings => true,
        Route::Tabs => pc.get() && pc_section.get() == "settings",
        _ => false,
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = user.get();
        let shown = in_settings.get();
        if was.as_ref() != Some(&who) || shown {
            failed.set(None);
            if who.is_some() {
                read();
            }
        }
        who
    });
    Effect::new(move |_| {
        let lang = ui.lang.get();
        if user.with(Option::is_some) {
            push::renew(account, lang);
        } else {
            push::leave();
        }
    });

    // The notification was pressed while the app was closed: its answer is in the address, and
    // leaves it, so a reload doesn't answer again.
    let location = window().location();
    if let (Ok(path), Ok(search)) = (location.pathname(), location.search())
        && let Some(note) = path.strip_prefix("/inbox/")
        && let Ok(asked) = web_sys::UrlSearchParams::new_with_str(&search)
        && let Some(p) = Pressed::new(Some(note.into()), asked.get("session"), asked.get("answer"))
        && p.answer.is_some()
    {
        if let Ok(h) = window().history() {
            let _ = h.replace_state_with_url(&JsValue::NULL, "", Some(&path));
        }
        pressed.set(Some(p));
    }
    // In the Android app: pressed while it was closed, then whatever comes or is pressed while
    // it is open (src-tauri/android/NotesPlugin.kt).
    if push::phone() {
        let look = move || {
            leptos::task::spawn_local(async move {
                let [note, session, answer] = push::pressed_here().await;
                if let Some(p) = Pressed::new(note, session, answer) {
                    pressed.set(Some(p));
                }
            });
        };
        look();
        let heard = Closure::<dyn Fn()>::new(move || {
            came.update(|n| *n += 1);
            look();
        });
        // For as long as the page is.
        let _ = window()
            .add_event_listener_with_callback("wameedh-note", heard.as_ref().unchecked_ref());
        heard.forget();
    }
    // Pressed, or come, while it is open: the service worker says so.
    let navigator = window().navigator();
    if js_sys::Reflect::has(&navigator, &"serviceWorker".into()).unwrap_or(false) {
        let heard =
            Closure::<dyn Fn(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
                let data = e.data();
                let field = |k: &str| {
                    js_sys::Reflect::get(&data, &k.into())
                        .ok()
                        .and_then(|v| v.as_string())
                };
                came.update(|n| *n += 1);
                if let Some(p) = Pressed::new(field("note"), field("session"), field("answer")) {
                    pressed.set(Some(p));
                }
            });
        // For as long as the page is. Set this way, those that waited for the page come too.
        navigator
            .service_worker()
            .set_onmessage(Some(heard.as_ref().unchecked_ref()));
        heard.forget();
    }
    Section {
        switches,
        failed,
        pressed,
        came,
    }
}

#[cfg(test)]
mod tests {
    use super::Pressed;

    #[test]
    fn a_pressed_button_answers_its_session() {
        let some = |s: &str| Some(s.to_string());
        let p = Pressed::new(some("n-1"), some("s-1"), some("no")).unwrap();
        assert_eq!(p.answer, Some(("s-1".into(), false)));
        assert_eq!(
            Pressed::new(some("n-1"), None, some("yes")).unwrap().answer,
            None
        );
        assert_eq!(
            Pressed::new(some("n-1"), some("s-1"), some("perhaps"))
                .unwrap()
                .answer,
            None
        );
        assert_eq!(Pressed::new(some("../me"), None, None), None);
        assert_eq!(Pressed::new(None, None, None), None);
    }
}
