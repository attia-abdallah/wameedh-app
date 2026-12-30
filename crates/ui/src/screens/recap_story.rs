//! The year recap itself (P8.05, phone 305:44961 and on; R125 "A, one trace"): one long board
//! travelled down, a copper trace drawing itself ahead, every moment on a via. A tap or a swipe
//! up goes on, a slow drag moves the board and lets go, the arrow keys work on PC. The last
//! screen ends in the base of the bulb: tap it for the light, then thank you.
//! The editor and the preview show the same story, standing still.

use leptos::html;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::recap::{Layer, Recap, Screen, Shot};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::certificates_confirm::with_n;
use crate::screens::media::{Thumbs, length};
use crate::screens::recap_words::{
    Part, counted, figure, moment, month, said, screens, shots, starts, steps, your_year,
};

/// The pictures of a story: small copies, large ones, and the uploaded backgrounds.
#[derive(Clone, Copy)]
pub struct StoryPictures {
    pub small: Thumbs,
    pub large: Thumbs,
    pub backs: Thumbs,
}

/// What a press in the story opens; nothing in a preview.
#[derive(Clone, Copy)]
pub struct StoryActs {
    pub close: Callback<()>,
    /// Every picture and video they are in (R127).
    pub all: Callback<()>,
    pub open: Callback<String>,
    pub save: Callback<()>,
}

/// How far a drag goes before it lets go into the next screen, as a part of the height.
const LETS_GO: f64 = 0.18;

pub fn reduced() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

/// Counts from 0 up to `to` while `on`, in 700 ms.
fn counting(to: u32, on: Signal<bool>, wait: u32) -> Signal<u32> {
    let shown = RwSignal::new(if on.get_untracked() { 0 } else { to });
    let run = StoredValue::new(0_u32);
    Effect::new(move |_| {
        if !on.get() {
            shown.set(to);
            return;
        }
        run.update_value(|r| *r += 1);
        let mine = run.get_value();
        shown.set(0);
        const TICKS: u32 = 20;
        for i in 1..=TICKS {
            set_timeout(
                move || {
                    if run.try_get_value() == Some(mine) {
                        // Slower as it gets there.
                        let left = 1.0 - f64::from(i) / f64::from(TICKS);
                        let n = f64::from(to) * (1.0 - left * left);
                        let _ = shown.try_set(if i == TICKS { to } else { n.floor() as u32 });
                    }
                },
                std::time::Duration::from_millis(u64::from(wait + i * 35)),
            );
        }
    });
    shown.into()
}

/// A picture that is asked for when its screen is near.
#[component]
fn Picture(
    shot: Shot,
    thumbs: Thumbs,
    near: Signal<bool>,
    #[prop(optional_no_strip)] number: Option<usize>,
    #[prop(optional_no_strip)] on_open: Option<Callback<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let id = StoredValue::new(shot.id.clone());
    Effect::new(move |_| {
        if near.get()
            && !thumbs
                .urls
                .with_untracked(|u| u.contains_key(&id.get_value()))
        {
            thumbs.want.run(id.get_value());
        }
    });
    let url = Memo::new(move |_| thumbs.urls.with(|u| id.with_value(|id| u.get(id).cloned())));
    let label = move || {
        let lang = ui.lang.get();
        let key = if shot.kind == "video" {
            "rcp-a-video"
        } else {
            "md-picture"
        };
        t(lang, key, None)
    };
    let inside = view! {
        <span class="rcp-shot">
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" draggable="false" /> })}
            {shot.seconds.map(|s| view! { <span class="md-length" aria-hidden="true">{length(s)}</span> })}
        </span>
        {number.map(|n| view! { <span class="rcp-no t-caption" aria-hidden="true">{format!("{n:02}")}</span> })}
    };
    match on_open {
        Some(open) => view! {
            <button type="button" class="rcp-picture" aria-label=label
                on:click=move |ev| { ev.stop_propagation(); open.run(id.get_value()) }>{inside}</button>
        }
        .into_any(),
        None => view! { <span class="rcp-picture" role="img" aria-label=label>{inside}</span> }.into_any(),
    }
}

/// The type scale, by the name a layer keeps.
fn type_class(style: &str) -> &'static str {
    match style {
        "display" => "t-display",
        "title" => "t-title",
        "heading" => "t-headline",
        "caption" => "t-caption",
        _ => "t-body",
    }
}

