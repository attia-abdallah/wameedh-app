//! Sheet (Figma 15:145): top radius 28, grabber, solid surface, padding 12/24/36,
//! over a scrim of the page colour at 60% (as on P1.04). It opens in 360 ms ease-out
//! and closes in 120 ms ease-out; swiping down from the sheet follows the finger and
//! closes it past a quarter of its height. Esc and the scrim close it too. Buttons
//! inside take the concentric radius 14 (`.sheet .btn`).
//!
//! Built on `<dialog>`, so focus stays inside while it is open and returns after.

use leptos::html;
use leptos::prelude::*;
use wasm_bindgen::JsCast;

const CLOSE_MS: u64 = 120;

/// Whether something between what the wheel is over and the sheet itself can scroll.
fn scrolls_inside(target: Option<web_sys::EventTarget>) -> bool {
    let mut at = target.and_then(|t| t.dyn_into::<web_sys::Element>().ok());
    while let Some(el) = at {
        if el.tag_name() == "DIALOG" {
            return false;
        }
        let may = window()
            .get_computed_style(&el)
            .ok()
            .flatten()
            .and_then(|s| s.get_property_value("overflow-y").ok())
            .is_some_and(|o| o == "auto" || o == "scroll");
        if may && el.scroll_height() > el.client_height() {
            return true;
        }
        at = el.parent_element();
    }
    false
}

#[component]
pub fn Sheet(
    open: RwSignal<bool>,
    #[prop(into)] title: Signal<String>,
    #[prop(optional, into)] body: Option<Signal<String>>,
    /// Buttons, stacked full width with 12 between them.
    #[prop(optional)]
    actions: Option<Children>,
    #[prop(optional)] children: Option<Children>,
    /// A small form (P0.19 Add Instagram, 241:112946): Raised, 12/20/32 in, 16 between
    /// the parts, Cancel and the action side by side at the end.
    #[prop(optional)]
    form: bool,
    /// The buttons start the row instead of ending it (P0.20 Log out, 131:15920).
    #[prop(optional)]
    actions_start: bool,
    /// On PC a confirm is a 480 dialog, not the 520 panel (P0.21 135:30087).
    #[prop(optional)]
    confirm_dialog: bool,
    /// On PC a form of its own (P0.31, P0.36, P1.11, P5.11): 520 wide, 32 in, radius 24,
    /// 128 below the top of the window.
    #[prop(optional)]
    wide: bool,
    /// A dialog taller than a confirm, centred in the window on PC (P0.44 724:159240).
    #[prop(optional)]
    tall: bool,
    /// What the title is made of when it isn't only words (P1.16's month and year to press).
    #[prop(optional)]
    title_view: Option<ViewFn>,
    /// Beside the title, at its end (P1.16's previous and next month).
    #[prop(optional)]
    title_end: Option<ViewFn>,
    /// What a click outside it, Esc and pulling it down do, for a window that asks first
    /// (`shared/leaving`). They close it when nothing is given.
    #[prop(optional)]
    on_close: Option<Callback<()>>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let closing = RwSignal::new(false);
    let pc = crate::screens::shell::use_pc();
    let close = move || match on_close {
        Some(f) => f.run(()),
        None => open.set(false),
    };
    let drag = RwSignal::new(None::<(f64, f64)>); // (start y, current offset)

    Effect::new(move |_| {
        let Some(d) = dialog.get() else { return };
        if open.get() {
            if !d.open() {
                closing.set(false);
                let _ = d.show_modal();
                let _ = d.focus();
            }
        } else if d.open() {
            closing.set(true);
            set_timeout(
                // The page behind may have been rebuilt meanwhile, and this sheet with it.
                move || {
                    // Opened again meanwhile: a window that asks stays.
                    if on_close.is_none() || !open.get_untracked() {
                        d.close();
                    }
                    let _ = closing.try_set(false);
                },
                std::time::Duration::from_millis(CLOSE_MS),
            );
        }
    });

    let offset = move || {
        drag.get()
            .map(|(_, dy)| format!("translateY({}px)", dy.max(0.0)))
    };

    view! {
        <dialog
            class="sheet"
            class:sheet-form=form
            class:sheet-actions-start=actions_start
            class:sheet-dialog=confirm_dialog
            class:sheet-tall=tall
            class:sheet-wide=wide
            tabindex="-1"
            class:sheet-closing=move || closing.get()
            class:sheet-dragging=move || drag.with(Option::is_some)
            node_ref=dialog
            aria-labelledby="sheet-title"
            style:transform=offset
            // Heard here first, since the browser may close every window in one Esc.
            on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                if on_close.is_some() && ev.key() == "Escape" {
                    ev.prevent_default();
                    ev.stop_propagation();
                    close();
                }
            }
            on:cancel=move |ev: leptos::ev::Event| {
                // It closes whatever is said here: `close` below hears it, once.
                if on_close.is_some() && !ev.cancelable() {
                    return;
                }
                ev.prevent_default();
                close();
            }
            // The browser may close it without asking, when Esc or Back comes twice.
            on:close=move |_| {
                if on_close.is_some()
                    && open.get_untracked()
                    && let Some(d) = dialog.get_untracked()
                {
                    let _ = d.show_modal();
                    close();
                }
            }
            // A click on the dialog itself (not its content) is a click on the scrim.
            on:click=move |ev| {
                if let Some(d) = dialog.get_untracked()
                    && ev.target().is_some_and(|t| t == ****d)
                {
                    close()
                }
            }
            // The page behind stays where it is.
            on:wheel=move |ev| if !scrolls_inside(ev.target()) { ev.prevent_default() }
            // Dragging down closes the sheet, except inside content that scrolls: there it
            // scrolls.
            on:pointerdown=move |ev: leptos::ev::PointerEvent| {
                let scrolls = ev
                    .target()
                    .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                    .and_then(|el| el.closest(".sheet-content").ok().flatten())
                    .is_some_and(|c| c.scroll_height() > c.client_height());
                // On PC it is a dialog: the mouse selects text and moves scrollbars.
                if !pc.get_untracked() && !scrolls {
                    drag.set(Some((ev.client_y() as f64, 0.0)))
                }
            }
            on:pointermove=move |ev| drag.update(|d| if let Some((y0, dy)) = d { *dy = ev.client_y() as f64 - *y0 })
            on:pointerup=move |_| {
                let moved = drag.get_untracked().map_or(0.0, |(_, dy)| dy);
                let height = dialog.get_untracked().map_or(1.0, |d| d.offset_height() as f64);
                drag.set(None);
                if moved > height / 4.0 { close() }
            }
            on:pointercancel=move |_| drag.set(None)
        >
            <div class="sheet-grabber" aria-hidden="true"></div>
            <div class="sheet-content">
                {
                let said = match title_view {
                    // Asked again when what it reads changes: from the date to the time.
                    Some(v) => view! { {move || v.run()} }.into_any(),
                    None => view! { {title} }.into_any(),
                };
                match title_end {
                    Some(end) => view! {
                        <div class="sheet-head">
                            <h2 id="sheet-title" class="t-title">{said}</h2>
                            {move || end.run()}
                        </div>
                    }
                    .into_any(),
                    None => view! { <h2 id="sheet-title" class="t-title">{said}</h2> }.into_any(),
                }}
                {body.map(|b| view! { <p class="t-body">{b}</p> })}
                {children.map(|c| c())}
            </div>
            {actions.map(|a| view! { <div class="sheet-actions">{a()}</div> })}
        </dialog>
    }
}
