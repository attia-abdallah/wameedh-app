//! P0.35 Right to grant powers (PC 34:4502 to 134:23274, phone 455:18639 to 455:19708):
//! who can give titles and powers. The app admin always; people added here give any
//! title and power they hold themselves, never more. Only the app admin sees it.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_supa::people::{Delegate, Person};

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, Sheet, SkeletonRow, StateBlock, TextField};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GrantState {
    Loading,
    Error(String),
    Ready(Vec<Delegate>),
}

/// The first person whose name or username has what was typed, and who can't give
/// titles yet.
fn best_match<'a>(people: &'a [Person], typed: &str, have: &[Delegate]) -> Option<&'a Person> {
    let q = typed.trim().trim_start_matches('@').to_lowercase();
    if q.is_empty() {
        return None;
    }
    people.iter().find(|p| {
        !p.closed
            && !have.iter().any(|d| d.id == p.id)
            && (p.full_name.to_lowercase().contains(&q)
                || p.username
                    .as_deref()
                    .is_some_and(|u| u.to_lowercase().contains(&q)))
    })
}

#[component]
pub fn GrantRight(
    #[prop(into)] state: Signal<GrantState>,
    #[prop(into)] people: Signal<Option<Vec<Person>>>,
    /// The banner after a change that didn't save: its error code.
    failed: RwSignal<Option<String>>,
    phone: bool,
    on_add: Callback<String>,
    on_take_back: Callback<String>,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// Opens a dialog at once (debug page only): "add" or "take".
    #[prop(optional)]
    start_dialog: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let add_open = RwSignal::new(start_dialog == Some("add"));
    let who = RwSignal::new(if start_dialog == Some("add") {
        "yacine".to_string()
    } else {
        String::new()
    });
    let taking = RwSignal::new(None::<Delegate>);
    if start_dialog == Some("take")
        && let GrantState::Ready(list) = state.get_untracked()
    {
        taking.set(list.into_iter().find(|d| !d.app_admin));
    }
    let take_open = RwSignal::new(start_dialog == Some("take"));

    let have = Memo::new(move |_| match state.get() {
        GrantState::Ready(list) => list,
        _ => Vec::new(),
    });
    let found = Memo::new(move |_| {
        let all = people.get().unwrap_or_default();
        best_match(&all, &who.get(), &have.get()).map(|p| (p.id.clone(), p.full_name.clone()))
    });
    let add_label = Signal::derive(move || match found.get() {
        Some((_, name)) => {
            let mut a = FluentArgs::new();
            a.set("name", name);
            t(ui.lang.get(), "grant-add-who", Some(&a))
        }
        None => t(ui.lang.get(), "grant-add", None),
    });
    let add_now = Callback::new(move |_| {
        if let Some((id, _)) = found.get_untracked() {
            add_open.set(false);
            who.set(String::new());
            on_add.run(id);
        }
    });

    let take_title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set(
            "name",
            taking.get().map(|d| d.full_name).unwrap_or_default(),
        );
        t(ui.lang.get(), "grant-take-title", Some(&a))
    });
    let take_body = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set(
            "gender",
            taking
                .get()
                .and_then(|d| d.gender)
                .unwrap_or_else(|| "other".into()),
        );
        t(ui.lang.get(), "grant-take-body", Some(&a))
    });
    let take_now = Callback::new(move |_| {
        take_open.set(false);
        if let Some(d) = taking.get_untracked() {
            on_take_back.run(d.id);
        }
    });

    let table = move || {
        let lang = ui.lang.get();
        match state.get() {
            GrantState::Loading => view! {
                <div class="powers-skeleton">{(0..3).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            GrantState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "grant-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            GrantState::Ready(list) => {
                let rows = list
                    .into_iter()
                    .map(|d| {
                        let name = if d.app_admin {
                            let mut a = FluentArgs::new();
                            a.set("name", d.full_name.clone());
                            t(lang, "grant-app-admin", Some(&a))
                        } else {
                            d.full_name.clone()
                        };
                        let since = if d.app_admin {
                            t(lang, "grant-always", None)
                        } else {
                            d.since.as_deref().and_then(Day::parse).map(|day| day.format(lang)).unwrap_or_default()
                        };
                        let admin = d.app_admin;
                        let d2 = d.clone();
                        view! {
                            <div class="grant-row" role="row">
                                <span class="t-label" role="cell">{name}</span>
                                <span class="t-label-regular grant-since" role="cell">{since}</span>
                                <span role="cell">
                                    {(!admin).then(|| view! {
                                        <Button label=tr("grant-take") kind=ButtonKind::Quiet
                                            on_click=Callback::new(move |_| { taking.set(Some(d2.clone())); take_open.set(true) }) />
                                    })}
                                </span>
                            </div>
                        }
                    })
                    .collect_view();
                view! {
                    <div class="grant-table" role="table">
                        <div class="grant-row grant-head t-caption" role="row">
                            <span role="columnheader">{t(lang, "grant-col-person", None)}</span>
                            <span role="columnheader">{t(lang, "grant-col-since", None)}</span>
                            <span role="columnheader"></span>
                        </div>
                        {rows}
                    </div>
                    <div>
                        <Button label=tr("grant-add") kind=ButtonKind::Secondary on_click=Callback::new(move |_| add_open.set(true)) />
                    </div>
                }
                .into_any()
            }
        }
    };

    let banner = move || {
        failed.get().map(|code| {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "grant-failed", Some(&a))}</span>
                </p>
            }
        })
    };

    view! {
        <div class="grant" class:grant-phone=phone>
            {on_back.filter(|_| phone).map(|cb| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                </nav>
            })}
            <h1 class="t-large-title grant-title">{tr("grant-title")}</h1>
            <p class="t-body grant-lead">{tr("grant-lead")}</p>
            {banner}
            {table}
            <Sheet open=add_open title=tr("grant-add-title") body=tr("grant-add-body") form=true confirm_dialog=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| add_open.set(false)) />
                    <Button label=add_label disabled=Signal::derive(move || found.get().is_none()) on_click=add_now />
                }.into_any())>
                <TextField label=tr("give-who") value=who helper=tr("grant-who-helper") autocomplete="off" />
            </Sheet>
            <Sheet open=take_open title=take_title body=take_body form=true confirm_dialog=true actions_start=true
                actions=Box::new(move || view! {
                    <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| take_open.set(false)) />
                    <Button label=tr("grant-take") kind=ButtonKind::Destructive on_click=take_now />
                }.into_any()) />
        </div>
    }
}

