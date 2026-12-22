//! P0.47 Past years (R102), the app admin's: who held which title in an earlier academic
//! year, people without an account included. PC (330:142603): the head 28/40 in (title,
//! Export, Add someone), then Academic year (a 280 select) with Board, Teams and
//! Everyone with a title beside it, then the people: 72 rows over hairlines, a 36
//! initials circle, the name over "Has an account" or "No account", the titles at the
//! end and a More button that opens the edit dialog. Phone (330:145699): the year, then
//! a list card; a row opens the edit sheet.
//! States: add someone (330:143116), titles for the year (330:143653), saved with Undo
//! (330:144205), a year with nothing (330:144722), not saved (330:145180).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::people::{GivableTitle, PastSave, PastSomeone, PastTitle, Person};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    Sheet, SkeletonRow, StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::people::{download, first_title, title_name};

/// CSV lines end the way spreadsheets on Windows expect.
const CRLF: &str = "\r\n";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum YearState {
    Loading,
    Error(String),
    Ready(Vec<PastSomeone>),
}

/// The line above the list after a save: (it went, the text).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct YearMessage {
    pub ok: bool,
    pub text: String,
}

/// "2022–2023", kept left to right inside Arabic (else it reads 2023–2022).
pub fn years_label(y: i32) -> String {
    format!("\u{2066}{y}\u{2013}{}\u{2069}", y + 1)
}

/// The years that can be filled in: the last one before the mandate running now, back
/// to 2010.
pub fn past_years_list(year: i32, month: u32) -> Vec<i32> {
    let now = if month >= 9 { year } else { year - 1 };
    (2010..now).rev().collect()
}

/// "WM" for Walid Mekki.
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|w| w.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// The titles a tab shows: 0 the board, 1 the teams (not on the board, not Member), 2
/// every title.
pub fn titles_in_tab(s: &PastSomeone, tab: usize) -> Vec<&PastTitle> {
    s.titles
        .iter()
        .filter(|x| match tab {
            0 => x.on_board,
            1 => !x.on_board && !x.member,
            _ => true,
        })
        .collect()
}

/// "Vice president, head of events": the first as named, the others in lower case
/// where the language has cases.
pub fn titles_line<'a>(lang: Lang, titles: impl Iterator<Item = &'a PastTitle>) -> String {
    let sep = if lang == Lang::Ar { "، " } else { ", " };
    titles
        .enumerate()
        .map(|(n, x)| {
            let name = title_name(lang, x.builtin.as_deref(), &x.title);
            if n == 0 || lang == Lang::Ar {
                name
            } else {
                lowercase_first(&name)
            }
        })
        .collect::<Vec<_>>()
        .join(sep)
}

pub(crate) fn lowercase_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        // Keep acronyms (IT, PR) as they are.
        Some(f) if !c.clone().next().is_some_and(char::is_uppercase) => {
            f.to_lowercase().chain(c).collect()
        }
        _ => s.to_string(),
    }
}

/// Who the edit dialog is about.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Editing {
    /// Already in the year: who Save replaces.
    pub existing: Option<PastSomeone>,
    pub full_name: String,
    pub person: Option<String>,
}

