//! A video of the club, played in the app (R127: paused 379:30255, playing 379:30322, didn't
//! load 379:30391, can't be played 379:31193). It lies over its own first picture, on the
//! picture page and in Review. The player can't say who is asking, so the server first gives
//! an address that works for this one file, for a few hours.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::length;

/// Asks for the address of an original file: its id, and who gets the answer.
#[derive(Clone, Copy)]
pub struct Originals {
    pub url: Callback<(String, Callback<Result<String, ErrorCode>>)>,
}

/// Saves the original: the browser's own download, so its size doesn't matter. The installed
/// app hands it to the device's browser, which has the downloads folder.
pub(crate) fn save_original(url: &str) {
    let url = format!("{url}&save=1");
    if in_browser(&url) {
        return;
    }
    if let Some(a) = document()
        .create_element("a")
        .ok()
        .and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok())
    {
        a.set_href(&url);
        a.click();
    }
}

/// The installed app hands an address to the device's browser. Whether it did.
pub(crate) fn in_browser(url: &str) -> bool {
    if crate::screens::shell::is_web() {
        return false;
    }
    js_sys::Reflect::get(&window(), &"__TAURI_INTERNALS__".into())
        .and_then(|i| js_sys::Reflect::get(&i, &"invoke".into()).map(|f| (i, f)))
        .ok()
        .and_then(|(i, f)| Some((i, f.dyn_into::<js_sys::Function>().ok()?)))
        .and_then(|(i, f)| {
            let args = js_sys::Object::new();
            js_sys::Reflect::set(&args, &"url".into(), &url.into()).ok()?;
            f.call2(&i, &"plugin:opener|open_url".into(), &args).ok()
        })
        .is_some()
}

#[derive(Clone, PartialEq)]
enum Play {
    /// Its first picture, with the play button.
    Rest,
    /// The address is asked for, or it plays or is paused.
    On(Option<String>),
    Broken(ErrorCode),
}

