//! P0.48 Handover (R136 direction A): the board titles down the copper trace, next year's
//! holder for each, handed over on a date. PC (408:177774): the titles in a 520 column
//! (24 in), the button at its foot; the title being chosen in the raised panel beside it
//! ("Treasurer next year", "Now: Yanis Amrani", the search, the people). Phone
//! (408:177283): the same column, the button in a bar at the bottom; choosing is a sheet
//! (408:177330). A via is filled once someone is chosen, open until then.
//! States: 5 of 5 chosen (408:177397), confirm (408:177455), set for 1 Jul (408:177520),
//! done (408:177583), person left the club (408:177646), not saved (408:177710).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::handover::{Handover, HandoverPerson, HandoverTitle};
use wameedh_supa::people::Person;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Sheet, SkeletonRow, StateBlock,
    TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::past_years::{YearMessage, lowercase_first};
use crate::screens::people::{first_title, title_name};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HandoverState {
    Loading,
    Error(String),
    Ready(Handover),
}

/// "Wed 1 Jul".
pub fn day_with_weekday(lang: Lang, iso: &str) -> String {
    Day::parse(iso)
        .map(|d| d.short_with_weekday(lang))
        .unwrap_or_else(|| iso.to_string())
}

/// "1 Jul".
pub fn day_short(lang: Lang, iso: &str) -> String {
    Day::parse(iso)
        .map(|d| {
            let f = d.format(lang);
            f.strip_suffix(&format!(" {}", d.year))
                .unwrap_or(&f)
                .to_string()
        })
        .unwrap_or_else(|| iso.to_string())
}

/// "Abdallah Attia and Nour Hamidi".
fn names(lang: Lang, people: &[HandoverPerson]) -> String {
    let all: Vec<&str> = people.iter().map(|p| p.full_name.as_str()).collect();
    match all.as_slice() {
        [] => String::new(),
        [one] => (*one).to_string(),
        [rest @ .., last] => {
            let mut a = FluentArgs::new();
            a.set("first", rest.join(", "));
            a.set("last", (*last).to_string());
            t(lang, "handover-and", Some(&a))
        }
    }
}

/// The line under a title: "Abdallah Attia to Meriem Kaci", or who holds it now.
pub fn title_line(lang: Lang, x: &HandoverTitle) -> String {
    let now = names(lang, &x.now);
    let mut a = FluentArgs::new();
    a.set("now", now.clone());
    match (&x.next, now.is_empty()) {
        (Some(n), false) => {
            a.set("next", n.full_name.clone());
            t(lang, "handover-to", Some(&a))
        }
        (Some(n), true) => {
            a.set("next", n.full_name.clone());
            t(lang, "handover-new", Some(&a))
        }
        (None, false) => now,
        (None, true) => t(lang, "handover-nobody", None),
    }
}

fn name_of(lang: Lang, x: &HandoverTitle) -> String {
    title_name(lang, x.builtin.as_deref(), &x.name)
}

