//! A colour, typed or picked (P4.01 1459:106689, QR 1459:107183, phone sheet 1459:108683): the
//! box takes "#F4F4EF", the square at its end shows the colour and opens the picker. The
//! colours already on the design come first, then light and dark, then the colour itself. // printed

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};

use super::menu::lift;
use super::{Button, ButtonKind, Sheet};
use crate::app::Ui;
use crate::i18n::t;

/// "#0b1422" or "0B1422" as "#0B1422". // printed
pub fn hex(typed: &str) -> Option<String> {
    let h = typed.trim().trim_start_matches('#');
    (h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))
        .then(|| format!("#{}", h.to_ascii_uppercase()))
}

/// Red, green and blue, from 0 to 1.
fn parts(colour: &str) -> Option<[f64; 3]> {
    let h = hex(colour)?;
    let one = |i: usize| {
        u8::from_str_radix(&h[i..i + 2], 16)
            .ok()
            .map(|n| f64::from(n) / 255.0)
    };
    Some([one(1)?, one(3)?, one(5)?])
}

/// The colour (0 to 360), how strong (0 to 1) and how light (0 to 1).
fn to_hsv(colour: &str) -> Option<(f64, f64, f64)> {
    let [r, g, b] = parts(colour)?;
    let (most, least) = (r.max(g).max(b), r.min(g).min(b));
    let d = most - least;
    let h = if d == 0.0 {
        0.0
    } else if most == r {
        60.0 * ((g - b) / d).rem_euclid(6.0)
    } else if most == g {
        60.0 * ((b - r) / d + 2.0)
    } else {
        60.0 * ((r - g) / d + 4.0)
    };
    Some((h, if most == 0.0 { 0.0 } else { d / most }, most))
}

fn from_hsv((h, s, v): (f64, f64, f64)) -> String {
    let one = |n: f64| {
        let k = (n + h / 60.0) % 6.0;
        let c = v - v * s * k.min(4.0 - k).clamp(0.0, 1.0);
        (c * 255.0).round() as u8
    };
    format!("#{:02X}{:02X}{:02X}", one(5.0), one(3.0), one(1.0))
}

/// How far apart two colours are to the eye, from 1 (the same) to 21 (WCAG's measure).
pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let light = |c: &str| {
        let [r, g, b] = parts(c)?.map(|x| {
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        });
        Some(0.2126 * r + 0.7152 * g + 0.0722 * b)
    };
    let (a, b) = (light(a)?, light(b)?);
    Some((a.max(b) + 0.05) / (a.min(b) + 0.05))
}

/// The browser's own way to take a colour from the screen: Windows has it, most phones don't.
fn dropper() -> Option<js_sys::Function> {
    js_sys::Reflect::get(&window(), &"EyeDropper".into())
        .ok()?
        .dyn_into()
        .ok()
}

async fn from_the_page(dropper: js_sys::Function) -> Option<String> {
    let it = js_sys::Reflect::construct(&dropper, &js_sys::Array::new()).ok()?;
    let open: js_sys::Function = js_sys::Reflect::get(&it, &"open".into())
        .ok()?
        .dyn_into()
        .ok()?;
    let got: js_sys::Promise = open.call0(&it).ok()?.dyn_into().ok()?;
    // Esc: nothing was taken.
    let got: JsValue = wasm_bindgen_futures::JsFuture::from(got).await.ok()?;
    hex(&js_sys::Reflect::get(&got, &"sRGBHex".into())
        .ok()?
        .as_string()?)
}

/// The box a colour is typed in. What isn't a colour yet changes nothing; left so, the box
/// says again the colour there is.
#[component]
fn Typed(
    #[prop(into)] now: Signal<String>,
    set: Callback<String>,
    #[prop(into)] label: Signal<String>,
    children: Children,
) -> impl IntoView {
    let typed = RwSignal::new(now.get_untracked());
    Effect::new(move |_| {
        let n = now.get();
        if hex(&typed.get_untracked()).as_ref() != Some(&n) {
            typed.set(n);
        }
    });
    view! {
        <div class="field-box cf-box">
            <input class="field-input cf-input t-body" type="text" autocomplete="off" spellcheck="false" maxlength="7"
                aria-label=label prop:value=move || typed.get()
                on:input=move |ev| {
                    let v = event_target_value(&ev);
                    if let Some(c) = hex(&v) && c != now.get_untracked() {
                        set.run(c);
                    }
                    typed.set(v);
                }
                on:blur=move |_| typed.set(now.get_untracked()) />
            {children()}
        </div>
    }
}