#[component]
pub fn PastYears(
    /// The chosen year, as "2022".
    year: RwSignal<String>,
    years: Vec<i32>,
    #[prop(into)] state: Signal<YearState>,
    #[prop(into)] message: Signal<Option<YearMessage>>,
    /// The catalogue's titles, for the edit dialog.
    #[prop(into)]
    titles: Signal<Vec<GivableTitle>>,
    /// The accounts, for Add someone and Link to an account.
    #[prop(into)]
    people: Signal<Vec<Person>>,
    #[prop(into)] saving: Signal<bool>,
    /// Save, with the "Saved. ..." line to show when it went.
    on_save: Callback<(PastSave, String)>,
    on_retry: Callback<()>,
    #[prop(optional)] on_undo: Option<Callback<()>>,
    phone: bool,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// Opens a dialog at once (the debug pages): "add" or "edit".
    #[prop(optional)]
    open_now: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let tab = RwSignal::new(0usize);
    let y = Signal::derive(move || year.with(|v| v.parse::<i32>().unwrap_or(2022)));
    let year_args = move || {
        let mut a = FluentArgs::new();
        a.set("years", years_label(y.get()));
        a
    };

    // Add someone.
    let add_open = RwSignal::new(open_now == Some("add"));
    let query = RwSignal::new(if open_now == Some("add") {
        "Rania Bel".to_string()
    } else {
        String::new()
    });
    // The edit dialog.
    let edit_open = RwSignal::new(false);
    let editing = RwSignal::new(Editing::default());
    let name = RwSignal::new(String::new());
    let link = RwSignal::new(String::new());
    let ticked = RwSignal::new(Vec::<(String, RwSignal<bool>)>::new());
    let tried = RwSignal::new(false);
    let adding_title = RwSignal::new(String::new());
    let show_add_title = RwSignal::new(false);

    let open_edit = move |e: Editing| {
        let held: Vec<String> = e
            .existing
            .as_ref()
            .map(|s| s.titles.iter().filter_map(|x| x.title_id.clone()).collect())
            .unwrap_or_default();
        let member = titles.with_untracked(|ts| {
            ts.iter()
                .find(|x| x.builtin.as_deref() == Some("member"))
                .map(|x| x.id.clone())
        });
        let mut rows: Vec<(String, RwSignal<bool>)> = held
            .iter()
            .map(|id| (id.clone(), RwSignal::new(true)))
            .collect();
        if let Some(m) = member
            && !held.contains(&m)
        {
            rows.push((m, RwSignal::new(false)));
        }
        ticked.set(rows);
        name.set(e.full_name.clone());
        link.set(String::new());
        tried.set(false);
        show_add_title.set(false);
        adding_title.set(String::new());
        editing.set(e);
        add_open.set(false);
        edit_open.set(true);
    };
    if open_now == Some("edit") {
        let first = match state.get_untracked() {
            YearState::Ready(list) => list.into_iter().nth(1),
            _ => None,
        };
        if let Some(s) = first {
            open_edit(Editing {
                full_name: s.full_name.clone(),
                person: s.person.clone(),
                existing: Some(s),
            });
        }
    }
    // A title picked from Add a title joins the list, ticked.
    Effect::new(move |_| {
        let id = adding_title.get();
        if id.is_empty() {
            return;
        }
        ticked.update(|rows| {
            if let Some(r) = rows.iter().find(|r| r.0 == id) {
                r.1.set(true);
            } else {
                rows.push((id.clone(), RwSignal::new(true)));
            }
        });
        adding_title.set(String::new());
        show_add_title.set(false);
    });

    let title_of = move |id: &str, lang: Lang| {
        titles.with(|ts| {
            ts.iter()
                .find(|x| x.id == id)
                .map(|x| title_name(lang, x.builtin.as_deref(), &x.name))
                .unwrap_or_default()
        })
    };
    // The account a typed username or student ID names.
    let linked_account = move || {
        let typed = link.with(|v| v.trim().trim_start_matches('@').to_lowercase());
        if typed.is_empty() {
            return Ok(None);
        }
        people.with(|ps| {
            ps.iter()
                .find(|p| {
                    p.username
                        .as_deref()
                        .is_some_and(|u| u.to_lowercase() == typed)
                        || p.student_id
                            .as_deref()
                            .is_some_and(|s| s.to_lowercase() == typed)
                })
                .map(|p| Some(p.id.clone()))
                .ok_or(())
        })
    };
    let name_error = Signal::derive(move || {
        (tried.get() && name.with(|v| v.trim().is_empty()))
            .then(|| t(ui.lang.get(), "past-name-missing", None))
    });
    let link_error = Signal::derive(move || {
        (tried.get() && linked_account().is_err())
            .then(|| t(ui.lang.get(), "past-link-unknown", None))
    });

    let save_with = move |chosen: Vec<String>| {
        let e = editing.get_untracked();
        let lang = ui.lang.get_untracked();
        let full_name = name.get_untracked().trim().to_string();
        let person = e.person.clone().or_else(|| linked_account().ok().flatten());
        let mut a = FluentArgs::new();
        a.set(
            "name",
            full_name
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .to_string(),
        );
        a.set("years", years_label(y.get_untracked()));
        let text = if chosen.is_empty() {
            t(lang, "past-removed", Some(&a))
        } else {
            let names: Vec<PastTitle> = chosen
                .iter()
                .map(|id| PastTitle {
                    title: title_of(id, Lang::En),
                    builtin: titles.with_untracked(|ts| {
                        ts.iter()
                            .find(|x| &x.id == id)
                            .and_then(|x| x.builtin.clone())
                    }),
                    ..PastTitle::default()
                })
                .collect();
            let line = titles_line(lang, names.iter());
            a.set(
                "titles",
                if lang == Lang::Ar {
                    line
                } else {
                    lowercase_first(&line)
                },
            );
            t(lang, "past-saved", Some(&a))
        };
        on_save.run((
            PastSave {
                year: y.get_untracked(),
                old_person: e.existing.as_ref().and_then(|s| s.person.clone()),
                old_name: e
                    .existing
                    .as_ref()
                    .filter(|s| s.person.is_none())
                    .map(|s| s.full_name.clone()),
                full_name,
                person,
                titles: chosen,
            },
            text,
        ));
        edit_open.set(false);
    };
    let save = Callback::new(move |_| {
        tried.set(true);
        if name_error.get_untracked().is_some() || link_error.get_untracked().is_some() {
            return;
        }
        let chosen = ticked.with_untracked(|rows| {
            rows.iter()
                .filter(|r| r.1.get_untracked())
                .map(|r| r.0.clone())
                .collect::<Vec<_>>()
        });
        save_with(chosen);
    });
    let remove = Callback::new(move |_| {
        if name.with_untracked(|v| v.trim().is_empty()) {
            name.set(editing.with_untracked(|e| e.full_name.clone()));
        }
        save_with(Vec::new());
    });

    let export = Callback::new(move |_| {
        let lang = ui.lang.get_untracked();
        let YearState::Ready(list) = state.get_untracked() else {
            return;
        };
        let field = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
        let mut out = String::from("\u{feff}");
        let head = ["past-col-name", "past-col-account", "past-col-titles"]
            .iter()
            .map(|k| field(&t(lang, k, None)))
            .collect::<Vec<_>>()
            .join(",");
        out.push_str(&head);
        out += CRLF;
        for s in &list {
            let shown = titles_in_tab(s, tab.get_untracked());
            if shown.is_empty() {
                continue;
            }
            let cells = [
                s.full_name.clone(),
                t(
                    lang,
                    if s.has_account {
                        "past-has-account"
                    } else {
                        "past-no-account"
                    },
                    None,
                ),
                titles_line(lang, shown.into_iter()),
            ];
            out.push_str(&cells.iter().map(|c| field(c)).collect::<Vec<_>>().join(","));
            out += CRLF;
        }
        download(
            &out,
            &{
                let y = y.get_untracked();
                format!("past-years-{y}-{}.csv", y + 1)
            },
            "text/csv;charset=utf-8",
        );
    });

    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            YearState::Loading => view! {
                <div class="powers-skeleton">{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            YearState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "past-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            YearState::Ready(all) => {
                let shown_tab = if phone { 0 } else { tab.get() };
                let rows: Vec<(PastSomeone, String)> = all
                    .into_iter()
                    .filter_map(|s| {
                        let shown = titles_in_tab(&s, shown_tab);
                        let line = (!shown.is_empty()).then(|| titles_line(lang, shown.into_iter()));
                        line.map(|l| (s, l))
                    })
                    .collect();
                if rows.is_empty() {
                    let a = year_args();
                    return view! {
                        <StateBlock icon=Icon::Workshop title=t(lang, "past-empty", Some(&a))
                            body=t(lang, "past-empty-body", None)
                            action=Box::new(move || view! {
                                <Button label=tr("past-add") kind=ButtonKind::Secondary
                                    on_click=Callback::new(move |_| { query.set(String::new()); add_open.set(true) }) />
                            }.into_any()) />
                    }
                    .into_any();
                }
                if phone {
                    let items = rows
                        .into_iter()
                        .map(|(s, line)| {
                            let account = t(lang, if s.has_account { "past-has-account" } else { "past-no-account" }, None);
                            let caption = format!("{line}. {account}");
                            let e = Editing { full_name: s.full_name.clone(), person: s.person.clone(), existing: Some(s.clone()) };
                            view! {
                                <ListRow title=s.full_name.clone() caption=Signal::stored(caption) end=RowEnd::Chevron
                                    on_click=Callback::new(move |_| open_edit(e.clone())) />
                            }
                        })
                        .collect_view();
                    return view! { <ListCard>{items}</ListCard> }.into_any();
                }
                rows.into_iter()
                    .map(|(s, line)| {
                        let account = t(lang, if s.has_account { "past-has-account" } else { "past-no-account" }, None);
                        let mut a = FluentArgs::new();
                        a.set("name", s.full_name.clone());
                        let more = t(lang, "past-more", Some(&a));
                        let e = Editing { full_name: s.full_name.clone(), person: s.person.clone(), existing: Some(s.clone()) };
                        view! {
                            <div class="past-row">
                                <span class="past-avatar t-caption" aria-hidden="true">{initials(&s.full_name)}</span>
                                <span class="row-text">
                                    <span class="row-title t-body">{s.full_name.clone()}</span>
                                    <span class="row-caption t-caption">{account}</span>
                                </span>
                                <span class="past-titles t-body">{line}</span>
                                <IconButton icon=Icon::More label=more
                                    on_click=Callback::new(move |_| open_edit(e.clone())) />
                            </div>
                        }
                    })
                    .collect_view()
                    .into_any()
            }
        }
    };

    let message_view = move || {
        message.get().map(|m| {
            view! {
                <p class="form-message t-label-regular past-message" class:form-message-success=m.ok
                    class:form-message-error=!m.ok role=if m.ok { "status" } else { "alert" }>
                    <IconView icon=if m.ok { Icon::Check } else { Icon::Alert } size=18 />
                    <span>
                        {m.text.clone()}
                        {(m.ok && on_undo.is_some()).then(|| view! {
                            " "
                            <button type="button" class="link-button t-label"
                                on:click=move |_| { if let Some(cb) = on_undo { cb.run(()) } }>
                                {tr("past-undo")}
                            </button>
                        })}
                    </span>
                </p>
            }
        })
    };

    let year_options = Signal::stored(
        years
            .iter()
            .map(|y| SelectOption {
                value: y.to_string(),
                label: years_label(*y),
            })
            .collect::<Vec<_>>(),
    );
    let tab_button = move |n: usize, key: &'static str| {
        let chosen = move || tab.get() == n;
        view! {
            <button type="button" role="radio" class="choice-option notify-tone t-label"
                class:choice-chosen=chosen aria-checked=move || if chosen() { "true" } else { "false" }
                on:click=move |_| tab.set(n)>
                {tr(key)}
            </button>
        }
    };

    // Add someone: the accounts that match, then the name alone.
    let matches = move || {
        let q = query.with(|v| v.trim().to_lowercase());
        if q.chars().count() < 2 {
            return Vec::new();
        }
        people.with(|ps| {
            ps.iter()
                .filter(|p| {
                    p.full_name.to_lowercase().contains(&q)
                        || p.username
                            .as_deref()
                            .is_some_and(|u| u.to_lowercase().contains(&q))
                        || p.student_id
                            .as_deref()
                            .is_some_and(|s| s.to_lowercase() == q)
                })
                .take(4)
                .cloned()
                .collect::<Vec<_>>()
        })
    };
    let add_results = move || {
        let lang = ui.lang.get();
        let typed = query.with(|v| v.trim().to_string());
        if typed.chars().count() < 2 {
            return None;
        }
        let found = matches()
            .into_iter()
            .map(|p| {
                let who: Vec<String> = first_title(lang, &p).into_iter().chain(p.level.clone()).collect();
                let sep = if lang == Lang::Ar { "، " } else { ", " };
                let caption = if who.is_empty() {
                    t(lang, "past-has-account", None)
                } else {
                    format!("{}. {}", who.join(sep), t(lang, "past-has-account", None))
                };
                let e = Editing { full_name: p.full_name.clone(), person: Some(p.id.clone()), existing: None };
                view! {
                    <ListRow title=p.full_name.clone() caption=Signal::stored(caption) end=RowEnd::Chevron
                        on_click=Callback::new(move |_| open_edit(e.clone())) />
                }
            })
            .collect_view();
        let mut a = FluentArgs::new();
        a.set("name", typed.clone());
        let e = Editing {
            full_name: typed,
            person: None,
            existing: None,
        };
        Some(view! {
            <ListCard>
                {found}
                <ListRow title=t(lang, "past-add-without", Some(&a)) caption=tr("past-add-without-note")
                    end=RowEnd::Chevron on_click=Callback::new(move |_| open_edit(e.clone())) />
            </ListCard>
        })
    };
    let add_title = Signal::derive(move || t(ui.lang.get(), "past-add-to", Some(&year_args())));
    let edit_title = Signal::derive(move || {
        let mut a = year_args();
        a.set("name", editing.with(|e| e.full_name.clone()));
        t(ui.lang.get(), "past-edit-title", Some(&a))
    });
    let remove_label = Signal::derive(move || t(ui.lang.get(), "past-remove", Some(&year_args())));
    let link_note = Signal::derive(move || {
        let mut a = FluentArgs::new();
        a.set(
            "name",
            name.with(|v| v.split_whitespace().next().unwrap_or_default().to_string()),
        );
        t(ui.lang.get(), "past-link-note", Some(&a))
    });
    let other_titles = Signal::derive(move || {
        let lang = ui.lang.get();
        let held = ticked.with(|rows| rows.iter().map(|r| r.0.clone()).collect::<Vec<_>>());
        titles.with(|ts| {
            ts.iter()
                .filter(|x| !held.contains(&x.id) && x.builtin.as_deref() != Some("app_admin"))
                .map(|x| SelectOption {
                    value: x.id.clone(),
                    label: title_name(lang, x.builtin.as_deref(), &x.name),
                })
                .collect::<Vec<_>>()
        })
    });

    view! {
        <div class="past" class:past-phone=phone>
            {on_back.map(|cb| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                </nav>
            })}
            <header class="past-head">
                <h1 class="t-large-title">{tr("past-title")}</h1>
                {(!phone).then(|| view! {
                    <Button label=tr("people-export") kind=ButtonKind::Quiet on_click=export />
                    <Button label=tr("past-add") on_click=Callback::new(move |_| { query.set(String::new()); add_open.set(true) }) />
                })}
            </header>
            <div class="past-year">
                <div class="past-select">
                    <Select label=tr("past-year") options=year_options value=year />
                </div>
                {(!phone).then(|| view! {
                    <div class="notify-tones" role="radiogroup" aria-label=tr("past-year")>
                        {tab_button(0, "past-board")}
                        {tab_button(1, "past-teams")}
                        {tab_button(2, "past-everyone")}
                    </div>
                })}
            </div>
            {message_view}
            <div class="past-list">{list}</div>

            <Sheet open=add_open title=add_title form=true wide=true
                actions=Box::new(move || view! {
                    <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| add_open.set(false)) />
                }.into_any())>
                <TextField label=tr("past-find") value=query autocomplete="off" />
                {add_results}
            </Sheet>
            <Sheet open=edit_open title=edit_title form=true wide=true
                actions=Box::new(move || view! {
                    {move || editing.with(|e| e.existing.is_some()).then(|| view! {
                        <Button label=remove_label kind=ButtonKind::Destructive busy=saving on_click=remove />
                    })}
                    <Button label=tr("notify-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| edit_open.set(false)) />
                    <Button label=tr("past-save") busy=saving on_click=save />
                }.into_any())>
                <TextField label=tr("past-name") value=name error=name_error autocomplete="off" />
                <div class="field">
                    <span class="field-label t-label-regular past-titles-label">{tr("past-titles-that-year")}</span>
                    <div class="past-checks">
                        <For each=move || ticked.get() key=|r| r.0.clone() let:r>
                            {
                                let id = r.0.clone();
                                let label = Signal::derive(move || title_of(&id, ui.lang.get()));
                                view! {
                                    <div class="past-check">
                                        <Checkbox checked=r.1 label=label />
                                        <span class="t-body">{label}</span>
                                    </div>
                                }
                            }
                        </For>
                    </div>
                    <Show when=move || show_add_title.get()
                        fallback=move || view! {
                            <Button label=tr("past-add-title") kind=ButtonKind::Secondary
                                on_click=Callback::new(move |_| show_add_title.set(true)) />
                        }>
                        <Select label=tr("past-add-title") options=other_titles value=adding_title />
                    </Show>
                </div>
                <Show when=move || editing.with(|e| e.person.is_none())>
                    <TextField label=tr("past-link") value=link helper=link_note error=link_error autocomplete="off" />
                </Show>
            </Sheet>
        </div>
    }
}

