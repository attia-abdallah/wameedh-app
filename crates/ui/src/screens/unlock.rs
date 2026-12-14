//! P0.42 Unlock an answer (PC 35:5410, phone 456:16658): from a person's page, an admin
//! lets one locked answer be changed once. A dialog on PC, a sheet on a phone: the
//! question in quotes, who can change it and that it locks again, the reason (kept in the
//! audit log), Cancel and Unlock. Unlocking keeps the dialog with Unlock busy
//! (134:23965); a failure shows inside it, the reason kept (134:24209). Done closes it
//! and the page says so under the name (134:24086).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Clone, Debug, PartialEq)]
pub enum UnlockState {
    Idle,
    Unlocking,
    Failed(String),
}

/// The person's first name, as the dialog says it ("Amina can change it once").
pub fn first_name(full: &str) -> String {
    full.split_whitespace().next().unwrap_or(full).to_string()
}

#[component]
pub fn UnlockSheet(
    open: RwSignal<bool>,
    /// The question, in the reader's language.
    #[prop(into)]
    question: Signal<String>,
    #[prop(into)] first: Signal<String>,
    state: RwSignal<UnlockState>,
    /// Unlock, with the reason.
    on_unlock: Callback<String>,
    /// The debug page fills Figma's reason.
    #[prop(optional, into)]
    reason_start: String,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let reason = RwSignal::new(reason_start);
    // A new unlock starts with an empty reason.
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if now && was == Some(false) {
            reason.set(String::new());
            state.set(UnlockState::Idle);
        }
        now
    });
    let body = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set("question", question.get());
        a.set("name", first.get());
        t(ui.lang.get(), "unlock-body", Some(&a))
    });
    let busy = Signal::derive(move || state.get() == UnlockState::Unlocking);
    let unlock = Callback::new(move |_| {
        let r = reason.get_untracked();
        if !r.trim().is_empty() && !busy.get_untracked() {
            on_unlock.run(r.trim().to_string());
        }
    });
    let failed = move || match state.get() {
        UnlockState::Failed(code) => {
            let mut a = FluentArgs::new();
            a.set("code", code);
            Some(view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "unlock-failed", Some(&a))}</span>
                </p>
            })
        }
        _ => None,
    };
    view! {
        <Sheet open=open title=tr("unlock-title") form=true confirm_dialog=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("unlock-do") busy=busy busy_label=tr("unlock-doing")
                    disabled=Signal::derive(move || reason.get().trim().is_empty()) on_click=unlock />
            }.into_any())>
            <div class="unlock">
                {failed}
                <p class="t-body unlock-body">{body}</p>
                <TextField label=tr("unlock-reason") value=reason autocomplete="off" />
            </div>
        </Sheet>
    }
}

/// The page's line after unlocking: "Unlocked. Amina can change this answer once; it
/// locks again when she saves".
#[component]
pub fn UnlockedNotice(
    #[prop(into)] first: Signal<String>,
    #[prop(into)] gender: Signal<Option<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let text = move || {
        let mut a = FluentArgs::new();
        a.set("name", first.get());
        a.set("gender", gender.get().unwrap_or_else(|| "other".into()));
        t(ui.lang.get(), "unlock-done", Some(&a))
    };
    view! {
        <p class="form-message form-message-success t-label-regular unlock-done" role="status">
            <IconView icon=Icon::Check size=18 />
            <span>{text}</span>
        </p>
    }
}

/// Debug page: `#unlock-{full,unlocking,error,done}`, Figma's Amina Belkacem and "What did
/// you know about Wameedh?".
#[cfg(debug_assertions)]
#[component]
pub fn UnlockPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let ui = expect_context::<Ui>();
    let done = state == "done";
    let open = RwSignal::new(!done);
    let sheet_state = RwSignal::new(match state.as_str() {
        "unlocking" => UnlockState::Unlocking,
        "error" => UnlockState::Failed("D-500".into()),
        _ => UnlockState::Idle,
    });
    let question = Signal::derive(move || {
        match ui.lang.get() {
            wameedh_core::Lang::Ar => "ماذا كنت تعرف عن وميض؟",
            wameedh_core::Lang::Fr => "Que savais-tu de Wameedh ?",
            _ => "What did you know about Wameedh?",
        }
        .to_string()
    });
    let screen = move |phone: bool| {
        view! {
            <div class="person" class:person-phone=phone>
                <header class="person-head">
                    <div class="person-name"><h1 class="t-large-title">"Amina Belkacem"</h1></div>
                </header>
                {done.then(|| view! { <UnlockedNotice first="Amina".to_string() gender=Some("female".to_string()) /> })}
                <UnlockSheet open=open question=question first="Amina".to_string() state=sheet_state
                    on_unlock=Callback::new(|_| ()) reason_start="She wrote it in the wrong field by mistake." />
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