#[component]
pub fn HandoverScreen(
    #[prop(into)] state: Signal<HandoverState>,
    #[prop(into)] message: Signal<Option<YearMessage>>,
    #[prop(into)] people: Signal<Vec<Person>>,
    #[prop(into)] busy: Signal<bool>,
    /// (title, person).
    on_choose: Callback<(String, String)>,
    on_set: Callback<()>,
    on_cancel: Callback<()>,
    /// Opens Past years on the year just handed over.
    on_open_past: Callback<i32>,
    on_retry: Callback<()>,
    phone: bool,
    #[prop(optional)] on_back: Option<Callback<()>>,
    /// The debug pages: "choose" opens the first title to choose, "confirm" the confirm.
    #[prop(optional)]
    open_now: Option<&'static str>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ready = move || match state.get() {
        HandoverState::Ready(h) => Some(h),
        _ => None,
    };
    // The title being chosen (PC: the panel; phone: the sheet).
    let choosing = RwSignal::new(None::<String>);
    let sheet_open = RwSignal::new(false);
    let confirm_open = RwSignal::new(open_now == Some("confirm"));
    let query = RwSignal::new(if open_now == Some("choose") {
        "Bil".to_string()
    } else {
        String::new()
    });
    // PC opens on the first title still to choose.
    Effect::new(move |_| {
        if choosing.with_untracked(Option::is_some) {
            return;
        }
        if let Some(h) = ready()
            && h.done_at.is_none()
            && let Some(x) = h.titles.iter().find(|x| !x.chosen())
            && (!phone || open_now == Some("choose"))
        {
            choosing.set(Some(x.title.clone()));
            if phone {
                sheet_open.set(true);
            }
        }
    });
    let choose = move |title: String| {
        query.set(String::new());
        choosing.set(Some(title));
        if phone {
            sheet_open.set(true);
        }
    };
    let chosen_title = Memo::new(move |_| {
        let id = choosing.get()?;
        ready()?.titles.into_iter().find(|x| x.title == id)
    });

    let banner = move || {
        let lang = ui.lang.get();
        let h = ready()?;
        if let Some(m) = message.get() {
            return Some(m);
        }
        if h.done_at.is_some() {
            let mut a = FluentArgs::new();
            a.set("year", (h.year - 1).to_string());
            return Some(YearMessage {
                ok: true,
                text: t(lang, "handover-done", Some(&a)),
            });
        }
        h.titles.iter().find_map(|x| {
            let n = x.next.as_ref()?;
            let on = n.left_on.as_deref()?;
            let mut a = FluentArgs::new();
            a.set("name", n.full_name.clone());
            a.set("day", day_with_weekday(lang, on));
            let title = name_of(lang, x);
            a.set(
                "title",
                if lang == Lang::Ar {
                    title
                } else {
                    lowercase_first(&title)
                },
            );
            Some(YearMessage {
                ok: false,
                text: t(lang, "handover-left", Some(&a)),
            })
        })
    };
    let banner_view = move || {
        banner().map(|m| {
            view! {
                <p class="form-message t-label-regular handover-message" class:form-message-success=m.ok
                    class:form-message-error=!m.ok role=if m.ok { "status" } else { "alert" }>
                    <IconView icon=if m.ok { Icon::Check } else { Icon::Alert } size=18 />
                    <span>{m.text.clone()}</span>
                </p>
            }
        })
    };

    let head = move || {
        let lang = ui.lang.get();
        let h = ready()?;
        let mut a = FluentArgs::new();
        a.set("year", h.year.to_string());
        let title = t(lang, "handover-title", Some(&a));
        let mut a = FluentArgs::new();
        a.set("day", day_with_weekday(lang, &h.on_day));
        a.set("n", h.titles.iter().filter(|x| x.chosen()).count());
        a.set("all", h.titles.len());
        let line = if h.done_at.is_some() {
            t(lang, "handover-handed", Some(&a))
        } else {
            t(lang, "handover-lead", Some(&a))
        };
        Some(view! {
            <h1 class="t-large-title handover-h1">{title}</h1>
            <p class="t-body handover-lead">{line}</p>
        })
    };

    let rows = move || {
        let lang = ui.lang.get();
        match state.get() {
            HandoverState::Loading => view! {
                <div class="powers-skeleton">{(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any(),
            HandoverState::Error(code) => {
                let mut a = FluentArgs::new();
                a.set("code", code);
                view! {
                    <StateBlock icon=Icon::Alert title=t(lang, "handover-error", None)
                        body=t(lang, "server-error", Some(&a))
                        action=Box::new(move || view! {
                            <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                        }.into_any()) />
                }
                .into_any()
            }
            HandoverState::Ready(h) => {
                let done = h.done_at.is_some();
                let last = h.titles.len().saturating_sub(1);
                let items = h
                    .titles
                    .into_iter()
                    .enumerate()
                    .map(|(i, x)| {
                        let open = !x.chosen() && !done;
                        let ask = open && x.next.is_none();
                        let line = title_line(lang, &x);
                        let name = name_of(lang, &x);
                        let id = x.title.clone();
                        let body = view! {
                            <span class="t-headline handover-name">{name}</span>
                            <span class="t-body handover-line">{line}</span>
                            {ask.then(|| view! { <span class="t-label handover-choose">{t(lang, "handover-choose", None)}</span> })}
                        };
                        let body = if done {
                            view! { <div class="handover-body">{body}</div> }.into_any()
                        } else {
                            let id2 = id.clone();
                            view! {
                                <button type="button" class="handover-body"
                                    class:handover-picked=move || !phone && choosing.get().as_deref() == Some(id2.as_str())
                                    on:click=move |_| choose(id.clone())>{body}</button>
                            }
                            .into_any()
                        };
                        view! {
                            <li class="handover-row">
                                <span class="handover-rail" aria-hidden="true">
                                    <span class="handover-via" class:handover-via-open=open></span>
                                    {(i < last).then(|| view! { <span class="handover-trace"></span> })}
                                </span>
                                {body}
                            </li>
                        }
                    })
                    .collect_view();
                view! { <ol class="handover-rows">{items}</ol> }.into_any()
            }
        }
    };

    // The people who match what's typed.
    let results = move || {
        let lang = ui.lang.get();
        let q = query.with(|v| v.trim().to_lowercase());
        let x = chosen_title.get()?;
        if q.chars().count() < 2 {
            return None;
        }
        let found: Vec<Person> = people.with(|ps| {
            ps.iter()
                .filter(|p| !p.closed)
                .filter(|p| {
                    p.full_name.to_lowercase().contains(&q)
                        || p.username
                            .as_deref()
                            .is_some_and(|u| u.to_lowercase().contains(&q))
                })
                .take(6)
                .cloned()
                .collect()
        });
        let sep = if lang == Lang::Ar { "، " } else { ", " };
        let items = found
            .into_iter()
            .map(|p| {
                let caption: Vec<String> = first_title(lang, &p).into_iter().chain(p.level.clone()).collect();
                let (title, person) = (x.title.clone(), p.id.clone());
                view! {
                    <ListRow title=p.full_name.clone() caption=Signal::stored(caption.join(sep)) end=RowEnd::Chevron
                        on_click=Callback::new(move |_| {
                            sheet_open.set(false);
                            query.set(String::new());
                            on_choose.run((title.clone(), person.clone()));
                        }) />
                }
            })
            .collect_view();
        Some(view! { <ListCard>{items}</ListCard> })
    };
    let chooser_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set(
            "title",
            chosen_title
                .get()
                .map(|x| name_of(lang, &x))
                .unwrap_or_default(),
        );
        t(lang, "handover-next-year", Some(&a))
    });
    let chooser = move || {
        view! {
            <div class="handover-find">
                <TextField label=tr("handover-find") value=query autocomplete="off" />
            </div>
            {results}
        }
    };

    let action = move || {
        let lang = ui.lang.get();
        let h = ready()?;
        let mut a = FluentArgs::new();
        a.set("day", day_short(lang, &h.on_day));
        Some(if h.done_at.is_some() {
            let y = h.year - 1;
            view! {
                <Button label=t(lang, "handover-open-past", None) kind=ButtonKind::Secondary
                    on_click=Callback::new(move |_| on_open_past.run(y)) />
            }
            .into_any()
        } else if h.set {
            view! {
                <Button label=t(lang, "handover-cancel", None) kind=ButtonKind::Secondary busy=busy on_click=on_cancel />
            }
            .into_any()
        } else {
            let all = h.titles.iter().all(HandoverTitle::chosen);
            view! {
                <Button label=t(lang, "handover-on", Some(&a)) disabled=!all busy=busy
                    on_click=Callback::new(move |_| confirm_open.set(true)) />
            }
            .into_any()
        })
    };

    let confirm_title = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set(
            "day",
            ready()
                .map(|h| day_with_weekday(lang, &h.on_day))
                .unwrap_or_default(),
        );
        t(lang, "handover-confirm", Some(&a))
    });
    let confirm_body = Signal::derive(move || {
        let lang = ui.lang.get();
        let Some(h) = ready() else {
            return String::new();
        };
        let mut leaving: Vec<&str> = h
            .titles
            .iter()
            .flat_map(|x| x.now.iter().map(|p| p.id.as_str()))
            .collect();
        leaving.sort_unstable();
        leaving.dedup();
        let mut a = FluentArgs::new();
        a.set("n", h.titles.len());
        a.set("out", leaving.len());
        t(lang, "handover-confirm-body", Some(&a))
    });
    let confirm_label = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set(
            "day",
            ready()
                .map(|h| day_short(lang, &h.on_day))
                .unwrap_or_default(),
        );
        t(lang, "handover-on", Some(&a))
    });

    let side = move || {
        let lang = ui.lang.get();
        let x = chosen_title.get()?;
        if ready()?.done_at.is_some() {
            return None;
        }
        let now = names(lang, &x.now);
        let mut a = FluentArgs::new();
        a.set("names", now.clone());
        Some(view! {
            <h2 class="t-title handover-side-title">{chooser_title}</h2>
            {(!now.is_empty()).then(|| view! { <p class="t-body handover-now">{t(lang, "handover-now", Some(&a))}</p> })}
            {chooser}
        })
    };

    view! {
        <div class="handover" class:handover-phone=phone>
            <div class="handover-main">
                {on_back.filter(|_| phone).map(|cb| view! {
                    <nav class="auth-nav give-nav">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=cb />
                    </nav>
                })}
                {banner_view}
                {head}
                {rows}
                <div class="handover-actions">{action}</div>
            </div>
            {(!phone).then(|| view! { <aside class="handover-side">{side}</aside> })}
            <Sheet open=sheet_open title=chooser_title form=true>
                {chooser}
            </Sheet>
            <Sheet open=confirm_open title=confirm_title body=confirm_body confirm_dialog=true
                actions=Box::new(move || view! {
                    <Button label=confirm_label busy=busy on_click=Callback::new(move |_| { confirm_open.set(false); on_set.run(()) }) />
                    <Button label=tr("handover-not-now") kind=ButtonKind::Quiet on_click=Callback::new(move |_| confirm_open.set(false)) />
                }.into_any()) />
        </div>
    }
}