fn colour_class(colour: &str) -> &'static str {
    match colour {
        "ink" => "rcp-ink",
        "light" => "rcp-light",
        "copy" => "rcp-copy",
        _ => "rcp-muted",
    }
}

/// Everything one layer needs to draw itself.
#[derive(Clone, Copy)]
struct Here {
    lang: Lang,
    recap: StoredValue<Recap>,
    pictures: StoryPictures,
    acts: Option<StoryActs>,
    /// The screen is the one shown, for the first time.
    plays: Signal<bool>,
    near: Signal<bool>,
}

fn layer_view(
    h: Here,
    s: &Screen,
    l: &Layer,
    wait: u32,
    via: bool,
    numbers_from: usize,
) -> AnyView {
    let lang = h.lang;
    let anim = l.anim.clone().unwrap_or_else(|| "rise".into());
    let style = l.style.clone().unwrap_or_else(|| "body".into());
    let inner = match l.kind.as_str() {
        "text" => {
            let text = h.recap.with_value(|r| said(lang, l, r)).unwrap_or_default();
            let class = format!(
                "{} {}",
                type_class(&style),
                colour_class(l.colour.as_deref().unwrap_or("ink"))
            );
            view! { <p class=class dir="auto">{text}</p> }.into_any()
        }
        "number" => {
            let stat = l.stat.clone().unwrap_or_default();
            let n = h
                .recap
                .with_value(|r| r.facts.numbers.get(&stat).copied().unwrap_or(0));
            if l.shown.as_deref() == Some("stars") {
                // Ten at most are drawn; the number says the rest.
                let stars = (0..n.min(10))
                    .map(|i| view! {
                        <span class="rcp-star" style=format!("--i:{i}")><IconView icon=Icon::Star size=44 /></span>
                    })
                    .collect_view();
                view! {
                    <p class="t-large-title rcp-ink">{with_n(lang, "rcp-stars-year", n as usize)}</p>
                    <div class="rcp-stars" aria-hidden="true">{stars}</div>
                }
                .into_any()
            } else {
                let (_, what) = figure(lang, &stat, n);
                let on = Signal::derive({
                    let counts = anim == "count";
                    move || counts && h.plays.get() && !reduced()
                });
                let shown = counting(n, on, wait);
                view! {
                    <p class="t-display rcp-ink" aria-label=counted(lang, &stat, n)>
                        <span aria-hidden="true">{move || shown.get()}</span>
                    </p>
                    <p class="t-body rcp-copy" aria-hidden="true">{what}</p>
                }
                .into_any()
            }
        }
        "moments" => {
            let all = h.recap.with_value(|r| r.facts.moments.clone());
            let n = all.len().max(1) as u32;
            all.iter()
                .enumerate()
                .map(|(i, m)| {
                    let (title, line) = moment(lang, m);
                    let at = wait + 1000 * i as u32 / n;
                    view! {
                        <div class="rcp-stop" style=format!("--t:{at}ms")>
                            <span class="rcp-via" aria-hidden="true"></span>
                            <p class="t-label rcp-copy">{month(lang, &m.day)}</p>
                            <p class="t-headline rcp-ink" dir="auto">{title}</p>
                            <p class="t-body rcp-copy" dir="auto">{line}</p>
                        </div>
                    }
                })
                .collect_view()
                .into_any()
        }
        "pictures" => {
            let all = h.recap.with_value(|r| shots(l, r));
            let open = h.acts.map(|a| a.open);
            let alone =
                matches!(s.kind.as_str(), "picture") || (all.len() == 1 && s.kind != "took");
            if alone {
                all.into_iter()
                    .take(1)
                    .map(|x| view! {
                        <div class="rcp-alone">
                            <Picture shot=x thumbs=h.pictures.large near=h.near number=Some(numbers_from) on_open=open />
                        </div>
                    })
                    .collect_view()
                    .into_any()
            } else if s.kind == "took" {
                let strip = all
                    .into_iter()
                    .map(|x| view! { <Picture shot=x thumbs=h.pictures.small near=h.near number=None on_open=open /> })
                    .collect_view();
                view! { <div class="rcp-strip">{strip}</div> }.into_any()
            } else {
                let shown = all.len();
                let every = h.recap.with_value(|r| (r.pictures + r.videos) as usize);
                let auto = l.items.is_none();
                let sheet = all
                    .into_iter()
                    .map(|x| view! { <Picture shot=x thumbs=h.pictures.small near=h.near number=None on_open=open /> })
                    .collect_view();
                view! {
                    {(auto && every > shown).then(|| view! {
                        <p class="t-body rcp-copy">{with_n(lang, "rcp-of-them", shown)}</p>
                    })}
                    <div class="rcp-sheet" class:rcp-pile=anim == "pile">{sheet}</div>
                    {(auto && every > shown).then(|| {
                        let all = h.acts.map(|a| a.all);
                        view! {
                            <div class="rcp-all">
                                <Button label=Signal::derive(move || t(lang, "see-all", None)) kind=ButtonKind::Secondary
                                    on_click=Callback::new(move |()| if let Some(a) = all { a.run(()) }) />
                            </div>
                        }
                    })}
                }
                .into_any()
            }
        }
        "bulb" => view! { <span class="rcp-bulb" aria-hidden="true"></span> }.into_any(),
        _ => return ().into_any(),
    };
    let place =
        l.at.map(|[x, y, w]| {
            format!("inset-inline-start:{x}%;inset-block-start:{y}%;inline-size:{w}%;")
        })
        .unwrap_or_default();
    let class = format!("rcp-layer rcp-{} rcp-a-{anim} rcp-z-{style}", l.kind);
    let is = l.kind.clone();
    view! {
        <div class=class class:rcp-moved=l.at.is_some() data-layer=l.id.clone() style=format!("{place}--t:{wait}ms")>
            {(via && is != "moments").then(|| view! { <span class="rcp-via" aria-hidden="true"></span> })}
            {inner}
        </div>
    }
    .into_any()
}

