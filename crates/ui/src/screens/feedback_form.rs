//! The feedback form before a certificate's first look (P4.05: 316:192590, 316:192627,
//! 642:1393, PC 316:192741): Send or Skip, and the certificate opens either way.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::workshops::FormQuestion;

use super::apply_form::{Answers, ApplyQuestions};
use crate::app::Ui;
use crate::controls::{Button, ButtonKind};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::applications::message;

/// "Embedded Systems. Two questions from the organisers first, or skip them."
pub fn intro(lang: Lang, about: &str, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("name", format!("\u{2068}{about}\u{2069}"));
    a.set("n", n);
    t(lang, "ff-intro", Some(&a))
}

/// What is under way in it.
#[derive(Clone, Copy)]
pub struct FeedbackLook {
    pub answers: Answers,
    pub sending: RwSignal<bool>,
    /// The code of answers that didn't go.
    pub unsent: RwSignal<Option<String>>,
}

impl FeedbackLook {
    pub fn new(answers: Answers) -> Self {
        Self {
            answers,
            sending: RwSignal::new(false),
            unsent: RwSignal::new(None),
        }
    }

    pub fn clear(&self) {
        self.answers.clear();
        self.sending.set(false);
        self.unsent.set(None);
    }
}

#[component]
pub fn FeedbackForm(
    about: String,
    questions: Vec<FormQuestion>,
    look: FeedbackLook,
    on_send: Callback<()>,
    on_skip: Callback<()>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let n = questions.len();
    let questions = StoredValue::new(questions);
    let uploading = move || look.answers.uploading.get() > 0;
    let send = Callback::new(move |()| {
        let missing = questions.with_value(|q| look.answers.unanswered(q));
        let none = missing.is_empty();
        look.answers.missing.set(missing);
        if none && !look.sending.get_untracked() {
            on_send.run(());
        }
    });
    let buttons = view! {
        <Button label=tr("ff-skip") kind=ButtonKind::Quiet disabled=look.sending on_click=on_skip />
        <Button label=tr("ff-send") busy=look.sending disabled=Signal::derive(uploading) on_click=send />
    };
    view! {
        <div class="ct mc ff" class:ct-phone=phone class:pc-main=!phone>
            <div class="ct-page">
                <h1 class="t-large-title">{tr("ff-title")}</h1>
                <p class="t-body ff-intro">{move || intro(ui.lang.get(), &about, n)}</p>
                {move || look.unsent.get().map(|code| {
                    let mut a = FluentArgs::new();
                    a.set("code", code);
                    message("form-message-error", Icon::Alert, t(ui.lang.get(), "ff-unsent", Some(&a)))
                })}
                {move || {
                    // Cleared for another certificate: the fields are drawn again, empty.
                    look.answers.round.track();
                    view! { <ApplyQuestions questions=questions.get_value() answers=look.answers /> }
                }}
                <div class=if phone { "ct-form-bar ff-bar" } else { "apl-actions ff-actions" }>{buttons}</div>
            </div>
        </div>
    }
}
