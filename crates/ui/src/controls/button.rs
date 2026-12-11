//! Button (Figma 11:54). 48 high, control radius, label 14 Medium in sentence case.
//! Primary is the one accent on a screen. Pressed scales to 0.97 over 150 ms ease-out;
//! hover only where a pointer can hover (PC and web). Disabled at 40%, with the reason
//! said nearby by the screen. Loading keeps the width and says what is happening.

use leptos::prelude::*;

use super::Spinner;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonKind {
    #[default]
    Primary,
    Secondary,
    Quiet,
    Destructive,
}

impl ButtonKind {
    fn class(self) -> &'static str {
        match self {
            ButtonKind::Primary => "btn btn-primary",
            ButtonKind::Secondary => "btn btn-secondary",
            ButtonKind::Quiet => "btn btn-quiet",
            ButtonKind::Destructive => "btn btn-destructive",
        }
    }
}

#[component]
pub fn Button(
    #[prop(into)] label: Signal<String>,
    #[prop(optional)] kind: ButtonKind,
    /// While true the button shows the spinner and `busy_label` and ignores presses.
    #[prop(optional, into)]
    busy: Signal<bool>,
    /// What is happening while busy ("Sending the code"); the label if not given.
    #[prop(optional, into)]
    busy_label: Option<Signal<String>>,
    #[prop(optional, into)] disabled: Signal<bool>,
    #[prop(optional)] submit: bool,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let busy_text = move || busy_label.map(|l| l.get()).unwrap_or_else(|| label.get());
    // Keep the width: when it starts loading, the button stays at least as wide as
    // it was, so nothing around it moves. A button that starts out loading is sized
    // by its loading face, as in Figma.
    let el = NodeRef::<leptos::html::Button>::new();
    let min_width = RwSignal::new(None::<String>);
    Effect::new(move |was_busy: Option<bool>| {
        let now = busy.get();
        if now && was_busy == Some(false) {
            if let Some(b) = el.get_untracked() {
                min_width.set(Some(format!("{}px", b.offset_width())));
            }
        } else if !now {
            min_width.set(None);
        }
        now
    });
    view! {
        <button
            node_ref=el
            style:min-inline-size=move || min_width.get()
            class=kind.class()
            type=if submit { "submit" } else { "button" }
            disabled=move || disabled.get()
            aria-busy=move || busy.get().then_some("true")
            aria-disabled=move || busy.get().then_some("true")
            on:click=move |_| {
                if !busy.get_untracked() && let Some(cb) = on_click { cb.run(()) }
            }
        >
            <Show when=move || busy.get() fallback=move || view! { <span class="btn-face">{label}</span> }>
                <span class="btn-face">
                    <Spinner />
                    {busy_text}
                </span>
            </Show>
        </button>
    }
}
