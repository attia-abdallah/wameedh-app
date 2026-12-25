//! P2.02 Add someone (abdallah, 24 Dec): whoever decides on the applications adds a person to
//! them, and fills the form in for them or skips it. Files are the person's to send, so the
//! form here leaves them out.

use std::collections::HashMap;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::Value;
use wameedh_supa::people::FoundPerson;
use wameedh_supa::workshops::FormQuestion;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::apply_form::{Answers, ApplyQuestions};
use crate::screens::no_posts::Finder;
use crate::screens::tagging::PersonSearch;

#[derive(Clone, Copy)]
pub struct AddForm {
    pub open: RwSignal<bool>,
    pub finder: Finder,
    pub person: RwSignal<Option<FoundPerson>>,
    /// Filling the form in for them.
    pub filling: RwSignal<bool>,
    pub answers: Answers,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl AddForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            finder: Finder::new(),
            person: RwSignal::new(None),
            filling: RwSignal::new(false),
            answers: Answers::new(Callback::new(|_| ())),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }
    pub fn clear(&self) {
        self.open.set(false);
        self.start_over();
    }
    fn start_over(&self) {
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.finder.none.set(false);
        self.person.set(None);
        self.filling.set(false);
        self.answers.clear();
        self.busy.set(false);
        self.failed.set(None);
    }
    pub fn show(&self) {
        self.start_over();
        self.open.set(true);
    }
}

/// The person's id, and what was answered for them; none skips the form.
pub type Added = (String, Option<HashMap<String, Value>>);

#[component]
pub fn AddSheet(
    form: AddForm,
    questions: Signal<Vec<FormQuestion>>,
    on_add: Callback<Added>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |key: &'static str| Signal::derive(move || t(ui.lang.get(), key, None));
    let asked = Memo::new(move |_| {
        let mut q = questions.get();
        q.retain(|q| q.kind != "file" && q.kind != "picture");
        q
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        match form.person.get().filter(|_| form.filling.get()) {
            Some(p) => {
                let mut a = FluentArgs::new();
                a.set("name", p.name);
                t(lang, "apl-add-for", Some(&a))
            }
            None => t(lang, "apl-add", None),
        }
    });
    let add = move |filled: bool| {
        if form.busy.get_untracked() {
            return;
        }
        let Some(p) = form.person.get_untracked() else {
            return;
        };
        form.failed.set(None);
        if filled {
            let left = asked.with_untracked(|q| form.answers.unanswered(q));
            let none_left = left.is_empty();
            form.answers.missing.set(left);
            if !none_left {
                return;
            }
        }
        let answers = filled.then(|| form.answers.values.get_untracked());
        on_add.run((p.id, answers));
    };
    let failed = move || {
        let code = form.failed.get()?;
        let mut a = FluentArgs::new();
        let key = if code == "D-409" {
            "apl-add-already"
        } else {
            "apl-add-failed"
        };
        a.set(
            "name",
            form.person.get().map(|p| p.name).unwrap_or_default(),
        );
        a.set("code", code);
        Some(view! {
            <p class="form-message form-message-error t-label-regular" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), key, Some(&a))}</span>
            </p>
        })
    };
    let nobody = Signal::derive(move || form.person.with(Option::is_none));
    let has_form = move || asked.with(|q| !q.is_empty());
    view! {
        <Sheet open=form.open title=title form=true wide=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    {move || if form.filling.get() {
                        view! {
                            <Button label=tr("go-back") kind=ButtonKind::Quiet disabled=form.busy
                                on_click=Callback::new(move |()| { form.failed.set(None); form.filling.set(false); }) />
                            <Button label=tr("apl-add-yes") busy=form.busy on_click=Callback::new(move |()| add(true)) />
                        }.into_any()
                    } else if has_form() {
                        view! {
                            <Button label=tr("apl-add-skip") kind=ButtonKind::Secondary disabled=nobody busy=form.busy
                                on_click=Callback::new(move |()| add(false)) />
                            <Button label=tr("apl-add-fill") disabled=Signal::derive(move || nobody.get() || form.busy.get())
                                on_click=Callback::new(move |()| { form.failed.set(None); form.filling.set(true); }) />
                        }.into_any()
                    } else {
                        view! {
                            <Button label=tr("apl-add-yes") disabled=nobody busy=form.busy
                                on_click=Callback::new(move |()| add(false)) />
                        }.into_any()
                    }}
                </div>
            }.into_any())>
            <div class="wp apl-add">
                {failed}
                {move || if form.filling.get() {
                    view! { <ApplyQuestions questions=asked answers=form.answers /> }.into_any()
                } else {
                    match form.person.get() {
                        Some(p) => view! {
                            <div class="apl-who">
                                <span class="row-text">
                                    <span class="t-body-strong">{p.name}</span>
                                    {p.username.map(|u| view! { <span class="row-caption t-label-regular" dir="ltr">{format!("@{u}")}</span> })}
                                </span>
                                <Button label=tr("apl-add-other") kind=ButtonKind::Quiet disabled=form.busy
                                    on_click=Callback::new(move |()| form.start_over()) />
                            </div>
                        }.into_any(),
                        None => view! {
                            <PersonSearch finder=form.finder label=tr("apl-add-who") help=tr("np-find-help")
                                free=false open=form.open
                                on_pick=Callback::new(move |p: FoundPerson| form.person.set(Some(p)))
                                on_enter=Callback::new(|_| ()) />
                        }.into_any(),
                    }
                }}
            </div>
        </Sheet>
    }
}