/// The colours on the design, the square and the bar.
#[component]
fn Picker(
    #[prop(into)] now: Signal<String>,
    used: Signal<Vec<String>>,
    set: Callback<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| move || t(ui.lang.get(), k, None);
    // Kept apart from `now`: a grey has no colour of its own, and the bar stays where it was.
    let at = RwSignal::new(to_hsv(&now.get_untracked()).unwrap_or((0.0, 0.0, 0.0)));
    Effect::new(move |_| {
        let n = now.get();
        if from_hsv(at.get_untracked()) != n
            && let Some((h, s, v)) = to_hsv(&n)
        {
            at.update(|a| *a = (if s == 0.0 { a.0 } else { h }, s, v));
        }
    });
    let go = move |to: (f64, f64, f64)| {
        at.set(to);
        let c = from_hsv(to);
        if c != now.get_untracked() {
            set.run(c);
        }
    };
    // Where the pointer is on what it pressed, from 0 to 1 each way.
    let place = |ev: &web_sys::PointerEvent| {
        let el: web_sys::Element = ev.current_target()?.dyn_into().ok()?;
        let r = el.get_bounding_client_rect();
        let x = (f64::from(ev.client_x()) - r.left()) / r.width().max(1.0);
        let y = (f64::from(ev.client_y()) - r.top()) / r.height().max(1.0);
        Some((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
    };
    let hold = |ev: &web_sys::PointerEvent| {
        if let Some(el) = ev
            .current_target()
            .and_then(|e| e.dyn_into::<web_sys::Element>().ok())
        {
            let _ = el.set_pointer_capture(ev.pointer_id());
        }
    };
    let on_square = move |ev: web_sys::PointerEvent| {
        if let Some((x, y)) = place(&ev) {
            go((at.get_untracked().0, x, 1.0 - y));
        }
    };
    let on_bar = move |ev: web_sys::PointerEvent| {
        if let Some((x, _)) = place(&ev) {
            let (_, s, v) = at.get_untracked();
            go((x * 359.9, s, v));
        }
    };
    let square_keys = move |ev: web_sys::KeyboardEvent| {
        let by = if ev.shift_key() { 0.1 } else { 0.01 };
        let (x, y) = match ev.key().as_str() {
            "ArrowLeft" => (-by, 0.0),
            "ArrowRight" => (by, 0.0),
            "ArrowUp" => (0.0, by),
            "ArrowDown" => (0.0, -by),
            _ => return,
        };
        ev.prevent_default();
        let (h, s, v) = at.get_untracked();
        go((h, (s + x).clamp(0.0, 1.0), (v + y).clamp(0.0, 1.0)));
    };
    let bar_keys = move |ev: web_sys::KeyboardEvent| {
        let by = if ev.shift_key() { 10.0 } else { 1.0 };
        let by = match ev.key().as_str() {
            "ArrowLeft" | "ArrowDown" => -by,
            "ArrowRight" | "ArrowUp" => by,
            _ => return,
        };
        ev.prevent_default();
        let (h, s, v) = at.get_untracked();
        go(((h + by).rem_euclid(360.0), s, v));
    };
    let pure = move || from_hsv((at.get().0, 1.0, 1.0));
    let swatches = move || {
        used.get()
            .into_iter()
            .map(|c| {
                let (c1, c2) = (c.clone(), c.clone());
                view! {
                    <button type="button" class="cf-swatch" style=format!("background: {c};") aria-label=c.clone() title=c
                        aria-pressed=move || if now.get() == c1 { "true" } else { "false" }
                        on:click=move |_| set.run(c2.clone())></button>
                }
            })
            .collect_view()
    };
    view! {
        <span class="t-label">{tr("cf-used")}</span>
        <div class="cf-used">{swatches}</div>
        <div class="cf-square" dir="ltr" role="slider" tabindex="0" aria-label=tr("cf-light")
            aria-valuemin="0" aria-valuemax="100" aria-valuenow=move || (at.get().2 * 100.0).round()
            aria-valuetext=now style=move || format!("background-color: {};", pure())
            on:pointerdown=move |ev| { hold(&ev); on_square(ev); }
            on:pointermove=move |ev| if ev.buttons() & 1 == 1 { on_square(ev) }
            on:keydown=square_keys>
            <span class="cf-dot" style=move || {
                let (_, s, v) = at.get();
                format!("left: {:.2}%; top: {:.2}%; background: {};", s * 100.0, (1.0 - v) * 100.0, now.get())
            }></span>
        </div>
        <div class="cf-bar" dir="ltr" role="slider" tabindex="0" aria-label=tr("cd-colour")
            aria-valuemin="0" aria-valuemax="360" aria-valuenow=move || at.get().0.round()
            on:pointerdown=move |ev| { hold(&ev); on_bar(ev); }
            on:pointermove=move |ev| if ev.buttons() & 1 == 1 { on_bar(ev) }
            on:keydown=bar_keys>
            <span class="cf-dot" style=move || format!("left: {:.2}%; top: 50%; background: {};", at.get().0 / 3.6, pure())></span>
        </div>
    }
}

/// The picker under its button on PC, in a sheet on a phone. It goes inside a `menu-anchor`.
#[component]
pub fn ColourMenu(
    open: RwSignal<bool>,
    #[prop(into)] now: Signal<String>,
    used: Signal<Vec<String>>,
    set: Callback<String>,
    /// With the box to type in: nothing beside it has one.
    #[prop(optional)]
    typed: bool,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || t(ui.lang.get(), "cd-colour", None));
    let el = NodeRef::<html::Div>::new();
    let leave = move || {
        if let Some(b) = el
            .get_untracked()
            .and_then(|e| e.closest(".menu-anchor").ok().flatten())
            .and_then(|e| e.query_selector("button").ok().flatten())
            .and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok())
        {
            let _ = b.focus();
        }
        open.set(false);
    };
    Effect::new(move |_| {
        if let Some(e) = el.get() {
            let _ = lift(&e);
            let _ = e.focus();
        }
    });
    let resized = window_event_listener(leptos::ev::resize, move |_| {
        if !phone && open.get_untracked() {
            open.set(false);
        }
    });
    on_cleanup(move || resized.remove());
    let take = move |d: js_sys::Function| {
        view! {
            <div class="cd-quiet">
                <Button label=Signal::derive(move || t(ui.lang.get(), "cf-take", None)) kind=ButtonKind::Quiet
                    on_click=Callback::new(move |()| {
                        let d = d.clone();
                        leptos::task::spawn_local(async move {
                            if let Some(c) = from_the_page(d).await {
                                set.run(c);
                            }
                        });
                    }) />
            </div>
        }
    };
    if phone {
        return view! {
            <Sheet open=open title=label form=true
                actions=Box::new(move || view! {
                    <Button label=Signal::derive(move || t(ui.lang.get(), "cf-done", None))
                        on_click=Callback::new(move |()| open.set(false)) />
                }.into_any())>
                <div class="cf cf-tall">
                    <Typed now=now set=set label=label><span class="cf-now" style=move || format!("background: {};", now.get())></span></Typed>
                    <Picker now=now used=used set=set />
                </div>
            </Sheet>
        }
        .into_any();
    }
    view! {
        <Show when=move || open.get()>
            <div class="menu-away" on:click=move |_| leave() on:wheel=move |ev| ev.prevent_default()></div>
            <div class="menu cf cf-pop" role="dialog" aria-label=label tabindex="-1" node_ref=el
                on:keydown=move |ev| if ev.key() == "Escape" {
                    ev.prevent_default();
                    ev.stop_propagation();
                    leave();
                }>
                {typed.then(|| view! {
                    <Typed now=now set=set label=label><span class="cf-now" style=move || format!("background: {};", now.get())></span></Typed>
                })}
                <Picker now=now used=used set=set />
                {dropper().map(take)}
            </div>
        </Show>
    }
    .into_any()
}

