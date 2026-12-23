//! P1.12 "Send as a ticket" (840:1607, 840:1833, 840:2091, 840:2338; phone 840:2588,
//! 840:2684, 840:2812): a missing part goes to the people who can fill it, picked by hand
//! (abdallah, 16 Dec). Once sent, the part says who has it; the sheet sends it again or
//! changes who. Send all tickets sends every part nobody has yet to everyone who can.
//!
//! 23 Dec (abdallah): a ticket goes to anyone with an account too, found by name; without
//! the power, it lets them edit that part of that workshop and nothing else (903:154262,
//! 903:154526; phone 903:154784, 903:154918). And Workshop management sends a draft's
//! tickets from its list: its missing parts and who has each (904:96584, phone 904:96777).
//! Send to someone else is on a ticket already sent too: whoever has it keeps it.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::workshops::PartTicket;

use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Sheet};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::no_posts::Finder;
use crate::screens::people::title_name;
use crate::screens::tagging::PersonSearch;
use wameedh_supa::people::FoundPerson;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TicketSheet {
    /// Who to send this part to.
    Pick(String),
    /// Who has it.
    Sent(String),
    All,
    /// A draft's missing parts, from Workshop management.
    Parts,
}

#[derive(Clone, Copy)]
pub struct TicketsForm {
    /// The missing parts; empty until read, and for someone who only looks.
    pub parts: RwSignal<Vec<PartTicket>>,
    pub sheet: RwSignal<TicketSheet>,
    pub open: RwSignal<bool>,
    pub picked: RwSignal<Vec<String>>,
    /// People without the power, found by name (id and name).
    pub others: RwSignal<Vec<(String, String)>>,
    /// The search for someone else is open.
    pub adding: RwSignal<bool>,
    pub finder: Finder,
    /// Opened from the list of drafts: the draft's name, and where each sheet goes back to.
    pub draft: RwSignal<Option<String>>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl TicketsForm {
    pub fn new() -> Self {
        Self {
            parts: RwSignal::new(Vec::new()),
            sheet: RwSignal::new(TicketSheet::All),
            open: RwSignal::new(false),
            picked: RwSignal::new(Vec::new()),
            others: RwSignal::new(Vec::new()),
            adding: RwSignal::new(false),
            finder: Finder::new(),
            draft: RwSignal::new(None),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn part(&self, key: &str) -> Option<PartTicket> {
        self.parts
            .with(|l| l.iter().find(|p| p.part == key).cloned())
    }

    fn show(&self, sheet: TicketSheet) {
        // None ticked at first; Change who starts from those who have it.
        let part = match &sheet {
            TicketSheet::Pick(key) => untrack(|| self.part(key)).unwrap_or_default(),
            _ => PartTicket::default(),
        };
        self.picked
            .set(part.sent.iter().map(|s| s.id.clone()).collect());
        // Whoever has it without the power stays in the list.
        self.others.set(
            part.sent
                .iter()
                .filter(|s| !part.people.iter().any(|x| x.id == s.id))
                .map(|s| (s.id.clone(), s.name.clone()))
                .collect(),
        );
        self.adding.set(false);
        self.finder.words.set(String::new());
        self.finder.found.set(Vec::new());
        self.finder.none.set(false);
        self.failed.set(None);
        self.sheet.set(sheet);
        self.open.set(true);
    }

    /// Workshop management's Send tickets: this draft's missing parts.
    pub fn open_draft(&self, name: String) {
        self.parts.set(Vec::new());
        self.draft.set(Some(name));
        self.show(TicketSheet::Parts);
    }

    /// Sent: back to the draft's parts, or closed.
    pub fn sent(&self) {
        if self.draft.with_untracked(Option::is_some) {
            self.show(TicketSheet::Parts);
        } else {
            self.open.set(false);
        }
    }

    /// The parts Send all tickets would send: nobody has them, somebody can fill them.
    fn left(&self) -> Vec<PartTicket> {
        self.parts.with(|l| {
            l.iter()
                .filter(|p| p.sent.is_empty() && !p.people.is_empty())
                .cloned()
                .collect()
        })
    }
}

/// "Lina Kaci", "Lina Kaci and Sara Meziane", "Lina Kaci and 2 others".
fn names(lang: Lang, p: &PartTicket) -> String {
    let all: Vec<String> = p.sent.iter().map(|s| s.name.clone()).collect();
    some_names(lang, &all)
}

fn some_names(lang: Lang, all: &[String]) -> String {
    let first = all.first().cloned().unwrap_or_default();
    let mut a = FluentArgs::new();
    a.set("name", first.clone());
    match all {
        [_, two] => {
            a.set("other", two.clone());
            t(lang, "wt-two", Some(&a))
        }
        [_, _, _, ..] => {
            a.set("n", all.len() - 1);
            t(lang, "wt-more", Some(&a))
        }
        _ => first,
    }
}

fn day(lang: Lang, at: &str) -> String {
    Day::parse(at)
        .map(|d| d.short_with_weekday(lang))
        .unwrap_or_default()
}

/// The part's caption once sent: "Missing. Lina Kaci has the ticket since Fri 4 Dec".
pub fn sent_line(lang: Lang, p: &PartTicket) -> Option<String> {
    let at = p.sent.iter().map(|s| s.at.as_str()).max()?;
    let mut a = FluentArgs::new();
    a.set("who", names(lang, p));
    a.set("n", p.sent.len());
    a.set("day", day(lang, at));
    Some(t(lang, "wt-has", Some(&a)))
}

/// The quiet line under a missing part.
#[component]
pub fn PartAction(form: TicketsForm, part: &'static str) -> impl IntoView {
    let ui = expect_context::<Ui>();
    move || {
        let lang = ui.lang.get();
        let p = form.part(part)?;
        let sent = !p.sent.is_empty();
        let mut a = FluentArgs::new();
        a.set("part", t(lang, &format!("we-part-{part}"), None));
        let (words, named) = if sent {
            ("wt-again-or-change", "wt-ticket-of")
        } else {
            ("wt-send-as", "wt-title")
        };
        Some(view! {
            <button type="button" class="we-part-action t-label-regular"
                aria-label=format!("{}, {}", t(lang, words, None), t(lang, named, Some(&a)))
                on:click=move |_| form.show(if sent {
                    TicketSheet::Sent(part.into())
                } else {
                    TicketSheet::Pick(part.into())
                })>
                {t(lang, words, None)}
            </button>
        })
    }
}

/// "Send all tickets", under the parts, when two or more have nobody yet.
#[component]
pub fn SendAll(form: TicketsForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let several = Memo::new(move |_| form.left().len() > 1);
    view! {
        <Show when=move || several.get()>
            <div class="we-send-all">
                <Button label=Signal::derive(move || t(ui.lang.get(), "wt-all", None)) kind=ButtonKind::Quiet
                    on_click=Callback::new(move |_| form.show(TicketSheet::All)) />
            </div>
        </Show>
    }
}

/// What a sheet sends: each part and its people.
pub type Tickets = Vec<(String, Vec<String>)>;

#[component]
pub fn TicketsSheet(form: TicketsForm, on_send: Callback<Tickets>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let part_name = move |key: &str| t(ui.lang.get(), &format!("we-part-{key}"), None);
    let title = Signal::derive(move || {
        let mut a = FluentArgs::new();
        let key = match form.sheet.get() {
            TicketSheet::Pick(p) => {
                a.set("part", part_name(&p));
                "wt-title"
            }
            TicketSheet::Sent(p) => {
                a.set("part", part_name(&p));
                "wt-ticket-of"
            }
            TicketSheet::All => {
                a.set("n", form.left().len());
                "wt-all-title"
            }
            TicketSheet::Parts => {
                a.set("name", form.draft.get().unwrap_or_default());
                "wt-parts-title"
            }
        };
        t(ui.lang.get(), key, Some(&a))
    });
    let person = move |id: String, name: String, title: Option<String>| {
        let id2 = id.clone();
        view! {
            <label class="wt-person">
                <input type="checkbox" class="check-input"
                    prop:checked=move || form.picked.with(|l| l.contains(&id))
                    on:change=move |ev| {
                        let on = event_target_checked(&ev);
                        form.picked.update(|l| {
                            l.retain(|p| *p != id2);
                            if on {
                                l.push(id2.clone());
                            }
                        });
                    } />
                <span class="check-box" aria-hidden="true"><IconView icon=Icon::Check size=18 /></span>
                <span class="t-body wt-name">{name}</span>
                <span class="t-body wp-without">{title}</span>
            </label>
        }
    };
    let line = move |name: String, end: String| {
        view! {
            <div class="wp-row">
                <span class="t-body wt-name">{name}</span>
                <span class="t-body wp-without">{end}</span>
            </div>
        }
    };
    let rows = move || {
        let lang = ui.lang.get();
        match form.sheet.get() {
            TicketSheet::Pick(key) => {
                let can = form.part(&key).map(|p| p.people).unwrap_or_default();
                let mut rows = can
                    .into_iter()
                    .map(|x| {
                        let title = x.title.map(|n| title_name(lang, x.builtin.as_deref(), &n));
                        person(x.id, x.name, title)
                    })
                    .collect::<Vec<_>>();
                rows.extend(
                    form.others
                        .get()
                        .into_iter()
                        .map(|(id, name)| person(id, name, Some(t(lang, "wt-part-only", None)))),
                );
                rows.into_any()
            }
            TicketSheet::Parts => form
                .parts
                .get()
                .into_iter()
                .map(|p| {
                    let end = match p.sent.as_slice() {
                        [] => t(lang, "wt-not-sent", None),
                        [one] => one.name.clone(),
                        l => {
                            let mut a = FluentArgs::new();
                            a.set("n", l.len());
                            t(lang, "wt-people", Some(&a))
                        }
                    };
                    let (key, sent) = (p.part.clone(), !p.sent.is_empty());
                    view! {
                        <button type="button" class="wp-row wt-part"
                            on:click=move |_| form.show(if sent {
                                TicketSheet::Sent(key.clone())
                            } else {
                                TicketSheet::Pick(key.clone())
                            })>
                            <span class="t-body wt-name">{part_name(&p.part)}</span>
                            <span class="t-body wp-without">{end}</span>
                        </button>
                    }
                })
                .collect_view()
                .into_any(),
            TicketSheet::Sent(key) => form
                .part(&key)
                .map(|p| p.sent)
                .unwrap_or_default()
                .into_iter()
                .map(|s| {
                    let mut a = FluentArgs::new();
                    a.set("day", day(lang, &s.at));
                    line(s.name, t(lang, "wt-sent", Some(&a)))
                })
                .collect_view()
                .into_any(),
            TicketSheet::All => form
                .left()
                .into_iter()
                .map(|p| {
                    let mut a = FluentArgs::new();
                    a.set("n", p.people.len());
                    line(part_name(&p.part), t(lang, "wt-people", Some(&a)))
                })
                .collect_view()
                .into_any(),
        }
    };
    // Nobody else holds the power that fills the part: the search is there from the start.
    let nobody = Memo::new(move |_| match form.sheet.get() {
        TicketSheet::Pick(key) => {
            form.others.with(Vec::is_empty) && form.part(&key).is_none_or(|p| p.people.is_empty())
        }
        _ => false,
    });
    let body = move || {
        let lang = ui.lang.get();
        match form.sheet.get() {
            TicketSheet::Pick(_) => {
                let body = t(lang, "wt-body", None);
                let picked = form.picked.get();
                let only: Vec<String> = form
                    .others
                    .get()
                    .into_iter()
                    .filter(|(id, _)| picked.contains(id))
                    .map(|(_, name)| name)
                    .collect();
                if only.is_empty() {
                    return body;
                }
                let mut a = FluentArgs::new();
                a.set("n", only.len());
                a.set("who", some_names(lang, &only));
                format!("{body} {}", t(lang, "wt-only", Some(&a)))
            }
            TicketSheet::Parts => String::new(),
            TicketSheet::Sent(_) => t(lang, "wt-closes", None),
            TicketSheet::All => {
                let mut all: Vec<String> = form
                    .left()
                    .into_iter()
                    .flat_map(|p| p.people)
                    .map(|p| p.id)
                    .collect();
                all.sort();
                all.dedup();
                let mut a = FluentArgs::new();
                a.set("n", all.len());
                t(lang, "wt-all-body", Some(&a))
            }
        }
    };
    let failed = move || {
        form.failed.get().map(|code| {
            let mut a = FluentArgs::new();
            a.set("code", code);
            view! {
                <p class="form-message form-message-error t-label-regular" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "wt-failed", Some(&a))}</span>
                </p>
            }
        })
    };
    let first = Signal::derive(move || {
        let key = match form.sheet.get() {
            TicketSheet::Sent(_) => "wt-change",
            TicketSheet::Parts => "wt-all",
            _ => "give-cancel",
        };
        t(ui.lang.get(), key, None)
    });
    let second = Signal::derive(move || {
        let key = match form.sheet.get() {
            TicketSheet::Sent(_) => "wt-again",
            TicketSheet::Parts => "wt-done",
            _ => "wt-send",
        };
        t(ui.lang.get(), key, None)
    });
    let send = Callback::new(move |_| {
        if form.busy.get_untracked() {
            return;
        }
        on_send.run(match form.sheet.get_untracked() {
            TicketSheet::Pick(key) => vec![(key, form.picked.get_untracked())],
            TicketSheet::Sent(key) => {
                let who =
                    untrack(|| form.part(&key)).map(|p| p.sent.into_iter().map(|s| s.id).collect());
                vec![(key, who.unwrap_or_default())]
            }
            TicketSheet::Parts => {
                form.open.set(false);
                return;
            }
            TicketSheet::All => untrack(|| form.left())
                .into_iter()
                .map(|p| (p.part, p.people.into_iter().map(|x| x.id).collect()))
                .collect(),
        });
    });
    let cannot = Signal::derive(move || {
        form.sheet.with(|s| matches!(s, TicketSheet::Pick(_))) && form.picked.with(Vec::is_empty)
    });
    let picking = Memo::new(move |_| form.sheet.with(|s| matches!(s, TicketSheet::Pick(_))));
    let searching = Memo::new(move |_| picking.get() && (form.adding.get() || nobody.get()));
    let add = Callback::new(move |p: FoundPerson| {
        let can = match form.sheet.get_untracked() {
            TicketSheet::Pick(key) => {
                untrack(|| form.part(&key)).is_some_and(|x| x.people.iter().any(|x| x.id == p.id))
            }
            _ => return,
        };
        form.picked.update(|l| {
            if !l.contains(&p.id) {
                l.push(p.id.clone());
            }
        });
        form.others.update(|l| {
            if !can && !l.iter().any(|(id, _)| *id == p.id) {
                l.push((p.id, p.name));
            }
        });
        form.adding.set(false);
        form.finder.words.set(String::new());
    });
    // All of them at once only when two or more have nobody yet.
    let first_shows =
        move || form.sheet.with(|s| !matches!(s, TicketSheet::Parts)) || form.left().len() > 1;
    view! {
        <Sheet open=form.open title=title form=true wide=true
            actions=Box::new(move || view! {
                <div class="close-actions">
                    <Show when=first_shows>
                        <Button label=first kind=ButtonKind::Quiet on_click=Callback::new(move |_| {
                            match form.sheet.get_untracked() {
                                TicketSheet::Sent(key) => form.show(TicketSheet::Pick(key)),
                                TicketSheet::Parts => form.show(TicketSheet::All),
                                _ if form.draft.with_untracked(Option::is_some) => form.show(TicketSheet::Parts),
                                _ => form.open.set(false),
                            }
                        }) />
                    </Show>
                    <Button label=second busy=form.busy disabled=cannot on_click=send />
                </div>
            }.into_any())>
            <div class="wp wt">
                {failed}
                <Show when=move || !nobody.get()><div class="wp-list wt-list">{rows}</div></Show>
                <Show when=move || searching.get()
                    fallback=move || form.sheet.with(|s| matches!(s, TicketSheet::Pick(_) | TicketSheet::Sent(_))).then(|| view! {
                        <div class="wt-else">
                            <Button label=Signal::derive(move || t(ui.lang.get(), "wt-else", None)) kind=ButtonKind::Quiet
                                on_click=Callback::new(move |_| {
                                    if let TicketSheet::Sent(key) = form.sheet.get_untracked() {
                                        form.show(TicketSheet::Pick(key));
                                    }
                                    form.adding.set(true);
                                }) />
                        </div>
                    })>
                    <PersonSearch finder=form.finder
                        label=Signal::derive(move || t(ui.lang.get(), "wt-someone", None))
                        help=Signal::derive(move || t(ui.lang.get(), "np-find-help", None))
                        free=false open=form.open on_pick=add on_enter=Callback::new(|_| ()) />
                </Show>
                {move || Some(body()).filter(|b| !b.is_empty()).map(|b| view! { <p class="t-body wp-body">{b}</p> })}
            </div>
        </Sheet>
    }
}

/// Figma's people: `#we-tickets`, `#we-ticketpick`, `#we-ticketsent`, `#we-ticketall`,
/// `#we-ticketfailed`, `#we-ticketelse`, `#we-ticketadded`, `#we-ticketnobody`; the draft's
/// sheet is `#wm-tickets`.
#[cfg(debug_assertions)]
pub fn sample(form: &TicketsForm, state: &str) {
    let media = serde_json::json!([
        { "id": "l", "name": "Lina Kaci", "title": "Head of media", "builtin": "head_of_media" },
        { "id": "s", "name": "Sara Meziane", "title": "Media team", "builtin": "media_team" },
        { "id": "y", "name": "Yacine Amrani", "title": "Media team", "builtin": "media_team" }
    ]);
    let learning = serde_json::json!([
        { "id": "m", "name": "Mahdi Haddad", "title": "President", "builtin": "president" },
        { "id": "n", "name": "Nour Saadi", "title": "Learning department", "builtin": "learning" }
    ]);
    let sent = if state == "ticketsent" {
        serde_json::json!([{ "id": "l", "name": "Lina Kaci", "at": "2026-12-04" }])
    } else {
        serde_json::json!([])
    };
    form.parts.set(
        serde_json::from_value(serde_json::json!([
            { "part": "artwork", "people": media, "sent": sent },
            { "part": "form", "people": learning },
            { "part": "content", "people": learning },
            { "part": "instructors", "people": learning }
        ]))
        .unwrap_or_default(),
    );
    match state {
        "ticketpick" | "ticketfailed" => {
            form.show(TicketSheet::Pick("artwork".into()));
            form.picked.set(vec!["l".into()]);
            if state == "ticketfailed" {
                form.failed.set(Some("D-503".into()));
            }
        }
        "ticketsent" => form.show(TicketSheet::Sent("artwork".into())),
        "ticketall" => form.show(TicketSheet::All),
        "ticketelse" | "ticketadded" => {
            form.show(TicketSheet::Pick("artwork".into()));
            form.picked.set(vec!["l".into()]);
            if state == "ticketadded" {
                form.others.set(vec![("k".into(), "Meriem Kaci".into())]);
                form.picked.update(|l| l.push("k".into()));
            } else {
                form.adding.set(true);
                form.finder.words.set("amin".into());
                form.finder.found.set(
                    serde_json::from_value(serde_json::json!([
                        { "id": "a", "name": "Amina Belkacem", "username": "amina.bk" },
                        { "id": "b", "name": "Amine Kaci", "username": "amine.k" }
                    ]))
                    .unwrap_or_default(),
                );
            }
        }
        "ticketnobody" => {
            form.parts.update(|l| l[0].people.clear());
            form.show(TicketSheet::Pick("artwork".into()));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn who_has_it() {
        let p = |n: usize| PartTicket {
            part: "artwork".into(),
            people: vec![],
            sent: ["Lina Kaci", "Sara Meziane", "Yacine Amrani"][..n]
                .iter()
                .map(|x| wameedh_supa::workshops::TicketSent {
                    id: x.to_string(),
                    name: x.to_string(),
                    at: "2026-12-04".into(),
                })
                .collect(),
        };
        let line = |n| sent_line(Lang::En, &p(n)).map(|s| s.replace(['\u{2068}', '\u{2069}'], ""));
        assert_eq!(line(0), None);
        assert_eq!(
            line(1).as_deref(),
            Some("Missing. Lina Kaci has the ticket since Fri 4 Dec")
        );
        assert_eq!(
            line(2).as_deref(),
            Some("Missing. Lina Kaci and Sara Meziane have the ticket since Fri 4 Dec")
        );
        assert_eq!(
            line(3).as_deref(),
            Some("Missing. Lina Kaci and 2 others have the ticket since Fri 4 Dec")
        );
    }
}