/// The trace turning into the base of the bulb, for a screen this wide (305:45171).
fn into_the_bulb(width: f64) -> (String, f64) {
    let to = (width / 2.0 - 34.0).max(60.0);
    let path = format!("M2 0 V300 L32 330 H{} L{} 300 V248", to - 28.0, to + 2.0);
    (path, to + 4.0)
}

#[component]
pub fn Story(
    #[prop(into)] recap: Signal<Recap>,
    /// Which bar of the top is reached.
    step: RwSignal<usize>,
    pictures: StoryPictures,
    /// None in a preview: nothing opens.
    #[prop(optional_no_strip)]
    acts: Option<StoryActs>,
    /// In the editor: nothing moves, and a press picks a layer.
    #[prop(optional)]
    still: bool,
    /// Said over the last screen: saved, or its error.
    #[prop(optional, into)]
    saved: Signal<Option<Result<(), String>>>,
    #[prop(optional, into)] saving: Signal<bool>,
    /// The layer being edited, and what a press on one does.
    #[prop(optional, into)]
    marked: Signal<Option<String>>,
    #[prop(optional)] on_layer: Option<Callback<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let root = NodeRef::<html::Div>::new();
    let shown = Memo::new(move |_| screens(ui.lang.get(), &recap.get()));
    let bars = Memo::new(move |_| shown.with(|s| steps(s)));
    let last = move || bars.with(Vec::len).saturating_sub(1);
    let now = Memo::new(move |_| step.get().min(last()));
    let panel = Memo::new(move |_| bars.with(|b| b.get(now.get()).map_or(0, |x| x.0)));
    let part = Memo::new(move |_| bars.with(|b| b.get(now.get()).map_or(Part::Whole, |x| x.1)));
    let live = !still;
    // The furthest screen seen: going back doesn't play it again.
    let far = RwSignal::new(None::<usize>);
    Effect::new(move |was: Option<usize>| {
        let p = panel.get();
        if let Some(w) = was
            && w != p
        {
            far.update(|f| *f = Some(f.map_or(w, |f| f.max(w))));
        }
        p
    });
    // The drag: how far the board moved, as a part of its height.
    let drag = RwSignal::new(None::<f64>);
    let from = StoredValue::new(None::<(i32, f64, f64)>);
    let height = move || {
        root.get_untracked()
            .map_or(740.0, |r| f64::from(r.offset_height()).max(1.0))
    };
    let width = RwSignal::new(393.0);
    Effect::new(move |_| {
        shown.track();
        if let Some(r) = root.get() {
            let w = f64::from(r.offset_width());
            if w > 0.0 {
                width.set(w);
            }
        }
    });
    let next = move || {
        // The light is lit by its own press.
        if now.get_untracked() < last() {
            step.set(now.get_untracked() + 1);
        } else if let Some(a) = acts
            && part.get_untracked() != Part::Thanks
        {
            a.close.run(());
        }
    };
    let back = move || {
        let n = now.get_untracked();
        // From thank you, past the light, which is lit already.
        let by = if part.get_untracked() == Part::Thanks {
            2
        } else {
            1
        };
        step.set(n.saturating_sub(by));
    };
    if acts.is_some() {
        let keys = window_event_listener(leptos::ev::keydown, move |ev| {
            // A window over the story has its own keys.
            if document()
                .query_selector("dialog[open]")
                .ok()
                .flatten()
                .is_some()
            {
                return;
            }
            let rtl = ui.lang.get_untracked() == Lang::Ar;
            match (ev.key().as_str(), rtl) {
                ("ArrowDown" | "PageDown", _) | ("ArrowRight", false) | ("ArrowLeft", true) => {
                    next()
                }
                ("ArrowUp" | "PageUp", _) | ("ArrowLeft", false) | ("ArrowRight", true) => back(),
                ("Escape", _) => {
                    if let Some(a) = acts {
                        a.close.run(());
                    }
                }
                _ => return,
            }
            ev.prevent_default();
        });
        on_cleanup(move || keys.remove());
    }
    let on_press = move |ev: &leptos::ev::PointerEvent| -> bool {
        ev.target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|t| t.closest("button, a").ok().flatten())
            .is_some()
    };
    let down = move |ev: leptos::ev::PointerEvent| {
        if !live || ev.button() != 0 || on_press(&ev) {
            return;
        }
        from.set_value(Some((
            ev.pointer_id(),
            f64::from(ev.client_y()),
            js_sys::Date::now(),
        )));
    };
    let moved = move |ev: leptos::ev::PointerEvent| {
        let Some((id, y, _)) = from.get_value() else {
            return;
        };
        if id != ev.pointer_id() {
            return;
        }
        let by = (f64::from(ev.client_y()) - y) / height();
        if drag.get_untracked().is_none() && by.abs() * height() < 8.0 {
            return;
        }
        if drag.get_untracked().is_none()
            && let Some(r) = root.get_untracked()
        {
            let _ = r.set_pointer_capture(id);
        }
        // Past the first and the last it only gives a little.
        let edge = (by > 0.0 && panel.get_untracked() == 0)
            || (by < 0.0 && panel.get_untracked() + 1 >= shown.with_untracked(Vec::len));
        drag.set(Some(if edge { by * 0.15 } else { by }.clamp(-1.0, 1.0)));
    };
    let up = move |ev: leptos::ev::PointerEvent| {
        let Some((id, y, since)) = from.get_value() else {
            return;
        };
        if id != ev.pointer_id() {
            return;
        }
        from.set_value(None);
        let by = (f64::from(ev.client_y()) - y) / height();
        let was = drag.get_untracked();
        drag.set(None);
        if was.is_none() {
            // A tap goes on.
            if part.get_untracked() == Part::Whole {
                next();
            }
            return;
        }
        let quick = js_sys::Date::now() - since < 260.0 && by.abs() > 0.04;
        let lets_go = by.abs() > LETS_GO || quick;
        if !lets_go {
            return;
        }
        if by > 0.0 {
            back();
        } else if part.get_untracked() == Part::Whole {
            next();
        }
    };
    let board = move || {
        let p = panel.get() as f64;
        let d = drag.get().unwrap_or(0.0);
        format!("transform:translateY({}%)", (d - p) * 100.0)
    };
    let panels = move || {
        let lang = ui.lang.get();
        let recap = StoredValue::new(recap.get());
        let all = shown.get();
        let count = all.len();
        all.into_iter()
            .enumerate()
            .map(|(i, s)| {
                let is_now = Signal::derive(move || panel.get() == i);
                let seen = Signal::derive(move || !live || far.get().is_some_and(|f| f >= i));
                let plays = Signal::derive(move || live && is_now.get() && !seen.get());
                let near = Signal::derive(move || panel.get().abs_diff(i) <= 1);
                let h = Here { lang, recap, pictures, acts, plays, near };
                let light = s.kind == "light";
                let line = (s.back == "trace" && !light) || s.layers.iter().any(|l| l.kind == "trace");
                // Numbers each have a via, the others one for the screen.
                let every = s.layers.iter().filter(|l| l.kind == "number").count() > 1;
                let ahead = recap.with_value(|r| {
                    let sheet = r.screens.iter().flat_map(|s| &s.layers)
                        .find(|l| l.what.as_deref() == Some("in"));
                    sheet.map_or(0, |l| shots(l, r).len())
                });
                let at = starts(&s.layers);
                let first = s.layers.iter().position(|l| l.kind != "trace");
                let layers = s.layers.iter().enumerate()
                    .map(|(j, l)| {
                        let via = line && l.at.is_none() && l.kind != "bulb" && (every && l.kind == "number" || Some(j) == first);
                        layer_view(h, &s, l, at[j], via, ahead + 1)
                    })
                    .collect_view();
                let back = s.file.clone().filter(|_| s.back == "file").map(|f| {
                    let video = recap.with_value(|r| r.files.get(&f).is_some_and(|b| b.video));
                    let id = StoredValue::new(f);
                    Effect::new(move |_| {
                        if near.get() && !pictures.backs.urls.with_untracked(|u| u.contains_key(&id.get_value())) {
                            pictures.backs.want.run(id.get_value());
                        }
                    });
                    move || {
                        let u = pictures.backs.urls.with(|u| id.with_value(|f| u.get(f).cloned())).filter(|u| !u.is_empty())?;
                        Some(if video {
                            view! { <video class="rcp-back" src=u autoplay=live loop=true prop:muted=true playsinline=true></video> }.into_any()
                        } else {
                            view! { <img class="rcp-back" src=u alt="" draggable="false" /> }.into_any()
                        })
                    }
                });
                let plate = s.back == "file";
                let class = format!("rcp-panel rcp-k-{}", s.kind);
                let light_part = light.then(|| view! {
                    <Light width=width.into() part=part.into() live=live on_light=Callback::new(move |()| step.set(now.get_untracked() + 1)) />
                });
                let save = light.then(|| {
                    let save = acts.map(|a| a.save);
                    view! {
                        <div class="rcp-save">
                            <Button label=Signal::derive(move || t(ui.lang.get(), "rcp-save", None)) kind=ButtonKind::Secondary busy=saving
                                on_click=Callback::new(move |()| if let Some(s) = save { s.run(()) }) />
                        </div>
                    }
                });
                view! {
                    <section class=class
                        class:rcp-now=move || is_now.get()
                        class:rcp-plays=move || plays.get()
                        class:rcp-seen=move || seen.get() && !plays.get()
                        class:rcp-drags=move || drag.get().is_some()
                        class:rcp-thanked=move || light && is_now.get() && part.get() == Part::Thanks
                        class:rcp-plated=plate
                        inert=move || !is_now.get()
                        style:--drawn=move || {
                            let d = drag.get()?;
                            let coming = d < 0.0 && panel.get() + 1 == i;
                            Some(if coming { -d } else { 1.0 }.to_string())
                        }
                        aria-hidden=move || (!is_now.get()).then_some("true")>
                        {back}
                        {line.then(|| view! { <span class="rcp-trace" class:rcp-trace-ends=i + 1 == count aria-hidden="true"></span> })}
                        {light_part}
                        <div class="rcp-body">{layers}{save}</div>
                    </section>
                }
            })
            .collect_view()
    };
    // The layer being edited has a dashed frame.
    Effect::new(move |_| {
        let on = marked.get();
        shown.track();
        panel.track();
        if on_layer.is_none() {
            return;
        }
        request_animation_frame(move || {
            let Some(Some(r)) = root.try_get_untracked() else {
                return;
            };
            let Ok(all) = r.query_selector_all("[data-layer]") else {
                return;
            };
            for i in 0..all.length() {
                let Some(e) = all
                    .item(i)
                    .and_then(|n| n.dyn_into::<web_sys::Element>().ok())
                else {
                    continue;
                };
                let is = e.get_attribute("data-layer") == on
                    && e.closest(".rcp-now").ok().flatten().is_some();
                let _ = e.class_list().toggle_with_force("rcp-marked", is);
            }
        });
    });
    let pick = move |ev: leptos::ev::MouseEvent| {
        let Some(f) = on_layer else { return };
        let id = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .and_then(|t| t.closest("[data-layer]").ok().flatten())
            .and_then(|e| e.get_attribute("data-layer"));
        if let Some(id) = id {
            f.run(id);
        }
    };
    let said_of = move || {
        let ok = saved.get()?;
        let lang = ui.lang.get();
        (part.get() == Part::Thanks).then(|| match ok {
            Ok(()) => view! {
                <p class="form-message form-message-success t-label-regular rcp-said" role="status">
                    <IconView icon=Icon::Check size=18 /><span>{t(lang, "rcp-saved", None)}</span>
                </p>
            }
            .into_any(),
            Err(code) => view! {
                <p class="form-message form-message-error t-label-regular rcp-said" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{crate::screens::certificates_confirm::with(lang, "rcp-not-saved", &[("code", code)])}</span>
                </p>
            }
            .into_any(),
        })
    };
    view! {
        <div class="rcp" class:rcp-live=live node_ref=root
            role="group" aria-roledescription="story"
            aria-label=move || your_year(ui.lang.get(), recap.with(|r| r.year))
            on:pointerdown=down on:pointermove=moved on:pointerup=up
            on:pointercancel=move |_| { from.set_value(None); drag.set(None) }
            on:click=pick>
            <div class="rcp-board" class:rcp-board-held=move || drag.get().is_some() style=board>{panels}</div>
            <div class="rcp-top">
                <div class="rcp-bars" aria-hidden="true">
                    {move || (0..bars.with(Vec::len)).map(|i| view! {
                        <span class="rcp-bar" class:rcp-bar-on=move || i <= now.get()></span>
                    }).collect_view()}
                </div>
                <div class="rcp-head">
                    <p class="t-label rcp-copy">{move || your_year(ui.lang.get(), recap.with(|r| r.year))}</p>
                    {match acts {
                        Some(a) => view! {
                            <IconButton icon=Icon::Close label=Signal::derive(move || t(ui.lang.get(), "panel-close", None)) on_click=a.close />
                        }.into_any(),
                        None => view! { <span class="rcp-x" aria-hidden="true"><IconView icon=Icon::Close size=24 /></span> }.into_any(),
                    }}
                </div>
            </div>
            {said_of}
            <p class="rcp-heard" role="status">{move || with_step(ui.lang.get(), now.get() + 1, last() + 1)}</p>
        </div>
    }
}