/// Debug only: the picker is open from the start (`#certdesign-colour`, `#one-editcolour`).
#[cfg(debug_assertions)]
#[derive(Clone, Copy)]
pub struct PickerOpen;

/// The label, the box and the square that opens the picker.
#[component]
pub fn ColourField(
    #[prop(into)] now: Signal<String>,
    used: Signal<Vec<String>>,
    set: Callback<String>,
    /// Under the box, what is wrong with this colour here.
    #[prop(optional, into)]
    warning: MaybeProp<String>,
    #[prop(optional)] phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let label = Signal::derive(move || t(ui.lang.get(), "cd-colour", None));
    let open = RwSignal::new(false);
    #[cfg(debug_assertions)]
    if use_context::<PickerOpen>().is_some() {
        request_animation_frame(move || open.set(true));
    }
    view! {
        <div class="field">
            <span class="field-label t-label">{label}</span>
            <div class="menu-anchor menu-anchor-wide">
                <Typed now=now set=set label=label>
                    <button type="button" class="cf-now cf-open" style=move || format!("background: {};", now.get())
                        aria-haspopup="dialog" aria-expanded=move || if open.get() { "true" } else { "false" }
                        aria-label=move || t(ui.lang.get(), "cf-pick", None) title=move || t(ui.lang.get(), "cf-pick", None)
                        on:click=move |_| open.update(|o| *o = !*o)></button>
                </Typed>
                <ColourMenu open=open now=now used=used set=set phone=phone />
            </div>
            {move || warning.get().map(|w| view! { <p class="cf-warning t-caption" role="status">{w}</p> })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_is_the_same_there_and_back() {
        let all = "F4F4EF 0B1422 6B5A33 FF0000 00FF00 0000FF FFFFFF 000000 12AB9F C81E7A";
        for c in all.split(' ').map(|c| format!("#{c}")) {
            assert_eq!(from_hsv(to_hsv(&c).unwrap()), c);
        }
        assert_eq!(hex("#12"), None);
        assert_eq!(hex(" f4f4ef").as_deref(), Some("#F4F4EF")); // printed
    }

    #[test]
    fn colours_close_to_each_other_are_told() {
        let far = contrast("#F4F4EF", "#171F29").unwrap(); // printed
        let near = contrast("#3E4C5E", "#171F29").unwrap(); // printed
        assert!(far > 12.0, "{far}");
        assert!(near < 3.0, "{near}");
        assert!((contrast("#FFFFFF", "#000000").unwrap() - 21.0).abs() < 0.01); // printed
    }
}
