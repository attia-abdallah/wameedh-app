//! A window that asks before it closes, once something in it was changed. A click outside it,
//! Esc, Cancel, pulling it down and the phone's Back all do the same thing: `close`.
//!
//! Give `close()` to the window's `Sheet` (`on_close`) and to its Cancel button, and put a
//! `LeaveQuestion` after the `Sheet`, never inside it.

use std::cell::{Cell, RefCell};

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
        me.on_back(false);
        me
    }

    /// A page's, made where the page is drawn. While another section shows, Back isn't the
    /// page's to answer, and what was written waits for it.
    pub fn page(open: RwSignal<bool>, changed: Signal<bool>, busy: Signal<bool>) -> Self {
        let me = Self {
            open,
            asking: RwSignal::new(false),
            changed,
            busy,
        };
        me.on_back(true);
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
    fn on_back(self, page: bool) {
        hear_back();
        let me = NEXT.with(|n| n.replace(n.get() + 1));
        Effect::new(move |_| {
            if self.open.get() {
                if !WINDOWS.with_borrow(|w| w.iter().any(|(id, _)| *id == me)) {
                    step();
                    WINDOWS.with_borrow_mut(|w| w.push((me, self)));
                }
            } else {
                self.asking.set(false);
                step_back(me);
            }
        });
        on_cleanup(move || {
            if page && self.open.try_get_untracked() == Some(true) {
                WINDOWS.with_borrow_mut(|w| w.retain(|(id, _)| *id != me));
            } else {
                step_back(me);
            }
        });
    }
}

const STEP: &str = "wameedh.window";

thread_local! {
    static NEXT: Cell<u32> = const { Cell::new(0) };
    /// The windows open now, the one on top last.
    static WINDOWS: RefCell<Vec<(u32, Leaving)>> = const { RefCell::new(vec![]) };
    static HEARING: Cell<bool> = const { Cell::new(false) };
    /// Going back over our own step says so too; nobody else should hear it.
    static QUIET: Cell<bool> = const { Cell::new(false) };
}

fn history() -> Option<web_sys::History> {
    web_sys::window().and_then(|w| w.history().ok())
}

fn step() {
    if let Some(h) = history() {
        let _ = h.push_state_with_url(&JsValue::from_str(STEP), "", None);
    }
}

/// The window closed by itself, not by Back: its step goes too.
fn step_back(me: u32) {
    let had = WINDOWS.with_borrow_mut(|w| {
        let n = w.len();
        w.retain(|(id, _)| *id != me);
        w.len() != n
    });
    if had
        && let Some(h) = history()
        && h.state()
            .is_ok_and(|s| s.as_string().as_deref() == Some(STEP))
    {
        QUIET.set(true);
        let _ = h.back();
    }
}

/// Listens to Back for every window. The page's own listener comes after it, or it would
/// leave the page first: listeners are called in the order they were added.
pub fn hear_back() {
    if HEARING.replace(true) {
        return;
    }
    let heard = Closure::<dyn Fn(web_sys::Event)>::new(move |ev: web_sys::Event| {
        if QUIET.take() {
            ev.stop_immediate_propagation();
            return;
        }
        let Some((id, top)) = WINDOWS.with_borrow(|w| w.last().copied()) else {
            return;
        };
        ev.stop_immediate_propagation();
        if top.closes() {
            WINDOWS.with_borrow_mut(|w| w.retain(|(i, _)| *i != id));
        } else {
            step();
        }
    });
    if let Some(w) = web_sys::window() {
        let _ = w.add_event_listener_with_callback("popstate", heard.as_ref().unchecked_ref());
    }
    heard.forget();
}

/// "Leave without exporting?", over the window. Outside it, Esc and Back keep choosing.
#[component]
pub fn LeaveQuestion(
    leaving: Leaving,
    #[prop(into)] title: Signal<String>,
    #[prop(into)] stay: Signal<String>,
    /// What would be lost. A page's question (P3.04): staying comes first, leaving in red.
    #[prop(optional, into)]
    lost: Option<Signal<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let leave = Signal::derive(move || t(ui.lang.get(), "leave-leave", None));
    let keep = Callback::new(move |_| leaving.asking.set(false));
    let go = Callback::new(move |_| {
        leaving.asking.set(false);
        leaving.open.set(false);
    });
    if let Some(lost) = lost {
        return view! {
            <Sheet open=leaving.asking title=title body=lost form=true confirm_dialog=true actions_start=true on_close=keep actions=Box::new(move || view! {
                <Button label=stay kind=ButtonKind::Quiet on_click=keep />
                <Button label=leave kind=ButtonKind::Destructive on_click=go />
            }.into_any())>
                ""
            </Sheet>
        }
        .into_any();
    }
    view! {
        <Sheet open=leaving.asking title=title form=true confirm_dialog=true on_close=keep actions=Box::new(move || view! {
            <Button label=leave kind=ButtonKind::Quiet on_click=go />
            <Button label=stay on_click=keep />
        }.into_any()) />
    }
    .into_any()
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