/// "Screen 2 of 9", heard only.
fn with_step(lang: Lang, n: usize, of: usize) -> String {
    let mut a = fluent_bundle::FluentArgs::new();
    a.set("n", n);
    a.set("of", of);
    t(lang, "rcp-step", Some(&a))
}

/// The trace, the bulb it ends in, and its light: once, with a press.
#[component]
fn Light(
    width: Signal<f64>,
    part: Signal<Part>,
    live: bool,
    on_light: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lit = move || part.get() == Part::Thanks;
    // The light plays when it is pressed, not when the last screen is opened again.
    let pressed = RwSignal::new(false);
    Effect::new(move |was: Option<bool>| {
        let on = lit();
        if live && on && was == Some(false) {
            pressed.set(true);
        }
        on
    });
    let trace = move || {
        let (d, w) = into_the_bulb(width.get());
        let size = format!("0 0 {w} 332");
        view! {
            <svg class="rcp-bend" viewBox=size width=w height="332" aria-hidden="true">
                <path class="rcp-bend-line" d=d pathLength="1" />
            </svg>
        }
    };
    view! {
        <div class="rcp-light-place">
            {trace}
            <button type="button" class="rcp-mark reveal-mark" class:flash=move || pressed.get() && lit() class:rcp-lit=lit
                disabled=move || !live || lit()
                aria-label=move || t(ui.lang.get(), "rcp-tap", None)
                on:click=move |ev| { ev.stop_propagation(); on_light.run(()) }>
                <span class="mark-base"></span>
                <span class="mark-lit"></span>
                <span class="spark"></span>
            </button>
            <p class="rcp-tap t-label-regular" aria-hidden="true">{move || t(ui.lang.get(), "rcp-tap", None)}</p>
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_trace_bends_into_the_middle_of_any_screen() {
        let (d, w) = into_the_bulb(393.0);
        assert_eq!(d, "M2 0 V300 L32 330 H134.5 L164.5 300 V248");
        assert!((w - 166.5).abs() < 0.01);
        assert!(into_the_bulb(100.0).1 > 60.0);
    }
}
