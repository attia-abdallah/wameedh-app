//! P5.11 Don't want to appear in posts (phone 175:101215 to 175:101531, PC 175:101613 and
//! 175:102073): the people with that field on, for the media power. The same Yes or no
//! field as "Filled by admins" on the person's page (P0.31); a reason goes to the log.
//!
//! Each row: the name, then the reason and since when, and ⋯; a tap opens "change one"
//! (the switch, who set it, Open their page with the people power, Save). Add a person:
//! on a phone a sheet to find them, then one for the reason; on PC one dialog with both.
//! The search is P5.06's: a name, username, student ID, email or phone.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{FoundPerson, NoPosts};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, Sheet, SkeletonRow, StateBlock, Switch, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoPostsState {
    Loading,
    Error(String),
    Ready(Vec<NoPosts>),
}

/// What the list says after a change: "Meriem Kaci added", or that it didn't save.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NoPostsNote {
    Added(String),
    Failed(String),
}

/// What the screen asks the app to save: (person, on, reason).
pub type NoPostsChange = (String, bool, String);

/// The reason, kept in its own direction: one written in English inside an Arabic line.
fn why(n: &NoPosts) -> Option<String> {
    let r = n.reason.as_deref().filter(|r| !r.is_empty())?;
    Some(format!("\u{2068}{r}\u{2069}"))
}

/// "Told the media team during session 2. Since Tue 8 Dec".
pub fn row_line(lang: Lang, n: &NoPosts) -> String {
    let since = n.since.as_deref().and_then(Day::parse).map(|d| {
        let mut a = FluentArgs::new();
        a.set("day", d.short_with_weekday(lang));
        t(lang, "np-since", Some(&a))
    });
    [why(n), since]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(". ")
}

/// "Told the media team during session 2. Set by Rania Saidi, Tue 8 Dec".
fn set_line(lang: Lang, n: &NoPosts) -> String {
    let by = n.set_by.as_ref().map(|who| {
        let mut a = FluentArgs::new();
        a.set("who", who.clone());
        a.set(
            "day",
            n.since
                .as_deref()
                .and_then(Day::parse)
                .map(|d| d.short_with_weekday(lang))
                .unwrap_or_default(),
        );
        t(lang, "np-set-by", Some(&a))
    });
    [why(n), by]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(". ")
}

/// The search and what it found, shared by the phone's first sheet and the PC dialog.
#[derive(Clone, Copy)]
pub struct Finder {
    pub words: RwSignal<String>,
    pub found: RwSignal<Vec<FoundPerson>>,
    /// It was looked for, and nobody matches.
    pub none: RwSignal<bool>,
}

impl Finder {
    pub fn new() -> Self {
        Self {
            words: RwSignal::new(String::new()),
            found: RwSignal::new(Vec::new()),
            none: RwSignal::new(false),
        }
    }
}