/// Debug page `#handover-{full,choose,all,confirm,set,done,left,notsaved}`: Figma's
/// Handover 2027 (408:177283 to 408:177774).
#[cfg(debug_assertions)]
#[component]
pub fn HandoverPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, Tool, use_pc};
    let p = |id: &str, name: &str| serde_json::json!({ "id": id, "full_name": name });
    let all = matches!(
        state.as_str(),
        "all" | "confirm" | "set" | "done" | "notsaved"
    );
    let left = state == "left";
    let titles = serde_json::json!([
        { "title": "t1", "name": "President", "builtin": "president", "now": [p("a", "Abdallah Attia")], "next": p("b", "Meriem Kaci") },
        { "title": "t2", "name": "Vice president", "builtin": "vice_president", "now": [p("b", "Meriem Kaci")],
          "next": if left { serde_json::json!({ "id": "c", "full_name": "Hana Bouzid", "left_on": "2027-06-15" }) } else { p("c", "Hana Bouzid") } },
        { "title": "t3", "name": "Treasurer", "now": [p("d", "Yanis Amrani")], "next": if all { p("e", "Bilal Haddad") } else { serde_json::Value::Null } },
        { "title": "t4", "name": "Head of media", "builtin": "head_of_media", "now": [p("f", "Amina Belkacem")], "next": p("g", "Rania Saidi") },
        { "title": "t5", "name": "Head of projects", "builtin": "head_of_projects", "now": [p("h", "Mehdi Saadi")], "next": p("i", "Lina Haddad") }
    ]);
    let h: Handover = serde_json::from_value(serde_json::json!({
        "year": 2027, "on_day": "2027-07-01", "set": state == "set",
        "done_at": if state == "done" { serde_json::json!("2027-07-01T00:00:00Z") } else { serde_json::Value::Null },
        "titles": titles
    }))
    .unwrap();
    let people: Vec<Person> = serde_json::from_value(serde_json::json!([
        { "id": "e", "full_name": "Bilal Haddad", "level": "L3", "since": "2025-10-01", "titles": [{ "name": "Projects team" }] },
        { "id": "j", "full_name": "Bilal Ouali", "level": "L2", "since": "2025-10-01", "titles": [{ "name": "Media team" }] }
    ]))
    .unwrap();
    let msg = match state.as_str() {
        "set" => Some(YearMessage { ok: true, text: "Set for Wed 1 Jul, 00:00. The 10 people concerned were told.".into() }),
        "notsaved" => Some(YearMessage { ok: false, text: "Not set: the club\u{2019}s server didn\u{2019}t answer. Your choices are kept; try again. Error D-503".into() }),
        _ => None,
    };
    let open_now = match state.as_str() {
        "choose" => Some("choose"),
        // On PC the full state is Figma's: the chooser beside, "Bil" typed.
        "full" if use_pc().get_untracked() => Some("choose"),
        "confirm" => Some("confirm"),
        _ => None,
    };
    let (h, msg, people) = (
        StoredValue::new(h),
        StoredValue::new(msg),
        StoredValue::new(people),
    );
    let screen = move |phone: bool| {
        let st = Signal::stored(HandoverState::Ready(h.get_value()));
        match open_now {
            Some(o) => view! {
                <HandoverScreen state=st message=Signal::stored(msg.get_value()) people=Signal::stored(people.get_value())
                    busy=Signal::stored(false) on_choose=Callback::new(|_| ()) on_set=Callback::new(|_| ())
                    on_cancel=Callback::new(|_| ()) on_open_past=Callback::new(|_| ()) on_retry=Callback::new(|_| ())
                    phone=phone on_back=Callback::new(|_| ()) open_now=o />
            }
            .into_any(),
            None => view! {
                <HandoverScreen state=st message=Signal::stored(msg.get_value()) people=Signal::stored(people.get_value())
                    busy=Signal::stored(false) on_choose=Callback::new(|_| ()) on_set=Callback::new(|_| ())
                    on_cancel=Callback::new(|_| ()) on_open_past=Callback::new(|_| ()) on_retry=Callback::new(|_| ())
                    phone=phone on_back=Callback::new(|_| ()) />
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
    fn lines_on_the_trace() {
        let p = |n: &str| HandoverPerson {
            id: n.into(),
            full_name: n.into(),
            left_on: None,
        };
        let x = HandoverTitle {
            now: vec![p("Abdallah Attia")],
            next: Some(p("Meriem Kaci")),
            ..HandoverTitle::default()
        };
        assert_eq!(
            title_line(Lang::En, &x).replace(['\u{2068}', '\u{2069}'], ""),
            "Abdallah Attia to Meriem Kaci"
        );
        let y = HandoverTitle {
            now: vec![p("Yanis Amrani")],
            ..HandoverTitle::default()
        };
        assert_eq!(title_line(Lang::En, &y), "Yanis Amrani");
        assert_eq!(day_with_weekday(Lang::En, "2027-07-01"), "Thu 1 Jul");
        assert_eq!(day_short(Lang::En, "2027-07-01"), "1 Jul");
    }
}
