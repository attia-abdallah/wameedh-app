//! P0.31 fill a field (Figma 747:487, abdallah 16 Dec: "why can't i fill it?"). A click on
//! a field admins fill in, on a person's page, opens "Gender for Amina Belkacem": the answer
//! to pick or type for the field's kind, a reason when the field asks for one (only the log
//! keeps it), Cancel and Save. Emptying the answer clears it.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_supa::people::AdminField;
use wameedh_supa::tasks::TaskFile;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, Select, SelectOption, Sheet, Switch, TextArea, TextField,
};
use crate::i18n::t;
use crate::screens::contact_form::Sent;
use crate::screens::ticket_files::{FileNote, FileRows, Files, SendFile};

/// Whether a click on this field opens the dialog: "Doesn't want to appear in posts" has its
/// own switch.
pub fn fillable(f: &AdminField) -> bool {
    f.key != "no_posts"
}

/// The file a field keeps (kind `file`): its id, name, type and size.
pub fn file_of(f: &AdminField) -> Option<TaskFile> {
    (f.kind == "file")
        .then(|| f.value.clone())
        .flatten()
        .and_then(|v| serde_json::from_value(v).ok())
}

#[component]
pub fn FillFieldSheet(
    open: RwSignal<bool>,
    #[prop(into)] field: Signal<Option<AdminField>>,
    /// The person's full name; empty when it is the reader's own.
    #[prop(into)]
    name: Signal<String>,
    #[prop(into)] busy: Signal<bool>,
    /// The file of a field that takes one, how it is sent, and opening it (its id).
    files: Files,
    on_send: SendFile,
    on_open: Callback<String>,
    /// (answer, reason).
    on_save: Callback<(Value, String)>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let text = RwSignal::new(String::new());
    let on = RwSignal::new(false);
    let picks = RwSignal::new(Vec::<String>::new());
    let reason = RwSignal::new(String::new());
    let tried = RwSignal::new(false);
    // Each opening starts from the saved answer.
    Effect::new(move |_| {
        if !open.get() {
            return;
        }
        let f = field.get_untracked();
        let v = f.as_ref().and_then(|f| f.value.clone());
        text.set(match &v {
            Some(Value::String(s)) => s.clone(),
            Some(Value::Number(n)) => n.to_string(),
            _ => String::new(),
        });
        on.set(matches!(v, Some(Value::Bool(true))));
        picks.set(match &v {
            Some(Value::Array(a)) => a
                .iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect(),
            _ => Vec::new(),
        });
        reason.set(String::new());
        tried.set(false);
        files.empty(false);
        if let Some(had) = f.as_ref().and_then(file_of) {
            let sent = Sent {
                id: Some(had.id),
                size: had.size,
                ..Sent::default()
            };
            files.push(&had.name, sent);
        }
    });
    // Closed without saving, what was sent goes; the one kept stays, the server looks.
    Effect::new(move |was: Option<bool>| {
        let now = open.get();
        if was == Some(true) && !now {
            files.empty(false);
        }
        now
    });
    let input = NodeRef::<leptos::html::Input>::new();
    let take = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        if let Some(f) = i.files().and_then(|l| l.get(0)) {
            // One file: the new one takes the place of the one before, once it isn't refused.
            files.add(f, on_send);
            if files.refused.with_untracked(Option::is_none) {
                let before: Vec<_> = files.list.with_untracked(|l| l[..l.len() - 1].to_vec());
                before.into_iter().for_each(|o| files.remove(o));
            }
        }
        i.set_value("");
    };
    let pick = Callback::new(move |()| {
        if let Some(i) = input.get_untracked() {
            i.click();
        }
    });
    let is_file =
        Signal::derive(move || field.with(|f| f.as_ref().is_some_and(|f| f.kind == "file")));
    let waits = Signal::derive(move || is_file.get() && (files.going() || files.failed()));
    let asks = Signal::derive(move || field.with(|f| f.as_ref().is_some_and(|f| f.asks_reason)));
    let reason_error = Signal::derive(move || {
        (tried.get() && asks.get() && reason.with(|r| r.trim().is_empty()))
            .then(|| t(ui.lang.get(), "posts-reason-missing", None))
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        let label = field.with(|f| {
            f.as_ref()
                .map(|f| f.label.get(lang.tag()).to_string())
                .unwrap_or_default()
        });
        // Their own, from Edit profile: "Change Gender".
        if name.with(String::is_empty) {
            a.set("what", label);
            return t(lang, "edit-change-title", Some(&a));
        }
        a.set("field", label);
        a.set("name", name.get());
        t(lang, "fill-title", Some(&a))
    });
    let save = Callback::new(move |_| {
        tried.set(true);
        let Some(f) = field.get_untracked() else {
            return;
        };
        if f.asks_reason && reason.with_untracked(|r| r.trim().is_empty()) {
            return;
        }
        let answer = match f.kind.as_str() {
            "switch" => json!(on.get_untracked()),
            "file" => json!(files.ids().first().cloned().unwrap_or_default()),
            "multi_choice" => {
                // In the field's order.
                let p = picks.get_untracked();
                json!(
                    f.options
                        .iter()
                        .filter(|o| p.contains(&o.value))
                        .map(|o| o.value.clone())
                        .collect::<Vec<_>>()
                )
            }
            _ => json!(text.get_untracked().trim()),
        };
        on_save.run((answer, reason.get_untracked().trim().to_string()));
    });

    let answer = move || {
        let f = field.get()?;
        let lang = ui.lang.get();
        let label = Signal::stored(f.label.get(lang.tag()).to_string());
        Some(match f.kind.as_str() {
            "choice" => {
                let options = f
                    .options
                    .iter()
                    .map(|o| SelectOption {
                        value: o.value.clone(),
                        label: o.words.get(lang.tag()).to_string(),
                    })
                    .collect::<Vec<_>>();
                view! { <Select label=label options=Signal::stored(options) value=text /> }
                    .into_any()
            }
            "multi_choice" => {
                let boxes = f
                    .options
                    .iter()
                    .map(|o| {
                        let v = o.value.clone();
                        let checked = RwSignal::new(picks.with_untracked(|p| p.contains(&v)));
                        Effect::new(move |_| {
                            let c = checked.get();
                            picks.update(|p| {
                                p.retain(|x| *x != v);
                                if c {
                                    p.push(v.clone());
                                }
                            });
                        });
                        let word = o.words.get(lang.tag()).to_string();
                        view! {
                            <div class="fill-pick">
                                <Checkbox checked=checked label=Signal::stored(word.clone()) />
                                <span class="t-body">{word}</span>
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="fill-picks" role="group" aria-label=label>
                        <span class="t-label fill-picks-label">{label}</span>
                        {boxes}
                    </div>
                }
                .into_any()
            }
            "switch" => view! {
                <div class="fill-switch">
                    <span class="t-body">{label}</span>
                    <Switch on=on label=label />
                </div>
            }
            .into_any(),
            "file" => {
                let one = move || files.list.with(|l| l.first().copied());
                view! {
                    <div class="fill-picks" role="group" aria-label=label>
                        <span class="t-label fill-picks-label">{label}</span>
                        <FileRows files=files />
                        <FileNote files=files on_send=on_send />
                        <div class="fill-file">
                            <Button label=Signal::derive(move || t(ui.lang.get(), if one().is_some() { "fill-other-file" } else { "tkt-add-file" }, None))
                                kind=ButtonKind::Quiet on_click=pick />
                            {move || one().and_then(|o| o.sent.with(|s| s.id.clone())).map(|id| view! {
                                <Button label=tr("fill-open-file") kind=ButtonKind::Quiet
                                    on_click=Callback::new(move |()| on_open.run(id.clone())) />
                            })}
                        </div>
                        <input type="file" hidden node_ref=input on:change=take />
                    </div>
                }
                .into_any()
            }
            "long_text" => view! { <TextArea label=label value=text /> }.into_any(),
            "month" => view! { <TextField label=label value=text kind="month" /> }.into_any(),
            "number" => {
                view! { <TextField label=label value=text inputmode="decimal" /> }.into_any()
            }
            "email" => view! { <TextField label=label value=text kind="email" /> }.into_any(),
            _ => view! { <TextField label=label value=text /> }.into_any(),
        })
    };

    view! {
        <Sheet open=open title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| open.set(false)) />
                <Button label=tr("plog-save") busy=busy disabled=waits on_click=save />
            }.into_any())>
            {answer}
            <Show when=move || asks.get()>
                <TextField label=tr("stars-reason") value=reason error=reason_error helper=tr("stars-reason-log") />
            </Show>
        </Sheet>
    }
}