/// Debug page `#past-{full,add,edit,saved,empty,notsaved,loading}`: Figma's 2022–2023 board.
#[cfg(debug_assertions)]
#[component]
pub fn PastYearsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let titles: Vec<GivableTitle> = serde_json::from_value(serde_json::json!([
        { "id": "t1", "builtin": "president", "name": "President", "allowed": true },
        { "id": "t2", "builtin": "vice_president", "name": "Vice president", "allowed": true },
        { "id": "t3", "builtin": "secretary", "name": "Secretary", "allowed": true },
        { "id": "t4", "builtin": "head_of_media", "name": "Head of media", "allowed": true },
        { "id": "t5", "builtin": "head_of_projects", "name": "Head of projects", "allowed": true },
        { "id": "t6", "name": "Head of events", "allowed": true },
        { "id": "t7", "builtin": "member", "name": "Member", "allowed": true }
    ]))
    .unwrap();
    let t = |id: &str, title: &str, builtin: Option<&str>| serde_json::json!({ "title": title, "title_id": id, "builtin": builtin, "on_board": true });
    let saved = state == "saved";
    let people: Vec<PastSomeone> = serde_json::from_value(serde_json::json!([
        { "person": "p1", "full_name": "Walid Mekki", "has_account": true, "titles": [t("t1", "President", Some("president"))] },
        { "full_name": "Sara Bouaziz", "titles": if saved || state == "edit" {
            serde_json::json!([t("t2", "Vice president", Some("vice_president")), t("t6", "Head of events", None)])
        } else { serde_json::json!([t("t2", "Vice president", Some("vice_president"))]) } },
        { "full_name": "Anis Lounis", "titles": [t("t3", "Secretary", Some("secretary"))] },
        { "person": "p4", "full_name": "Meriem Djebbar", "has_account": true, "titles": [t("t4", "Head of media", Some("head_of_media"))] },
        { "full_name": "Yacine Ferroukhi", "titles": [t("t5", "Head of projects", Some("head_of_projects"))] }
    ]))
    .unwrap();
    let accounts: Vec<Person> = serde_json::from_value(serde_json::json!([
        { "id": "a1", "full_name": "Rania Belaid", "level": "L2", "since": "2025-10-01",
          "titles": [{ "name": "Member", "builtin": "member" }] }
    ]))
    .unwrap();
    let year = RwSignal::new(if state == "empty" {
        "2016".to_string()
    } else {
        "2022".to_string()
    });
    let st = match state.as_str() {
        "loading" => YearState::Loading,
        "empty" => YearState::Ready(Vec::new()),
        _ => YearState::Ready(people),
    };
    let msg = match state.as_str() {
        "saved" => Some(YearMessage {
            ok: true,
            text: "Saved. Sara shows as vice president and head of events in 2022\u{2013}2023."
                .into(),
        }),
        "notsaved" => Some(YearMessage {
            ok: false,
            text: "Not saved. Try again. Error D-500".into(),
        }),
        _ => None,
    };
    let open_now = match state.as_str() {
        "add" => Some("add"),
        "edit" => Some("edit"),
        _ => None,
    };
    let (st, msg, titles, accounts) = (
        StoredValue::new(st),
        StoredValue::new(msg),
        StoredValue::new(titles),
        StoredValue::new(accounts),
    );
    let screen = move |phone: bool| {
        let years = past_years_list(2026, 12);
        match open_now {
            Some(o) => view! {
                <PastYears year=year years=years state=Signal::stored(st.get_value()) message=Signal::stored(msg.get_value())
                    titles=Signal::stored(titles.get_value()) people=Signal::stored(accounts.get_value())
                    saving=Signal::stored(false) on_save=Callback::new(|_| ()) on_retry=Callback::new(|_| ())
                    on_undo=Callback::new(|_| ()) phone=phone on_back=Callback::new(|_| ()) open_now=o />
            }
            .into_any(),
            None => view! {
                <PastYears year=year years=years state=Signal::stored(st.get_value()) message=Signal::stored(msg.get_value())
                    titles=Signal::stored(titles.get_value()) people=Signal::stored(accounts.get_value())
                    saving=Signal::stored(false) on_save=Callback::new(|_| ()) on_retry=Callback::new(|_| ())
                    on_undo=Callback::new(|_| ()) phone=phone on_back=Callback::new(|_| ()) />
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
    fn lists_past_years_only() {
        let ys = past_years_list(2026, 12);
        assert_eq!(ys.first(), Some(&2025));
        assert_eq!(ys.last(), Some(&2010));
        assert_eq!(past_years_list(2026, 3).first(), Some(&2024));
    }

    #[test]
    fn initials_and_lines() {
        assert_eq!(initials("Walid Mekki"), "WM");
        assert_eq!(initials("Yacine"), "Y");
        let x = |t: &str| PastTitle {
            title: t.into(),
            ..PastTitle::default()
        };
        let ts = [x("Vice president"), x("Head of events"), x("IT lead")];
        assert_eq!(
            titles_line(Lang::En, ts.iter()),
            "Vice president, head of events, IT lead"
        );
    }
}
