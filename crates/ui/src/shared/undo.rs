//! Undo: what the person did shows at once, and really happens when its 6 seconds are over.

use leptos::prelude::*;

/// How long an Undo stays (decision 12 Dec).
pub const UNDO_FOR: std::time::Duration = std::time::Duration::from_secs(6);

/// Runs `go` when the time to undo is over, unless it was undone (`still` says no by then).
/// The caller hides the thing and shows the note with its Undo; what Undo brings back is
/// the caller's too.
pub fn after_undo(still: impl FnOnce() -> bool + 'static, go: impl FnOnce() + 'static) {
    set_timeout(
        move || {
            if still() {
                go();
            }
        },
        UNDO_FOR,
    );
}
