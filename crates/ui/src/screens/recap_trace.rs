//! The last screen of a recap as a picture to keep (P8.05, 305:45200): the trace, the lit bulb
//! it ends in, thank you and the year, 1080 by 1920, drawn on the device.

use leptos::prelude::*;
use wameedh_core::Lang;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, HtmlImageElement};

/// What the picture says.
pub struct Card {
    pub lang: Lang,
    pub year: String,
    pub thanks: String,
    pub line: String,
}

const W: f64 = 1080.0;
const H: f64 = 1920.0;
/// A phone's screen is 393 wide in Figma.
const S: f64 = W / 393.0;

fn colour(name: &str) -> String {
    let root = document().document_element();
    root.and_then(|r| window().get_computed_style(&r).ok().flatten())
        .and_then(|s| s.get_property_value(name).ok())
        .map(|v| v.trim().to_string())
        .unwrap_or_default()
}

/// The lines a text takes in this width.
fn lines(ctx: &CanvasRenderingContext2d, text: &str, width: f64) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        let longer = match all.last() {
            Some(l) => format!("{l} {word}"),
            None => word.to_string(),
        };
        let fits = ctx.measure_text(&longer).is_ok_and(|m| m.width() <= width);
        match all.last_mut() {
            Some(l) if fits => *l = longer,
            _ => all.push(word.to_string()),
        }
    }
    all
}

fn drawn(card: &Card, mark: &HtmlImageElement) -> Option<HtmlCanvasElement> {
    let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width(W as u32);
    canvas.set_height(H as u32);
    let ctx: CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.set_fill_style_str(&colour("--page"));
    ctx.fill_rect(0.0, 0.0, W, H);
    let rtl = card.lang == Lang::Ar;
    // The trace comes from the reader's side into the middle.
    let x = |v: f64| if rtl { W - v * S } else { v * S };
    ctx.set_stroke_style_str(&colour("--copper"));
    ctx.set_line_width(4.0 * S);
    ctx.set_line_join("round");
    ctx.set_line_cap("butt");
    ctx.begin_path();
    ctx.move_to(x(34.0), 0.0);
    for (px, py) in [
        (34.0, 411.0),
        (64.0, 441.0),
        (168.5, 441.0),
        (196.5, 411.0),
        (196.5, 358.0),
    ] {
        ctx.line_to(x(px), py * S);
    }
    ctx.stroke();
    ctx.draw_image_with_html_image_element_and_dw_and_dh(
        mark,
        154.5 * S,
        231.0 * S,
        84.0 * S,
        128.0 * S,
    )
    .ok()?;
    let family = if rtl {
        "\"IBM Plex Sans Arabic\", \"IBM Plex Sans\", sans-serif"
    } else {
        "\"IBM Plex Sans\", sans-serif"
    };
    // Not in web-sys: the direction Arabic lines are drawn in.
    let _ = js_sys::Reflect::set(
        &ctx,
        &"direction".into(),
        &if rtl { "rtl" } else { "ltr" }.into(),
    );
    ctx.set_text_align("start");
    ctx.set_text_baseline("alphabetic");
    let from = x(24.0);
    let width = W - 48.0 * S;
    let write = |text: &str, size: f64, line: f64, weight: u32, ink: &str, y: f64| {
        ctx.set_font(&format!("{weight} {}px {family}", size * S));
        ctx.set_fill_style_str(&colour(ink));
        let mut at = y;
        for l in lines(&ctx, text, width) {
            let _ = ctx.fill_text(&l, from, at * S);
            at += line;
        }
        at
    };
    let after = write(&card.thanks, 44.0, 52.0, 500, "--ink", 536.0);
    write(&card.line, 18.0, 26.0, 400, "--copy", after - 10.0);
    write(&card.year, 14.0, 20.0, 500, "--copy", 668.0);
    Some(canvas)
}

/// The picture as a PNG; none when this device couldn't draw it.
pub async fn picture(card: Card, night: bool) -> Option<web_sys::Blob> {
    let mark = HtmlImageElement::new().ok()?;
    mark.set_src(if night {
        "logo/mark/wameedh-mark-ondark-1024.png"
    } else {
        "logo/mark/wameedh-mark-onlight-1024.png"
    });
    wasm_bindgen_futures::JsFuture::from(mark.decode())
        .await
        .ok()?;
    let canvas = drawn(&card, &mark)?;
    let made = js_sys::Promise::new(&mut |resolve, _| {
        let done = wasm_bindgen::closure::Closure::once_into_js(move |b: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &b);
        });
        let _ = canvas.to_blob_with_type(done.unchecked_ref(), "image/png");
    });
    wasm_bindgen_futures::JsFuture::from(made)
        .await
        .ok()?
        .dyn_into()
        .ok()
}
