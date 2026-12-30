//! P4.05 Reveal (Figma 108:2640, 108:2655; PC 114:8821): the first time someone opens a
//! certificate of theirs the bulb lights up, once, then the certificate. After that it lives
//! in My certificates (P4.06).

use leptos::prelude::*;
use std::time::Duration;

/// The light alone (identity guide, "The flash"), and a breath before the certificate.
const FLASH_MS: u64 = 1120;
/// With Reduce Motion: how long the lit mark stays.
const STILL_MS: u64 = 700;

#[component]
pub fn Flash(on_done: Callback<()>) -> impl IntoView {
    let done = StoredValue::new(false);
    let finish = move || {
        if done.try_get_value() == Some(false) {
            done.set_value(true);
            on_done.run(());
        }
    };
    let still = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let ms = if still { STILL_MS } else { FLASH_MS };
    set_timeout(finish, Duration::from_millis(ms));
    // A press skips it, as at launch.
    view! {
        <div class="reveal-flash flash" aria-hidden="true" on:pointerdown=move |_| finish()>
            <div class="reveal-mark">
                <span class="mark-base"></span>
                <span class="mark-lit"></span>
                <span class="spark"></span>
            </div>
        </div>
    }
}
