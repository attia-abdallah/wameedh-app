//! Scan with the camera (P7.08, 292:43505): a paper's pages, taken one by one with the
//! phone's camera. It covers whatever opened it, a sheet included. A page is what the frame
//! shows, sharp enough to read and far smaller than a photo.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlCanvasElement, HtmlVideoElement, MediaStream, MediaStreamTrack};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, StateBlock};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::contacts::whole;

/// A page's longest side: small print reads, and it stays well under the limit.
const LONGEST: f64 = 2400.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Camera {
    Opening,
    On,
    /// Not allowed for this app.
    Blocked,
    /// None there, or another app has it (Q-503).
    Missing,
}

fn stop(stream: &MediaStream) {
    for track in stream.get_tracks() {
        if let Ok(t) = track.dyn_into::<MediaStreamTrack>() {
            t.stop();
        }
    }
}

/// The camera behind the phone; Err says why not.
async fn stream() -> Result<MediaStream, Camera> {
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
        ("width", of(&[("ideal", 2560.into())]).into()),
        ("height", of(&[("ideal", 1920.into())]).into()),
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

/// The part of a `w` by `h` picture a `box_w` by `box_h` frame shows when it is filled:
/// where it starts, and how large it is.
fn inside(w: f64, h: f64, box_w: f64, box_h: f64) -> (f64, f64, f64, f64) {
    let scale = (box_w / w).max(box_h / h);
    let (sw, sh) = ((box_w / scale).min(w), (box_h / scale).min(h));
    ((w - sw) / 2.0, (h - sh) / 2.0, sw, sh)
}

/// What the frame shows now, as a picture file.
async fn page(video: &HtmlVideoElement, n: usize) -> Option<web_sys::File> {
    let (w, h) = (
        f64::from(video.video_width()),
        f64::from(video.video_height()),
    );
    let (bw, bh) = (
        f64::from(video.client_width()),
        f64::from(video.client_height()),
    );
    if w == 0.0 || h == 0.0 || bw == 0.0 || bh == 0.0 {
        return None;
    }
    let (x, y, sw, sh) = inside(w, h, bw, bh);
    let small = (LONGEST / sw.max(sh)).min(1.0);
    let canvas: HtmlCanvasElement = document().create_element("canvas").ok()?.dyn_into().ok()?;
    canvas.set_width((sw * small).round() as u32);
    canvas.set_height((sh * small).round() as u32);
    let ctx: web_sys::CanvasRenderingContext2d =
        canvas.get_context("2d").ok()??.dyn_into().ok()?;
    ctx.draw_image_with_html_video_element_and_sw_and_sh_and_dx_and_dy_and_dw_and_dh(
        video,
        x,
        y,
        sw,
        sh,
        0.0,
        0.0,
        f64::from(canvas.width()),
        f64::from(canvas.height()),
    )
    .ok()?;
    let made = js_sys::Promise::new(&mut |resolve, _| {
        let done = wasm_bindgen::closure::Closure::once_into_js(move |b: JsValue| {
            let _ = resolve.call1(&JsValue::NULL, &b);
        });
        let _ = canvas.to_blob_with_type_and_encoder_options(
            done.unchecked_ref(),
            "image/jpeg",
            &0.85.into(),
        );
    });
    let blob = JsFuture::from(made).await.ok()?;
    if blob.is_null() || blob.is_undefined() {
        return None;
    }
    let say = web_sys::FilePropertyBag::new();
    say.set_type("image/jpeg");
    web_sys::File::new_with_blob_sequence_and_options(
        &js_sys::Array::of1(&blob),
        &format!("page {n}.jpg"),
        &say,
    )
    .ok()
}

#[component]
pub fn PageCamera(
    open: RwSignal<bool>,
    /// The pages there are already.
    #[prop(into)]
    taken: Signal<usize>,
    on_page: Callback<web_sys::File>,
    /// Debug pages: what the camera says, without one.
    #[prop(optional_no_strip)]
    start: Option<Camera>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let counted = move |k: &'static str, n: usize| {
        let mut a = FluentArgs::new();
        a.set("n", n as u32);
        t(ui.lang.get(), k, Some(&a))
    };
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let video = NodeRef::<leptos::html::Video>::new();
    let camera = RwSignal::new(start.unwrap_or(Camera::Opening));
    let busy = RwSignal::new(false);
    let going = StoredValue::new_local(None::<MediaStream>);
    // Counts the openings: a camera that comes after it was closed is let go.
    let turn = StoredValue::new(0u32);
    let end = move || {
        turn.update_value(|n| *n += 1);
        if let Some(s) = going.try_update_value(Option::take).flatten() {
            stop(&s);
        }
    };
    let begin = move || {
        if start.is_some() {
            return;
        }
        end();
        let mine = turn.get_value();
        camera.set(Camera::Opening);
        leptos::task::spawn_local(async move {
            let got = stream().await;
            if turn.try_get_value() != Some(mine) {
                if let Ok(s) = got {
                    stop(&s);
                }
                return;
            }
            match got {
                Ok(s) => {
                    if let Some(v) = video.get_untracked() {
                        v.set_src_object(Some(&s));
                        let _ = v.play();
                    }
                    going.set_value(Some(s));
                    camera.set(Camera::On);
                }
                Err(why) => camera.set(why),
            }
        });
    };
    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        if open.get() {
            if !d.open() {
                let _ = d.show_modal();
            }
            begin();
        } else {
            end();
            if d.open() {
                d.close();
            }
        }
    });
    on_cleanup(end);

    let take = Callback::new(move |_| {
        if busy.get_untracked() {
            return;
        }
        let Some(v) = video.get_untracked() else {
            return;
        };
        busy.set(true);
        let n = taken.get_untracked() + 1;
        leptos::task::spawn_local(async move {
            if let Some(f) = page(&v, n).await {
                on_page.run(f);
            }
            busy.set(false);
        });
    });
    let failed = move || {
        let (title, body) = match camera.get() {
            Camera::Blocked => ("of-camera-blocked", "of-camera-blocked-body"),
            Camera::Missing => ("of-camera-none", "of-camera-none-body"),
            _ => return None,
        };
        let body = whole(&t(ui.lang.get(), body, None));
        Some(view! {
            <StateBlock icon=Icon::Workshop title=tr(title) body=body
                action=Box::new(move || view! {
                    <Button label=tr("of-camera-again") kind=ButtonKind::Secondary
                        on_click=Callback::new(move |_| begin()) />
                }.into_any()) />
        })
    };
    let works = move || matches!(camera.get(), Camera::On | Camera::Opening);
    view! {
        <dialog class="pc-camera" node_ref=dialog aria-label=tr("of-scan")
            on:cancel=move |ev: leptos::ev::Event| { ev.prevent_default(); open.set(false); }>
            <div class="auth-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=Callback::new(move |_| open.set(false)) />
            </div>
            {failed}
            // The video stays there, to have the camera again.
            <div class="pc-camera-body" hidden=move || !works()>
                <p class="t-body" role="status">{move || match camera.get() {
                    Camera::Opening => t(ui.lang.get(), "of-camera-opening", None),
                    _ => counted("of-camera-page", taken.get() + 1),
                }}</p>
                <video class="pc-camera-frame" node_ref=video autoplay playsinline prop:muted=true></video>
                <div class="pc-camera-actions">
                    <Show when=move || { taken.get() > 0 }>
                        <Button label=Signal::derive(move || counted("of-camera-done", taken.get()))
                            kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                    </Show>
                    <Button label=tr("of-camera-take") busy=busy
                        disabled=Signal::derive(move || camera.get() != Camera::On) on_click=take />
                </div>
            </div>
        </dialog>
    }
}

#[cfg(test)]
mod tests {
    use super::inside;

    #[test]
    fn a_page_is_what_the_frame_shows() {
        // A wide camera in a tall frame: its middle.
        assert_eq!(
            inside(1600.0, 1200.0, 300.0, 400.0),
            (350.0, 0.0, 900.0, 1200.0)
        );
        // The same shape: all of it.
        assert_eq!(
            inside(900.0, 1200.0, 300.0, 400.0),
            (0.0, 0.0, 900.0, 1200.0)
        );
        // Taller than the frame: the ends are cut.
        assert_eq!(
            inside(1000.0, 3000.0, 300.0, 400.0),
            (0.0, 833.3333333333334, 1000.0, 1333.3333333333333)
        );
    }
}
