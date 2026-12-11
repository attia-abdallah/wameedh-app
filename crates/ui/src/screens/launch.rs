//! P0.01 Launch (Figma 26:203 0 ms, 26:223 400 ms, 26:244 end, 26:264 reduce motion,
//! 26:285 PC). The one time at launch the bulb lights up (identity guide, "The flash";
//! R150, abdallah 11 Dec). The mark starts almost dark, the same frame that shows while
//! the app loads; the spark swells on the via of the centre trace and the light spreads
//! through the glass (1 s). Then the bulb rises and settles to three quarters while the
//! bilingual name arrives under it, as drawn in the lockup file. About 1.5 s; a tap
//! skips it. With Reduce Motion the end state shows at once. Then `on_done` moves on.
//!
//! The mark is the master file `identity/logo/mark`, drawn twice through a mask (dim
//! underneath, lit on top) so only its colour changes; the name is the name part of
//! `lockup-bilingual`, never retyped. The flash keyframes come from the identity tokens
//! (`.flash .mark-base`, `.mark-lit`, `.spark`); the rise and the name are in screens.css.

use leptos::prelude::*;
use std::time::Duration;

/// The light (1000 ms), the rise from 940 ms, the name from 1120 ms for 400 ms.
const LAUNCH_MS: u64 = 1520;
/// With Reduce Motion: how long the end state stays before moving on.
const STILL_MS: u64 = 700;

#[component]
pub fn Launch(on_done: Callback<()>) -> impl IntoView {
    let done = StoredValue::new(false);
    let finish = move || {
        if !done.get_value() {
            done.set_value(true);
            on_done.run(());
        }
    };
    let still = window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches());
    let ms = if still { STILL_MS } else { LAUNCH_MS };
    set_timeout(finish, Duration::from_millis(ms));
    view! {
        <div class="launch flash" role="img" aria-label="Wameedh" on:pointerdown=move |_| finish()>
            <div class="launch-stage" aria-hidden="true">
                <div class="launch-mark">
                    <span class="mark-base"></span>
                    <span class="mark-lit"></span>
                    <span class="spark"></span>
                </div>
                <span class="launch-name"></span>
            </div>
        </div>
    }
}