/// Debug pages: "rest", "playing", "lost" (D-503) or "bad" (F-406).
#[component]
pub(crate) fn VideoPlayer(
    id: String,
    name: String,
    seconds: Option<u32>,
    originals: Originals,
    #[prop(optional_no_strip)] start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let play = RwSignal::new(match start {
        Some("playing") => Play::On(None),
        Some("lost") => Play::Broken(ErrorCode::D503),
        Some("bad") => Play::Broken(ErrorCode::F406),
        _ => Play::Rest,
    });
    let (at, long) = match start {
        Some("playing") => (12.0, 42.0),
        _ => (0.0, seconds.unwrap_or(0) as f64),
    };
    let (at, long) = (RwSignal::new(at), RwSignal::new(long));
    let going = RwSignal::new(start == Some("playing"));
    let id = StoredValue::new(id);
    let name = StoredValue::new(name);
    let frame = NodeRef::<leptos::html::Div>::new();
    let video = NodeRef::<leptos::html::Video>::new();

    let begin = move || {
        play.set(Play::On(None));
        originals.url.run((
            id.get_value(),
            Callback::new(move |got| {
                // Left while it was asked for.
                let _ = play.try_set(match got {
                    Ok(url) => Play::On(Some(url)),
                    Err(code) => Play::Broken(code),
                });
            }),
        ));
    };
    let flip = move || {
        if let Some(v) = video.get_untracked() {
            if v.paused() {
                let _ = v.play();
            } else {
                let _ = v.pause();
            }
        }
    };
    let failed = move || {
        // 2 is the connection. The player says 4 both for a format it can't read and for a
        // server it can't reach, so the server is asked again to tell which.
        let code = video
            .get_untracked()
            .and_then(|v| v.error())
            .map_or(4, |e| e.code());
        if code == 2 {
            play.set(Play::Broken(ErrorCode::D503));
            return;
        }
        originals.url.run((
            id.get_value(),
            Callback::new(move |got: Result<String, ErrorCode>| {
                let _ = play.try_set(Play::Broken(got.err().unwrap_or(ErrorCode::F406)));
            }),
        ));
    };
    let full = move || {
        let doc = document();
        if doc.fullscreen_element().is_some() {
            doc.exit_fullscreen();
            return;
        }
        let Some(f) = frame.get_untracked() else {
            return;
        };
        // An iPhone only makes the video itself full screen.
        if js_sys::Reflect::has(&f, &"requestFullscreen".into()).unwrap_or(false) {
            let _ = f.request_fullscreen();
        } else if let Some(v) = video.get_untracked()
            && let Ok(enter) = js_sys::Reflect::get(&v, &"webkitEnterFullscreen".into())
            && let Ok(enter) = enter.dyn_into::<js_sys::Function>()
        {
            let _ = enter.call0(&v);
        }
    };
    let clock = move || {
        format!(
            "{} / {}",
            length(at.get() as u32),
            length(long.get().round() as u32)
        )
    };
    let bar = move || {
        view! {
            <div class="vd-bar">
                <button type="button" class="vd-button" aria-label=move || t(ui.lang.get(), if going.get() { "vd-pause" } else { "vd-play" }, None)
                    on:click=move |_| flip()>
                    {move || view! { <IconView icon=if going.get() { Icon::Pause } else { Icon::Play } size=20 /> }}
                </button>
                <span class="vd-time" dir="ltr">{clock}</span>
                <span class="vd-track">
                    <span class="vd-played" style:inline-size=move || format!("{:.2}%", if long.get() > 0.0 { (at.get() / long.get() * 100.0).min(100.0) } else { 0.0 })></span>
                    <input type="range" min="0" step="1" max=move || long.get().max(1.0).to_string()
                        aria-label=tr("vd-position") aria-valuetext=clock
                        prop:value=move || at.get().to_string()
                        on:input=move |ev| if let (Some(v), Ok(to)) = (video.get_untracked(), event_target_value(&ev).parse::<f64>()) {
                            v.set_current_time(to);
                            at.set(to);
                        } />
                </span>
                <button type="button" class="vd-button" aria-label=tr("vd-full") on:click=move |_| full()>
                    <IconView icon=Icon::FullScreen size=20 />
                </button>
            </div>
        }
    };
    view! {
        <div class="vd" node_ref=frame>
            {move || match play.get() {
                Play::Rest => view! {
                    <button type="button" class="vd-play" aria-label=tr("vd-play") on:click=move |_| begin()>
                        <IconView icon=Icon::Play />
                    </button>
                    {seconds.map(|s| view! { <span class="md-length">{length(s)}</span> })}
                }.into_any(),
                Play::On(url) => view! {
                    {url.map(|url| view! {
                        <video node_ref=video class="vd-video" src=url autoplay playsinline preload="auto"
                            on:click=move |_| flip()
                            on:play=move |_| going.set(true)
                            on:pause=move |_| going.set(false)
                            on:timeupdate=move |_| if let Some(v) = video.get_untracked() { at.set(v.current_time()) }
                            on:loadedmetadata=move |_| if let Some(d) = video.get_untracked().map(|v| v.duration()).filter(|d| d.is_finite()) { long.set(d) }
                            on:error=move |_| failed()></video>
                    })}
                    {bar()}
                }.into_any(),
                Play::Broken(code) => {
                    let mut a = FluentArgs::new();
                    a.set("code", code.as_str());
                    a.set("name", name.get_value());
                    let bad = code == ErrorCode::F406;
                    let words = t(ui.lang.get(), if bad { "vd-bad" } else { "vd-lost" }, Some(&a));
                    view! {
                        // "Try again": pressing it does.
                        <div class="vd-broken" role="alert">
                            <button type="button" class="form-message form-message-error t-label-regular" disabled=bad
                                on:click=move |_| begin()>
                                <IconView icon=Icon::Alert size=18 /><span>{words}</span>
                            </button>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
