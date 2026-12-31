//! P0.19 Edit profile, "From the club" (R58, vision 10): the fields admins fill in that the
//! person sees, and the dialog of P0.31 (747:487) to change one where the field lets them.
//! Each change saves on its own; Save at the foot is for the person's own answers.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::Value;
use wameedh_supa::people::AdminField;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind};
use crate::i18n::t;
use crate::screens::fill_field::{FillFieldSheet, file_of};
use crate::screens::person::field_value;
use crate::screens::ticket_files::{Files, SendFile};

/// What the page does with them; its section makes it (`app/account_pages.rs`).
#[derive(Clone, Copy)]
pub struct ClubFields {
    pub list: RwSignal<Vec<AdminField>>,
    /// The key of the one being changed.
    pub key: RwSignal<Option<String>>,
    pub open: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    /// The code of a change that wasn't saved.
    pub failed: RwSignal<Option<String>>,
    pub files: Files,
    pub on_send: SendFile,
    pub on_file: Callback<String>,
    /// (answer, reason).
    pub on_save: Callback<(Value, String)>,
}

#[component]
pub fn FromTheClub(club: ClubFields, #[prop(into)] offline: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let row = move |f: AdminField| {
        let lang = ui.lang.get();
        let value = if f.kind == "switch" {
            let yes = f.value == Some(Value::Bool(true));
            if f.value.is_some() {
                t(lang, if yes { "aud-yes" } else { "aud-no" }, None)
            } else {
                String::new()
            }
        } else {
            field_value(lang, &f)
        };
        let label = f.label.get(lang.tag()).to_string();
        let mut a = FluentArgs::new();
        a.set("what", label.clone());
        let named = t(lang, "edit-change-title", Some(&a));
        let file = file_of(&f).map(|f| f.id).filter(|_| !f.changes);
        let key = f.key.clone();
        view! {
            <div class="contact-row">
                <span class="contact-text">
                    <span class="t-body contact-title">{label}</span>
                    {(!value.is_empty()).then(|| view! { <span class="t-caption contact-value" dir="auto">{value.clone()}</span> })}
                </span>
                {file.map(|id| view! {
                    <Button label=tr("fill-open-file") kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| club.on_file.run(id.clone())) />
                })}
                {f.changes.then(|| view! {
                    <Button label=tr(if value.is_empty() { "edit-add" } else { "edit-change" }) kind=ButtonKind::Quiet
                        disabled=offline attr:aria-label=named
                        on_click=Callback::new(move |_| {
                            club.failed.set(None);
                            club.key.set(Some(key.clone()));
                            club.open.set(true);
                        }) />
                })}
            </div>
        }
    };
    view! {
        <Show when=move || club.list.with(|l| !l.is_empty())>
            <section class="contact" aria-label=move || t(ui.lang.get(), "edit-from-club", None)>
                <div class="contact-head t-label"><span>{tr("edit-from-club")}</span></div>
                <div class="contact-rows">{move || club.list.get().into_iter().map(row).collect_view()}</div>
                <Show when=move || club.list.with(|l| l.iter().any(|f| !f.changes))>
                    <p class="t-caption contact-note">{move || {
                        let some = club.list.with(|l| l.iter().any(|f| f.changes));
                        t(ui.lang.get(), if some { "edit-club-ask-others" } else { "edit-club-ask" }, None)
                    }}</p>
                </Show>
                {move || club.failed.get().map(|code| {
                    let mut a = FluentArgs::new();
                    a.set("code", code);
                    view! { <p class="form-message form-message-error t-label-regular" role="alert">{t(ui.lang.get(), "edit-club-failed", Some(&a))}</p> }
                })}
            </section>
        </Show>
    }
}

/// The dialog, outside the page's form.
#[component]
pub fn ClubFieldSheet(club: ClubFields) -> impl IntoView {
    let field = Signal::derive(move || {
        let key = club.key.get()?;
        club.list.with(|l| l.iter().find(|f| f.key == key).cloned())
    });
    view! {
        <FillFieldSheet open=club.open field=field name=Signal::stored(String::new()) busy=club.busy
            files=club.files on_send=club.on_send on_open=club.on_file on_save=club.on_save />
    }
}

/// Figma's sample: two the club keeps and one Amina changes.
#[cfg(debug_assertions)]
pub fn sample(on: bool, state: &str) -> ClubFields {
    let size = if state == "clubchange" { "M" } else { "S" };
    let list = serde_json::from_value(serde_json::json!([
        { "key": "gender", "kind": "choice", "label": { "en": "Gender", "fr": "Genre", "ar": "الجنس" },
          "options": [{ "value": "female", "en": "Female", "fr": "Femme", "ar": "أنثى" }], "value": "female" },
        { "key": "joined", "kind": "month", "label": { "en": "Joined the club", "fr": "A rejoint le club", "ar": "انضم إلى النادي" }, "value": "2025-10" },
        { "key": "shirt", "kind": "choice", "changes": true, "label": { "en": "T-shirt size", "fr": "Taille de t-shirt", "ar": "مقاس القميص" },
          "options": [{ "value": "S", "en": "S", "fr": "S", "ar": "S" }, { "value": "M", "en": "M", "fr": "M", "ar": "M" }], "value": size }
    ]))
    .unwrap_or_default();
    ClubFields {
        list: RwSignal::new(if on { list } else { Vec::new() }),
        key: RwSignal::new(Some("shirt".into())),
        open: RwSignal::new(state == "clubchange"),
        busy: RwSignal::new(false),
        failed: RwSignal::new((state == "clubfailed").then(|| "D-503".into())),
        files: Files::new(),
        on_send: Callback::new(|_| ()),
        on_file: Callback::new(|_| ()),
        on_save: Callback::new(|_| ()),
    }
}
