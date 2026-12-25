//! The device's camera: asking for it, letting it go, and reading a QR in what it shows.
//! The QR is read here, the same way on every platform: only some browsers do it themselves.

use leptos::prelude::window;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, HtmlVideoElement, MediaStream, MediaStreamTrack};

/// The longest side a QR is looked for in: a phone's screen fills most of the frame.
const LOOKED_AT: f64 = 640.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camera {
    Opening,
    On,
    /// Not allowed for this app.
    Blocked,
    /// None there, or another app has it (Q-503).
    Missing,
}

pub fn stop(stream: &MediaStream) {
    for track in stream.get_tracks() {
        if let Ok(t) = track.dyn_into::<MediaStreamTrack>() {
            t.stop();
        }
    }
}

/// The camera behind the phone, about `wide` by `high`; Err says why not.
pub async fn stream(wide: u32, high: u32) -> Result<MediaStream, Camera> {
    let devices = window()
        .navigator()
        .media_devices()
        .map_err(|_| Camera::Missing)?;
    let of = |pairs: &[(&str, JsValue)]| {
        let o = js_sys::Object::new();
        for (k, v) in pairs {
            let _ = js_sys::Reflect::set(&o, &JsValue::from_str(k), v);
        }
        o
    };
    let video = of(&[
        ("facingMode", "environment".into()),
        ("width", of(&[("ideal", wide.into())]).into()),
        ("height", of(&[("ideal", high.into())]).into()),
    ]);
    let wants = web_sys::MediaStreamConstraints::new();
    wants.set_video(&video);
    let asked = devices
        .get_user_media_with_constraints(&wants)
        .map_err(|_| Camera::Missing)?;
    match JsFuture::from(asked).await {
        Ok(s) => s.dyn_into().map_err(|_| Camera::Missing),
        Err(e) => {
            let name = js_sys::Reflect::get(&e, &"name".into())
                .ok()
                .and_then(|n| n.as_string());
            Err(match name.as_deref() {
                Some("NotAllowedError" | "SecurityError") => Camera::Blocked,
                _ => Camera::Missing,
            })
        }
    }
}

/// What the first QR in a grey picture says.
fn qr_in(wide: usize, high: usize, grey: impl FnMut(usize, usize) -> u8) -> Option<String> {
    rqrr::PreparedImage::prepare_from_greyscale(wide, high, grey)
        .detect_grids()
        .iter()
        .find_map(|g| g.decode().ok().map(|(_, says)| says))
}

/// What the QR in front of the camera says now. `canvas` is kept between two looks.
pub fn read_qr(video: &HtmlVideoElement, canvas: &HtmlCanvasElement) -> Option<String> {
    let (w, h) = (
        f64::from(video.video_width()),
        f64::from(video.video_height()),
    );
    if w == 0.0 || h == 0.0 {
        return None;
    }
    let small = (LOOKED_AT / w.max(h)).min(1.0);
    let (w, h) = ((w * small).round(), (h * small).round());
    canvas.set_width(w as u32);
    canvas.set_height(h as u32);
    let ctx: web_sys::CanvasRenderingContext2d = canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.draw_image_with_html_video_element_and_dw_and_dh(video, 0.0, 0.0, w, h)
        .ok()?;
    let rgba = ctx.get_image_data(0.0, 0.0, w, h).ok()?.data();
    let wide = w as usize;
    qr_in(wide, h as usize, |x, y| {
        let at = (y * wide + x) * 4;
        let part = |i: usize| u32::from(rgba.get(at + i).copied().unwrap_or(255));
        ((part(0) * 77 + part(1) * 151 + part(2) * 28) >> 8) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::qr_in;

    #[test]
    fn a_member_qr_is_read() {
        let says = "W-0142.00112233445566778899aabbccddeeff";
        let code = qrcode::QrCode::new(says).expect("a code");
        let (side, dark) = (code.width(), code.to_colors());
        // Four pixels a module, in the four white modules a QR has around it.
        let (px, edge) = (4, 4);
        let all = (side + 2 * edge) * px;
        let read = qr_in(all, all, |x, y| {
            let (x, y) = (x / px, y / px);
            let inside = |v: usize| (edge..edge + side).contains(&v);
            let on =
                inside(x) && inside(y) && dark[(y - edge) * side + x - edge] == qrcode::Color::Dark;
            if on { 20 } else { 235 }
        });
        assert_eq!(read.as_deref(), Some(says));
        assert_eq!(qr_in(all, all, |_, _| 200), None);
    }
}