/// The debug page `#grant-<full|add|take|error>`: Figma's abdallah and Mahdi Haddad.
#[cfg(debug_assertions)]
#[component]
pub fn GrantRightPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let list: Vec<Delegate> = serde_json::from_value(serde_json::json!([
        { "id": "a", "full_name": "abdallah", "app_admin": true },
        { "id": "m", "full_name": "Mahdi Haddad", "since": "2026-10-01", "gender": "male" }
    ]))
    .unwrap();
    let people: Vec<Person> = serde_json::from_value(serde_json::json!([
        { "id": "y", "full_name": "Yacine Ouali", "username": "yacine", "since": "2025-10-01", "titles": [] },
        { "id": "m", "full_name": "Mahdi Haddad", "username": "mahdi.h", "since": "2024-10-01", "titles": [] }
    ]))
    .unwrap();
    let dialog: Option<&'static str> = match state.as_str() {
        "add" => Some("add"),
        "take" => Some("take"),
        _ => None,
    };
    let failed = (state == "error").then(|| "D-500".to_string());
    let list = StoredValue::new(list);
    let people = StoredValue::new(people);
    let failed = StoredValue::new(failed);
    let screen = move |phone: bool| {
        let f = RwSignal::new(failed.get_value());
        match dialog {
            Some(d) => view! {
                <GrantRight state=GrantState::Ready(list.get_value()) people=Some(people.get_value()) failed=f
                    phone=phone on_add=Callback::new(|_| ()) on_take_back=Callback::new(|_| ())
                    on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) start_dialog=d />
            }
            .into_any(),
            None => view! {
                <GrantRight state=GrantState::Ready(list.get_value()) people=Some(people.get_value()) failed=f
                    phone=phone on_add=Callback::new(|_| ()) on_take_back=Callback::new(|_| ())
                    on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
            }
            .into_any(),
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{screen(true)}</div> }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_match_skips_who_already_can() {
        let people: Vec<Person> = serde_json::from_value(serde_json::json!([
            { "id": "m", "full_name": "Mahdi Haddad", "username": "mahdi.h", "since": "2024-10-01", "titles": [] },
            { "id": "y", "full_name": "Yacine Ouali", "username": "yacine", "since": "2025-10-01", "titles": [] }
        ]))
        .unwrap();
        let have = vec![Delegate {
            id: "m".into(),
            full_name: "Mahdi Haddad".into(),
            ..Default::default()
        }];
        assert_eq!(
            best_match(&people, "@yac", &have).map(|p| p.id.as_str()),
            Some("y")
        );
        assert!(best_match(&people, "mahdi", &have).is_none());
        assert!(best_match(&people, "  ", &have).is_none());
    }
}
