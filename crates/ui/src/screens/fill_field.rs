//! P0.31 fill a field (Figma 747:487, abdallah 16 Dec: "why can't i fill it?"). A click on
//! a field admins fill in, on a person's page, opens "Gender for Amina Belkacem": the answer
//! to pick or type for the field's kind, a reason when the field asks for one (only the log
//! keeps it), Cancel and Save. Emptying the answer clears it.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use serde_json::{Value, json};
use wameedh_supa::people::AdminField;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, Select, SelectOption, Sheet, Switch, TextArea, TextField,
};
use crate::i18n::t;

/// Whether a click on this field opens the dialog: files wait for uploads (P1.24), and
/// "Doesn't want to appear in posts" has its own switch.
pub fn fillable(f: &AdminField) -> bool {
    f.kind != "file" && f.key != "no_posts"
}

#[component]
pub fn FillFieldSheet(
    open: RwSignal<bool>,
    #[prop(into)] field: Signal<Option<AdminField>>,
    /// The person's full name.
    #[prop(into)]
    name: Signal<String>,
    #[prop(into)] busy: Signal<bool>,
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
    });
    let asks = Signal::derive(move || field.with(|f| f.as_ref().is_some_and(|f| f.asks_reason)));
    let reason_error = Signal::derive(move || {
        (tried.get() && asks.get() && reason.with(|r| r.trim().is_empty()))
            .then(|| t(ui.lang.get(), "posts-reason-missing", None))
    });
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set(
            "field",
            field.with(|f| {
                f.as_ref()
                    .map(|f| f.label.get(lang.tag()).to_string())
                    .unwrap_or_default()
            }),
        );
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
                <Button label=tr("plog-save") busy=busy on_click=save />
            }.into_any())>
            {answer}
            <Show when=move || asks.get()>
                <TextField label=tr("stars-reason") value=reason error=reason_error helper=tr("stars-reason-log") />
            </Show>
        </Sheet>
    }
}
