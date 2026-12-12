//! P0.22 Session ended or suspended (Figma 32:4748 / 135:29387 suspended, 32:4773 /
//! 135:29438 session ended, 416:63765 / 416:63788 account closed). Calm, one button,
//! says who to write to. Suspended (R12): the president or the app admin paused
//! applying and wrote a message; "Understood" and it never shows again. Session
//! ended: the session was refused (a new password on another device logs every other
//! device out, P0.14). Account closed (R138): sign-in answered A-410. Phone: the
//! words in the middle of the screen; PC: a 480 panel in the middle of the window.

use leptos::prelude::*;
use wameedh_core::date::Day;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, SmallMark};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Clone, Debug, PartialEq)]
pub enum Standing {
    Suspended(wameedh_supa::profile::Suspension),
    SessionEnded,
    Closed {
        /// "@username", or the email without a username.
        who: Option<String>,
        closed_on: Option<String>,
        other: bool,
    },
}

#[component]
pub fn StandingScreen(
    standing: Standing,
    #[prop(into)] pc: Signal<bool>,
    /// Understood, Log in, or Sign in with another account.
    on_done: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = move || ui.lang.get();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let day = move |s: &str| Day::parse(s).map(|d| d.format(lang()));

    let s = standing.clone();
    let title = move || {
        let id = match s {
            Standing::Suspended(_) => "standing-suspended-title",
            Standing::SessionEnded => "standing-ended-title",
            Standing::Closed { .. } => "standing-closed-title",
        };
        t(lang(), id, None)
    };
    // The lines under the title; the last of them is the one PC writes in Ink.
    let s = standing.clone();
    let lines = move || -> Vec<(String, bool)> {
        let mut out = Vec::new();
        match &s {
            Standing::Suspended(x) => {
                let mut a = fluent_bundle::FluentArgs::new();
                if let Some(since) = day(&x.since) {
                    a.set("since", since);
                    let id = match x.until.as_deref().and_then(day) {
                        Some(until) => {
                            a.set("until", until);
                            "standing-since-until"
                        }
                        None => "standing-since",
                    };
                    out.push((t(lang(), id, Some(&a)), false));
                }
                let mut a = fluent_bundle::FluentArgs::new();
                a.set("name", x.from_name.clone());
                a.set("message", x.message.clone());
                let id = match x.from_title.as_deref().filter(|t| !t.is_empty()) {
                    Some(title) => {
                        a.set("title", title.to_string());
                        "standing-from"
                    }
                    None => "standing-from-untitled",
                };
                out.push((t(lang(), id, Some(&a)), true));
                out.push((t(lang(), "standing-questions", None), false));
            }
            Standing::SessionEnded => out.push((t(lang(), "standing-ended-body", None), false)),
            Standing::Closed {
                who,
                closed_on,
                other,
            } => {
                if let (Some(who), Some(on)) = (who, closed_on.as_deref().and_then(Day::parse)) {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("who", who.clone());
                    a.set("on", on.format_with_weekday(lang()));
                    out.push((t(lang(), "standing-closed-who", Some(&a)), false));
                }
                if *other {
                    out.push((t(lang(), "standing-closed-other", None), true));
                }
                out.push((t(lang(), "standing-questions", None), false));
            }
        }
        out
    };
    let button = match standing {
        Standing::Suspended(_) => tr("standing-understood"),
        Standing::SessionEnded => tr("standing-log-in"),
        Standing::Closed { .. } => tr("standing-closed-button"),
    };
    // One blue button per view: the phone's sits alone on the page as Secondary, the
    // PC panel's is the panel's one action (Figma).
    let kind = Signal::derive(move || {
        if pc.get() {
            ButtonKind::Primary
        } else {
            ButtonKind::Secondary
        }
    });

    view! {
        <div class="standing">
            <section class="standing-panel" role="alertdialog" aria-labelledby="standing-title">
                <span class="standing-lock"><IconView icon=Icon::Lock size=32 /></span>
                <span class="standing-mark"><SmallMark /></span>
                <h1 id="standing-title" class="standing-title" class:t-title=move || !pc.get() class:t-large-title=move || pc.get()>{title}</h1>
                {move || lines().into_iter().map(|(text, key)| view! {
                    <p class="standing-line t-body" class:standing-key=key>{text}</p>
                }).collect_view()}
                <div class="standing-action">
                    {move || view! { <Button label=button kind=kind.get() on_click=on_done /> }}
                </div>
            </section>
        </div>
    }
}
