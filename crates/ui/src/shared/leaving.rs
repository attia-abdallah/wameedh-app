//! A window that asks before it closes, once something in it was changed. A click outside it,
//! Esc, Cancel, pulling it down and the phone's Back all do the same thing: `close`.
//!
//! Give `close()` to the window's `Sheet` (`on_close`) and to its Cancel button, and put a
//! `LeaveQuestion` after the `Sheet`, never inside it.

use leptos::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet};
use crate::i18n::t;

#[derive(Clone, Copy)]
pub struct Leaving {
    open: RwSignal<bool>,
    asking: RwSignal<bool>,
    changed: Signal<bool>,
    busy: Signal<bool>,
}

/// What closing does now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Does {
    /// Nothing: the window is doing something.
    Stays,
    Asks,
    /// The question is open: back to the window as it was.
    Keeps,
    Closes,
}

fn does(busy: bool, asking: bool, changed: bool) -> Does {
    match (busy, asking, changed) {
        (true, ..) => Does::Stays,
        (_, true, _) => Does::Keeps,
        (_, _, true) => Does::Asks,
        _ => Does::Closes,
    }
}

impl Leaving {
    /// `changed`: something was changed since it opened. `busy`: it can't close now.
    pub fn new(open: RwSignal<bool>, changed: Signal<bool>, busy: Signal<bool>) -> Self {
        let me = Self {
            open,
            asking: RwSignal::new(false),
            changed,
            busy,
        };
        me.on_back();
        me
    }

    pub fn close(self) -> Callback<()> {
        Callback::new(move |_| {
            self.closes();
        })
    }

    /// Whether it closed.
    fn closes(self) -> bool {
        let what = does(
            self.busy.get_untracked(),
            self.asking.get_untracked(),
            self.changed.get_untracked(),
        );
        match what {
            Does::Stays => {}
            Does::Asks => self.asking.set(true),
            Does::Keeps => self.asking.set(false),
            Does::Closes => self.open.set(false),
        }
        what == Does::Closes
    }

    /// Back closes the window and stays on the page: an open window is a step of its own in
    /// the history, taken away again when it closes another way.
    fn on_back(self) {
        const STEP: &str = "wameedh.window";
        let history = || web_sys::window().and_then(|w| w.history().ok());
        let push = move || {
            if let Some(h) = history() {
                let _ = h.push_state_with_url(&JsValue::from_str(STEP), "", None);
            }
        };
        let ours = move || {
            history()
                .and_then(|h| h.state().ok())
                .is_some_and(|s| s.as_string().as_deref() == Some(STEP))
        };
        let stepped = StoredValue::new(false);
        // Going back over our own step says so too; nobody else should hear it.
        let quiet = StoredValue::new(false);
        let release = move || {
            if stepped.try_get_value() == Some(true) {
                stepped.set_value(false);
                if ours() {
                    quiet.set_value(true);
                    if let Some(h) = history() {
                        let _ = h.back();
                    }
                }
            }
        };
        Effect::new(move |_| {
            if !self.open.get() {
                self.asking.set(false);
                release();
            } else if !stepped.get_value() {
                push();
                stepped.set_value(true);
            }
        });
        let heard = Closure::<dyn Fn(web_sys::Event)>::new(move |ev: web_sys::Event| {
            if quiet.try_get_value() == Some(true) {
                quiet.set_value(false);
                ev.stop_immediate_propagation();
            } else if stepped.try_get_value() == Some(true) {
                ev.stop_immediate_propagation();
                stepped.set_value(false);
                if !self.closes() {
                    push();
                    stepped.set_value(true);
                }
            }
        });
        let hear: js_sys::Function = heard.as_ref().unchecked_ref::<js_sys::Function>().clone();
        // Before the page's own listener, which would leave the page.
        if let Some(w) = web_sys::window() {
            let _ = w.add_event_listener_with_callback_and_bool("popstate", &hear, true);
        }
        let heard = StoredValue::new_local((heard, hear));
        on_cleanup(move || {
            let _ = heard.try_with_value(|(_, hear)| {
                web_sys::window().map(|w| {
                    w.remove_event_listener_with_callback_and_bool("popstate", hear, true)
                })
            });
        });
    }
}

/// "Leave without exporting?", over the window. Outside it, Esc and Back keep choosing.
#[component]
pub fn LeaveQuestion(
    leaving: Leaving,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] stay: Signal<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let leave = Signal::derive(move || t(ui.lang.get(), "leave-leave", None));
    let keep = Callback::new(move |_| leaving.asking.set(false));
    let go = Callback::new(move |_| {
        leaving.asking.set(false);
        leaving.open.set(false);
    });
    view! {
        <Sheet open=leaving.asking title=title form=true confirm_dialog=true actions=Box::new(move || view! {
            <Button label=leave kind=ButtonKind::Quiet on_click=go />
            <Button label=stay on_click=keep />
        }.into_any()) />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_asks_only_when_something_was_changed() {
        assert_eq!(does(false, false, false), Does::Closes);
        assert_eq!(does(false, false, true), Does::Asks);
        assert_eq!(does(false, true, true), Does::Keeps);
        assert_eq!(does(true, false, false), Does::Stays);
        assert_eq!(does(true, false, true), Does::Stays);
    }
}
