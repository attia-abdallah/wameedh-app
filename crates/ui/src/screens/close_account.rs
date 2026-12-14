//! P0.31b Close the account (PC 415:93345 to 415:94078, phone 415:94326): from the
//! person's page the app admin closes an account (R138). It can't sign in anymore, every
//! session ends, the history stays, the other account with the same student ID isn't
//! touched, and it can be opened again. A 480 dialog on PC, a sheet on a phone with the
//! buttons stacked full width.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CloseState {
    Confirm,
    Closing,
    Failed(String),
    /// Closed on (YYYY-MM-DD), by whom, why.
    Closed {
        on: String,
        by: Option<String>,
        reason: Option<String>,
    },
}

fn first_name(full: &str) -> String {
    full.split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

#[component]
pub fn CloseAccountSheet(
    open: RwSignal<bool>,
    #[prop(into)] name: Signal<String>,
    #[prop(into)] username: Signal<Option<String>>,
    /// The other account holding the same student ID, by username.
    #[prop(into)]
    other: Signal<Option<String>>,
    state: RwSignal<CloseState>,
    on_close: Callback<String>,
    on_reopen: Callback<()>,
    #[prop(optional)] start_reason: Option<String>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let reason = RwSignal::new(start_reason.unwrap_or_default());
    let who = move || match username.get() {
        Some(u) => format!("@{u}"),
        None => name.get(),
    };
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("who", who());
        let key = if matches!(state.get(), CloseState::Closed { .. }) {
            "close-closed-title"
        } else {
            "close-title"
        };
        t(ui.lang.get(), key, Some(&a))
    });
    let body = move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("first", first_name(&name.get()));
        match state.get() {
            CloseState::Closing => t(lang, "close-closing", Some(&a)),
            CloseState::Closed { on, by, reason } => {
                a.set(
                    "on",
                    Day::parse(&on)
                        .map(|d| d.format_with_weekday(lang))
                        .unwrap_or(on),
                );
                let mut text = match by {
                    Some(by) => {
                        a.set("by", by);
                        t(lang, "close-closed-by", Some(&a))
                    }
                    None => t(lang, "close-closed-on", Some(&a)),
                };
                if let Some(r) = reason {
                    let mut b = FluentArgs::new();
                    b.set("reason", r);
                    text.push(' ');
                    text.push_str(&t(lang, "close-closed-reason", Some(&b)));
                }
                text.push(' ');
                text.push_str(&t(lang, "close-in-log", None));
                text
            }
            _ => match other.get() {
                Some(o) => {
                    a.set("other", format!("@{o}"));
                    t(lang, "close-body-other", Some(&a))
                }
                None => t(lang, "close-body", Some(&a)),
            },
        }
    };
    let close = Callback::new(move |_| on_close.run(reason.get_untracked().trim().to_string()));
    let content = move || match state.get() {
        CloseState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular close-banner" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "close-failed", Some(&a))}</span>
                </p>
            }
            .into_any()
        }
        CloseState::Confirm => view! {
            <p class="t-body">{body}</p>
            <TextField label=tr("close-reason") value=reason autocomplete="off" />
        }
        .into_any(),
        _ => view! { <p class="t-body">{body}</p> }.into_any(),
    };
    let actions = move || {
        match state.get() {
        CloseState::Confirm => view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
            <Button label=tr("close-do") kind=ButtonKind::Destructive on_click=close />
        }
        .into_any(),
        CloseState::Closing => view! {
            <Button label=tr("close-do") kind=ButtonKind::Destructive busy=true on_click=Callback::new(|_| ()) />
        }
        .into_any(),
        CloseState::Failed(_) => view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
            <Button label=tr("close-try-again") kind=ButtonKind::Destructive on_click=close />
        }
        .into_any(),
        CloseState::Closed { .. } => view! {
            <Button label=tr("close-reopen") kind=ButtonKind::Quiet on_click=Callback::new(move |_| on_reopen.run(())) />
            <Button label=tr("close-done") kind=ButtonKind::Secondary on_click=Callback::new(move |_| open.set(false)) />
        }
        .into_any(),
    }
    };
    view! {
        <Sheet open=open title=title form=true confirm_dialog=true
            actions=Box::new(move || view! { <div class="close-actions">{actions}</div> }.into_any())>
            <div class="close-account">{content}</div>
        </Sheet>
    }
}

/// Debug page: `#close-{full,closing,closed,error}`, Figma's Rayan Boudiaf (@rayan2005),
/// whose other account is @rayan.b.
#[cfg(debug_assertions)]
#[component]
pub fn CloseAccountPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let sheet_state = RwSignal::new(match state.as_str() {
        "closing" => CloseState::Closing,
        "error" => CloseState::Failed("D-503".into()),
        "closed" => CloseState::Closed {
            on: "2026-12-09".into(),
            by: Some("Abdallah Attia".into()),
            reason: Some("second account, same student ID.".into()),
        },
        _ => CloseState::Confirm,
    });
    let screen = move |phone: bool| {
        view! {
            <div class="person" class:person-phone=phone>
                <header class="person-head">
                    <div class="person-name"><h1 class="t-large-title">"Rayan Boudiaf"</h1></div>
                </header>
                <CloseAccountSheet open=RwSignal::new(true) name="Rayan Boudiaf".to_string()
                    username=Some("rayan2005".to_string()) other=Some("rayan.b".to_string())
                    state=sheet_state on_close=Callback::new(|_| ()) on_reopen=Callback::new(|_| ())
                    start_reason="Second account, same student ID".to_string() />
            </div>
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || screen(true)>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