impl Default for Finder {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub fn NoPostsScreen(
    #[prop(into)] state: Signal<NoPostsState>,
    note: RwSignal<Option<NoPostsNote>>,
    finder: Finder,
    phone: bool,
    /// The people power: "Open Amina's page".
    #[prop(optional)]
    opens_pages: bool,
    #[prop(into)] busy: Signal<bool>,
    on_save: Callback<NoPostsChange>,
    on_open_page: Callback<String>,
    on_retry: Callback<()>,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// Debug pages: "find", "reason" (Meriem Kaci picked), "change" (the first row).
    #[prop(optional)]
    start: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));

    // Adding: who is picked, and the reason.
    let add_open = RwSignal::new(matches!(start, Some("find" | "reason")));
    let picked = RwSignal::new(None::<FoundPerson>);
    let reason = RwSignal::new(String::new());
    if start == Some("reason") {
        picked.set(finder.found.get_untracked().into_iter().next());
        reason.set("Told Nour at the end of session 3".into());
    }
    // Changing one.
    let changing = RwSignal::new(None::<NoPosts>);
    let change_open = RwSignal::new(false);
    let still_on = RwSignal::new(true);
    if start == Some("change")
        && let NoPostsState::Ready(list) = state.get_untracked()
    {
        changing.set(list.into_iter().next());
        change_open.set(true);
    }
    // A save that answered closes what was open: the list says how it went (175:101471).
    Effect::new(move |was: Option<bool>| {
        let now = busy.get();
        if was == Some(true) && !now {
            add_open.set(false);
            change_open.set(false);
        }
        now
    });
    Effect::new(move |_| {
        // What was typed stays for another try when it didn't save.
        if !add_open.get() && !matches!(note.get_untracked(), Some(NoPostsNote::Failed(_))) {
            picked.set(None);
            reason.set(String::new());
            finder.words.set(String::new());
        }
    });

    let add_title = Signal::derive(move || match (phone, picked.get()) {
        (true, Some(p)) => p.name,
        _ => t(ui.lang.get(), "np-add", None),
    });
    let can_add = Signal::derive(move || {
        picked.with(Option::is_some) && !reason.with(|r| r.trim().is_empty())
    });
    let add_now = Callback::new(move |_| {
        if let Some(p) = picked.get_untracked()
            && can_add.get_untracked()
        {
            on_save.run((p.id, true, reason.get_untracked().trim().to_string()));
        }
    });
    let change_title = Signal::derive(move || changing.get().map(|n| n.name).unwrap_or_default());
    let change_now = Callback::new(move |_| {
        if let Some(n) = changing.get_untracked() {
            let on = still_on.get_untracked();
            if on {
                change_open.set(false);
                return;
            }
            on_save.run((n.id, on, n.reason.unwrap_or_default()));
        }
    });

    let results = move || {
        let chosen = picked.get().map(|p| p.id);
        finder
            .found
            .get()
            .into_iter()
            .map(|p| {
                let on = chosen.as_deref() == Some(p.id.as_str());
                let p2 = p.clone();
                view! {
                    <button type="button" class="np-found" class:np-found-on=on aria-pressed=if on { "true" } else { "false" }
                        on:click=move |_| picked.set(Some(p2.clone()))>
                        <span class="t-body-strong">{p.name.clone()}</span>
                        {p.username.clone().map(|u| view! { <span class="t-caption np-found-user">{format!("\u{2066}@{u}\u{2069}")}</span> })}
                    </button>
                }
            })
            .collect_view()
    };
    let find_part = move || {
        view! {
            <div class="np-find">
                <label class="field">
                    <span class="field-label t-label">{tr("np-person")}</span>
                    <div class="field-box search">
                        <IconView icon=Icon::At size=20 />
                        <input class="field-input t-body" type="search" autocomplete="off"
                            aria-label=move || t(ui.lang.get(), "np-person", None)
                            prop:value=move || finder.words.get()
                            on:input=move |ev| { picked.set(None); finder.words.set(event_target_value(&ev)) } />
                    </div>
                </label>
                {move || (!finder.found.with(Vec::is_empty)).then(|| view! { <div class="np-results">{results}</div> })}
                <p class="t-caption np-help">{tr("np-find-help")}</p>
            </div>
        }
    };
    let reason_part = move || {
        view! { <TextField label=tr("np-reason") value=reason autocomplete="off" /> }
    };
    // Phone: find first, then the reason; PC: both at once.
    let add_body = move || {
        if !phone {
            return view! { {find_part()} {reason_part()} }.into_any();
        }
        if picked.with(Option::is_some) {
            reason_part().into_any()
        } else {
            find_part().into_any()
        }
    };
    let add_actions = move || {
        let shows = !phone || picked.with(Option::is_some);
        shows.then(|| {
            view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| add_open.set(false)) />
                <Button label=tr("np-save") busy=busy disabled=Signal::derive(move || !can_add.get()) on_click=add_now />
            }
        })
    };

    let list = move || {
        let lang = ui.lang.get();
        match state.get() {
            NoPostsState::Loading => view! {
                <div class="np-list">{(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            NoPostsState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "np-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            NoPostsState::Ready(list) if list.is_empty() => view! {
                <div class="state-block">
                    <IconView icon=Icon::Media size=32 />
                    <h2 class="t-headline">{t(lang, "np-nobody", None)}</h2>
                </div>
            }
            .into_any(),
            NoPostsState::Ready(list) => {
                let rows = list
                    .into_iter()
                    .map(|n| {
                        let line = row_line(lang, &n);
                        let name = n.name.clone();
                        let n2 = n.clone();
                        view! {
                            <button type="button" class="np-row"
                                on:click=move |_| { still_on.set(true); changing.set(Some(n2.clone())); change_open.set(true) }>
                                <span class="np-row-text">
                                    <span class="t-body-strong np-row-name">{name}</span>
                                    {(!line.is_empty()).then(|| view! { <span class="t-caption np-row-line">{line}</span> })}
                                </span>
                                <IconView icon=Icon::More size=20 />
                            </button>
                        }
                    })
                    .collect_view();
                view! { <div class="np-list">{rows}</div> }.into_any()
            }
        }
    };

    let banner = move || {
        let lang = ui.lang.get();
        note.get().map(|n| match n {
            NoPostsNote::Added(name) => {
                let mut a = FluentArgs::new();
                a.set("name", name);
                view! {
                    <p class="form-message form-message-success t-label-regular" role="status">
                        <IconView icon=Icon::Check size=18 /><span>{t(lang, "np-added", Some(&a))}</span>
                    </p>
                }
                .into_any()
            }
            NoPostsNote::Failed(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <p class="form-message form-message-error t-label-regular" role="alert">
                        <IconView icon=Icon::Alert size=18 /><span>{t(lang, "np-failed", Some(&a))}</span>
                    </p>
                }
                .into_any()
            }
        })
    };
    let add_button = move || {
        view! { <Button label=tr("np-add") on_click=Callback::new(move |_| add_open.set(true)) /> }
    };
    let ready = move || matches!(state.get(), NoPostsState::Ready(_));

    view! {
        <div class="np" class:np-phone=phone>
            {on_back.map(|cb| view! {
                <nav class="auth-nav give-nav">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                </nav>
            })}
            <div class="np-head">
                <h1 class=if phone { "t-large-title np-title" } else { "t-title np-title" }>{tr("np-title")}</h1>
                {move || (!phone && ready()).then(add_button)}
            </div>
            {banner}
            {list}
            {move || (phone && ready()).then(|| view! { <div class="np-bar">{add_button()}</div> })}
            <Sheet open=add_open title=add_title form=true wide=true
                actions=Box::new(move || view! { {add_actions} }.into_any())>
                {add_body}
            </Sheet>
            <Sheet open=change_open title=change_title form=true wide=true
                actions=Box::new(move || view! {
                    {move || opens_pages.then(|| {
                        let open_label = Signal::derive(move || {
                            let mut a = FluentArgs::new();
                            a.set("name", changing.get().map(|n| n.name.split_whitespace().next().unwrap_or_default().to_string()).unwrap_or_default());
                            t(ui.lang.get(), "np-open-page", Some(&a))
                        });
                        view! {
                            <Button label=open_label kind=ButtonKind::Quiet
                                on_click=Callback::new(move |_| if let Some(n) = changing.get_untracked() { change_open.set(false); on_open_page.run(n.id) }) />
                        }
                    })}
                    <Button label=tr("np-save") busy=busy on_click=change_now />
                }.into_any())>
                <div class="np-switch">
                    <div class="row">
                        <span class="row-text"><span class="row-title t-body">{tr("np-switch")}</span></span>
                        <Switch on=still_on label=tr("np-switch") />
                    </div>
                </div>
                {move || {
                    let line = changing.get().map(|n| set_line(ui.lang.get(), &n)).unwrap_or_default();
                    (!line.is_empty()).then(|| view! { <p class="t-caption np-set">{line}</p> })
                }}
            </Sheet>
        </div>
    }
}

