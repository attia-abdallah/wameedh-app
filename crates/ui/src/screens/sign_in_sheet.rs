//! P0.15 Sign-in-needed sheet (Figma 30:3068 phone, 453:278048 PC; in Frostlight,
//! Arabic and French). Browsing needs no account (vision 4, Apple 5.1.1); an action
//! that needs one (Apply first, P1) opens this sheet over the screen the person is on.
//! Its title names the action ("Log in to apply"); Log in or Create an account, and once
//! signed in the person is back on the same screen to finish what they started.
//! Phone: the bottom sheet; PC: the same sheet as a 520 panel in the middle.

use leptos::prelude::*;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet};
use crate::i18n::t;

/// The actions that ask for an account, each with its own title.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NeedsAccount {
    Apply,
}

impl NeedsAccount {
    fn title_key(self) -> &'static str {
        match self {
            NeedsAccount::Apply => "signin-apply",
        }
    }
}

#[component]
pub fn SignInSheet(
    open: RwSignal<bool>,
    #[prop(into)] action: Signal<NeedsAccount>,
    on_log_in: Callback<()>,
    on_create: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let title = Signal::derive(move || t(ui.lang.get(), action.get().title_key(), None));
    view! {
        <Sheet open=open title=title body=tr("signup-note")
            actions=Box::new(move || view! {
                <Button label=tr("login-title")
                    on_click=Callback::new(move |_| { open.set(false); on_log_in.run(()) }) />
                <Button kind=ButtonKind::Secondary label=tr("signup-title")
                    on_click=Callback::new(move |_| { open.set(false); on_create.run(()) }) />
            }.into_any()) />
    }
}
