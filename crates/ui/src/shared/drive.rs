//! A file on its way to the club's Drive. The server gives a one-time link, the app sends
//! the file there itself, then the server records it: this is the middle step, the same for
//! an application's file, a workshop's picture, a font, and pictures and videos.

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;

/// The file didn't get there (the connection, or it was stopped).
const STOPPED: &str = "F-500";
/// Drive refused it.
const REFUSED: &str = "F-502";

/// Sends the file and answers its id on Drive. `mime` when it must be said, `sent` hears how
/// many bytes are there, `started` gets the request, to stop it.
pub async fn send(
    url: &str,
    file: &web_sys::File,
    mime: Option<&str>,
    sent: impl Fn(f64) + 'static,
    started: impl FnOnce(&web_sys::XmlHttpRequest),
) -> Result<String, &'static str> {
    let xhr = web_sys::XmlHttpRequest::new().map_err(|_| STOPPED)?;
    xhr.open_with_async("PUT", url, true).map_err(|_| STOPPED)?;
    if let Some(m) = mime {
        let _ = xhr.set_request_header("Content-Type", m);
    }
    let on_progress =
        Closure::<dyn FnMut(web_sys::ProgressEvent)>::new(move |ev: web_sys::ProgressEvent| {
            sent(ev.loaded());
        });
    if let Ok(u) = xhr.upload() {
        u.set_onprogress(Some(on_progress.as_ref().unchecked_ref()));
    }
    let ended = js_sys::Promise::new(&mut |resolve, _| {
        xhr.set_onloadend(Some(&resolve));
    });
    xhr.send_with_opt_blob(Some(file)).map_err(|_| STOPPED)?;
    started(&xhr);
    let _ = wasm_bindgen_futures::JsFuture::from(ended).await;
    drop(on_progress);
    let status = xhr.status().unwrap_or(0);
    if !(200..300).contains(&status) {
        return Err(if status == 403 { REFUSED } else { STOPPED });
    }
    xhr.response_text()
        .ok()
        .flatten()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["id"].as_str().map(str::to_string))
        .ok_or(STOPPED)
}

/// The same with the file's own type, saying how far it is (0 to 100).
pub async fn send_percent(
    url: &str,
    file: &web_sys::File,
    progress: impl Fn(u8) + 'static,
) -> Result<String, &'static str> {
    let total = file.size();
    let mime = match file.type_() {
        m if m.is_empty() => "application/octet-stream".to_string(),
        m => m,
    };
    let sent = move |n| progress(percent(n, total));
    send(url, file, Some(&mime), sent, |_| {}).await
}

/// Opens a file the server lets this person open (its address, with its pass): in its own tab
/// what a browser shows, saved otherwise or where a new tab isn't allowed.
pub fn open_file(url: &str, mime: Option<&str>) {
    let shown = mime.is_some_and(|m| {
        m.starts_with("video/")
            || matches!(
                m,
                "application/pdf" | "image/jpeg" | "image/png" | "image/webp" | "image/gif"
            )
    });
    if !(shown && open_link(url)) {
        crate::screens::video::save_original(url);
    }
}

/// Opens an address outside the app. Whether it did: a browser may refuse a new tab.
pub fn open_link(url: &str) -> bool {
    crate::screens::video::in_browser(url)
        || leptos::prelude::window()
            .open_with_url_and_target_and_features(url, "_blank", "noopener")
            .is_ok()
}

/// How far `sent` bytes of `total` are, 0 to 100.
pub fn percent(sent: f64, total: f64) -> u8 {
    (sent / total.max(1.0) * 100.0).clamp(0.0, 100.0) as u8
}

#[cfg(test)]
mod tests {
    use super::percent;

    #[test]
    fn says_how_far_a_file_is() {
        assert_eq!(percent(0.0, 200.0), 0);
        assert_eq!(percent(50.0, 200.0), 25);
        assert_eq!(percent(300.0, 200.0), 100);
        assert_eq!(percent(0.0, 0.0), 0, "an empty file divides by nothing");
    }
}