/// Debug page `#np-{full,find,reason,added,change,error,empty,loading}`: Figma's list.
#[cfg(debug_assertions)]
#[component]
pub fn NoPostsPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let list: Vec<NoPosts> = serde_json::from_value(serde_json::json!([
        { "id": "a", "name": "Amina Belkacem", "username": "amina.bk", "reason": "Told the media team during session 2 of Embedded Systems", "set_by": "Rania Saidi", "since": "2026-12-08" },
        { "id": "y", "name": "Yanis Bouzid", "reason": "Email to the club, 3 Nov", "since": "2026-11-03" },
        { "id": "l", "name": "Lina Hamidi", "reason": "Asked at Roboko 2026", "since": "2026-11-21" },
        { "id": "o", "name": "Omar Bensaid", "reason": "Email to the club, 12 Oct", "since": "2026-10-12" }
    ]))
    .unwrap_or_default();
    let st = match state.as_str() {
        "loading" => NoPostsState::Loading,
        "empty" => NoPostsState::Ready(Vec::new()),
        _ => NoPostsState::Ready(list),
    };
    let st = StoredValue::new(st);
    let start: Option<&'static str> = match state.as_str() {
        "find" => Some("find"),
        "reason" => Some("reason"),
        "change" => Some("change"),
        _ => None,
    };
    let note = match state.as_str() {
        "added" => Some(NoPostsNote::Added("Meriem Kaci".into())),
        "error" => Some(NoPostsNote::Failed("D-500".into())),
        _ => None,
    };
    let note = StoredValue::new(note);
    let pc = use_pc();
    let screen = move |phone: bool| {
        let finder = Finder::new();
        if matches!(start, Some("find" | "reason")) {
            finder.words.set("mer".into());
            finder.found.set(vec![FoundPerson {
                id: "m".into(),
                name: "Meriem Kaci".into(),
                username: Some("meriem.k".into()),
            }]);
        }
        let n = RwSignal::new(note.get_value());
        match start {
            Some(s) => view! {
                <NoPostsScreen state=st.get_value() note=n finder=finder phone=phone opens_pages=true
                    busy=false on_save=Callback::new(|_| ()) on_open_page=Callback::new(|_| ())
                    on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) start=s />
            }
            .into_any(),
            None => view! {
                <NoPostsScreen state=st.get_value() note=n finder=finder phone=phone opens_pages=true
                    busy=false on_save=Callback::new(|_| ()) on_open_page=Callback::new(|_| ())
                    on_retry=Callback::new(|_| ()) on_back=Callback::new(|_| ()) />
            }
            .into_any(),
        }
    };
    let screen = StoredValue::new(screen);
    view! {
        <Show when=move || pc.get() fallback=move || screen.with_value(|s| s(true))>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("media")>
                {screen.with_value(|s| s(false))}
            </PcShell>
        </Show>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn a_row_says_why_and_since_when() {
        let n = NoPosts {
            id: "a".into(),
            name: "Amina Belkacem".into(),
            username: None,
            reason: Some("Email to the club, 3 Nov".into()),
            set_by: Some("Rania Saidi".into()),
            since: Some("2026-11-03".into()),
        };
        assert_eq!(
            plain(row_line(Lang::En, &n)),
            "Email to the club, 3 Nov. Since Tue 3 Nov"
        );
        assert_eq!(
            plain(set_line(Lang::En, &n)),
            "Email to the club, 3 Nov. Set by Rania Saidi, Tue 3 Nov"
        );
    }
}
