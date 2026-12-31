//! P0.30 People (Figma 33:3516 PC, 33:3758 phone; vision 5, R138). Whoever can see
//! people, or give titles and powers, opens it from Manage. PC: a dense table beside the
//! picked person's inspector (their titles and powers); phone: one list, each row opens
//! the person (P0.31). Search by name and username, and by email, phone or student ID
//! with the people power (view). Two accounts with one student ID sit together, marked
//! (R138).

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::people::{Card, Catalogue, HeldPower, HeldTitle, Person};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, ChoiceMenu, ListCard, ListRow, RowEnd, SearchField, SectionHeader,
    SkeletonRow, StateBlock,
};
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::person::PersonTab;
use crate::screens::shell::{InboxBell, PanelClose};
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};

/// What the list has.
#[derive(Clone, Debug, PartialEq)]
pub enum PeopleState {
    Loading,
    /// The list didn't load (D-500, D-503).
    Error(String),
    /// Opened without the power (from a link): A-403.
    Blocked,
    Ready(Vec<Person>),
}

/// The picked person's inspector.
#[derive(Clone, Debug, PartialEq)]
pub enum CardState {
    Loading,
    Ready(Card),
    /// It didn't load; the person's line still shows.
    Failed,
}

thread_local! {
    /// Moves when the titles' French and Arabic names are read, so what shows one is drawn again.
    static TITLES_NAMED: ArcRwSignal<u32> = ArcRwSignal::new(0);
}

/// A title in the reader's language (`wameedh_words::note::title_name`).
pub fn title_name(lang: Lang, builtin: Option<&str>, name: &str) -> String {
    let _ = TITLES_NAMED.with(|n| n.try_get());
    wameedh_words::note::title_name(lang, builtin, name)
}

/// Reads what the club's titles are called in French and in Arabic. Without an answer their
/// English names show.
pub async fn read_title_names(supa: &wameedh_supa::Supa, session: &wameedh_supa::auth::Session) {
    if let Ok(names) = supa.title_names(session).await {
        wameedh_words::note::keep_title_names(names);
        TITLES_NAMED.with(|n| n.update(|n| *n += 1));
    }
}

/// Anything the app comes with and an admin can rename, in the person's language.
pub(crate) fn builtin_name(lang: Lang, kind: &str, builtin: Option<&str>, name: &str) -> String {
    wameedh_words::builtin_name(|l, key| t(l, key, None), lang, kind, builtin, name)
}

pub(crate) fn first_title(lang: Lang, p: &Person) -> Option<String> {
    p.titles
        .first()
        .map(|tn| title_name(lang, tn.builtin.as_deref(), &tn.name))
}

/// "@amina.bk", isolated left to right so Arabic keeps the @ in front (design-rules 17).
fn handle(p: &Person) -> String {
    p.username
        .as_deref()
        .map(|u| format!("\u{2066}@{u}\u{2069}"))
        .unwrap_or_default()
}

/// "@amina.bk. L3, group 2. Member since October 2025"; with a same-ID pair, the exact
/// day the account was made, to tell the two apart.
pub fn person_line(lang: Lang, p: &Person, exact: bool) -> String {
    let mut parts = Vec::new();
    if p.username.is_some() {
        parts.push(handle(p));
    }
    match (&p.level, &p.group) {
        (Some(l), Some(g)) => {
            let mut a = FluentArgs::new();
            a.set("level", l.clone());
            a.set("group", g.clone());
            parts.push(t(lang, "people-level-group", Some(&a)));
        }
        (Some(l), None) => parts.push(l.clone()),
        _ => {}
    }
    if let Some(d) = Day::parse(&p.since) {
        let mut a = FluentArgs::new();
        if exact {
            a.set("since", d.format_with_weekday(lang));
            parts.push(t(lang, "people-account-since", Some(&a)));
        } else {
            a.set("since", d.month_year(lang));
            parts.push(t(lang, "people-member-since", Some(&a)));
        }
    }
    parts.sentences()
}

/// What a search finds: name and username always; email, phone and student ID only
/// when the database sent them (the people power).
fn matches(p: &Person, q: &str) -> bool {
    if q.is_empty() {
        return true;
    }
    let q = q.to_lowercase();
    let digits: String = q.chars().filter(char::is_ascii_digit).collect();
    let has = |s: &Option<String>| s.as_deref().is_some_and(|v| v.to_lowercase().contains(&q));
    p.full_name.to_lowercase().contains(&q)
        || p.username
            .as_deref()
            .is_some_and(|u| u.to_lowercase().contains(q.trim_start_matches('@')))
        || has(&p.email)
        || has(&p.student_id)
        || (digits.len() >= 3
            && p.phone.as_deref().is_some_and(|ph| {
                let d: String = ph.chars().filter(char::is_ascii_digit).collect();
                // 0550 41… and +213 550 41… find the same number.
                d.contains(&digits) || d.contains(digits.trim_start_matches('0'))
            }))
}

/// One filter: its label, its options, and the picked value ("" is any).
#[derive(Clone, Copy)]
struct Filters {
    title: RwSignal<String>,
    level: RwSignal<String>,
    group: RwSignal<String>,
    inactive: RwSignal<String>,
    same: RwSignal<String>,
}

impl Filters {
    fn new() -> Self {
        Self {
            title: RwSignal::new(String::new()),
            level: RwSignal::new(String::new()),
            group: RwSignal::new(String::new()),
            inactive: RwSignal::new(String::new()),
            same: RwSignal::new(String::new()),
        }
    }
    fn keep(&self, lang: Lang, p: &Person, inactive: &HashSet<String>) -> bool {
        let title = self.title.get();
        let level = self.level.get();
        let group = self.group.get();
        (title.is_empty()
            || p.titles
                .iter()
                .any(|tn| title_name(lang, tn.builtin.as_deref(), &tn.name) == title))
            && (level.is_empty() || p.level.as_deref() == Some(level.as_str()))
            && (group.is_empty() || p.group.as_deref() == Some(group.as_str()))
            && match self.inactive.get().as_str() {
                "only" => p.closed || inactive.contains(&p.id),
                "hide" => !p.closed && !inactive.contains(&p.id),
                _ => true,
            }
            && (self.same.get().is_empty() || !p.same_student_id.is_empty())
    }
}

/// A filter as Figma draws it (a label and a chevron). It opens the choice menu
/// (699:54581, a sheet on a phone 699:55750), "All" first.
#[component]
pub fn Filter(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] options: Signal<Vec<(String, String)>>,
    value: RwSignal<String>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let open = RwSignal::new(false);
    let shown = Signal::derive(move || {
        let v = value.get();
        options
            .get()
            .into_iter()
            .find(|(val, _)| !v.is_empty() && *val == v)
            .map(|(_, l)| l)
            .unwrap_or_else(|| label.get())
    });
    let with_all = Signal::derive(move || {
        let mut v = vec![(String::new(), t(ui.lang.get(), "choice-all", None))];
        v.extend(options.get());
        v
    });
    view! {
        <span class="menu-anchor">
            <button type="button" class="people-filter t-label" class:people-filter-on=move || !value.get().is_empty()
                aria-haspopup="listbox" aria-expanded=move || if open.get() { "true" } else { "false" }
                aria-label=move || format!("{}: {}", label.get(), shown.get())
                on:click=move |_| open.update(|o| *o = !*o)>
                <span>{shown}</span>
                <IconView icon=Icon::ChevronDown size=16 />
            </button>
            <ChoiceMenu title=label options=with_all value=value open=open phone=Signal::stored(phone) />
        </span>
    }
}

/// Orders the list by name, then moves each same-ID account just after the first of
/// its pair (R138), returning each person with whether a pair starts or ends there.
fn ordered(list: &[Person]) -> Vec<(Person, Pair)> {
    let mut out: Vec<(Person, Pair)> = Vec::new();
    let mut placed = std::collections::HashSet::new();
    for p in list {
        if placed.contains(&p.id) {
            continue;
        }
        let others: Vec<&Person> = list
            .iter()
            .filter(|o| p.same_student_id.contains(&o.id) && !placed.contains(&o.id))
            .collect();
        placed.insert(p.id.clone());
        if others.is_empty() {
            out.push((p.clone(), Pair::None));
            continue;
        }
        out.push((p.clone(), Pair::Inside));
        for o in &others {
            placed.insert(o.id.clone());
            out.push(((*o).clone(), Pair::Inside));
        }
        let n = others.len() + 1;
        if let Some(last) = out.last_mut() {
            last.1 = Pair::Last(p.student_id.clone().unwrap_or_default(), n);
        }
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
enum Pair {
    None,
    Inside,
    /// The pair's last row: the student ID and how many accounts share it.
    Last(String, usize),
}

fn pair_caption(lang: Lang, id: &str, n: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("id", id.to_string());
    a.set("n", n);
    t(lang, "people-same-caption", Some(&a))
}

#[component]
pub fn People(
    #[prop(into)] state: Signal<PeopleState>,
    /// The power names (P0.33's catalogue).
    #[prop(into)]
    catalogue: Signal<Catalogue>,
    /// The picked person (PC); a phone row opens the person instead.
    picked: RwSignal<Option<String>>,
    #[prop(into)] card: Signal<Option<CardState>>,
    /// The people power (view): email, phone and student ID came with the list.
    #[prop(into)]
    contacts: Signal<bool>,
    /// May give titles (Titles and powers, edit).
    #[prop(into)]
    gives_titles: Signal<bool>,
    #[prop(into)] offline: Signal<bool>,
    /// When the shown list was fetched, "09:40" (offline line).
    #[prop(into)]
    fetched_at: Signal<String>,
    phone: bool,
    #[prop(optional, into)] search: Option<RwSignal<String>>,
    #[prop(optional, into)] inbox: Signal<u32>,
    on_retry: Callback<()>,
    on_open: Callback<String>,
    /// A title or a power of the person beside the list: their page, on that tab.
    on_open_at: Callback<(String, PersonTab)>,
    on_give_title: Callback<Option<String>>,
    #[prop(optional)] on_inbox: Option<Callback<()>>,
    #[prop(optional)] on_close_account: Option<Callback<String>>,
    /// Titles and powers under the list (15 Dec, Figma 715:158878): each row shows only
    /// with the power to open its page.
    #[prop(optional, into)]
    on_titles: Signal<Option<Callback<()>>>,
    #[prop(optional, into)] on_powers: Signal<Option<Callback<()>>>,
    #[prop(optional, into)] on_grant: Signal<Option<Callback<()>>>,
    /// Profile questions (P0.43, for the app admin), moved here from Settings (16 Dec).
    #[prop(optional, into)]
    on_questions: Signal<Option<Callback<()>>>,
    /// Who can open tickets to whom (P7.13).
    #[prop(optional, into)]
    on_ticket_rules: Signal<Option<Callback<()>>>,
    /// Inactive members (P8.02).
    #[prop(optional, into)]
    on_inactive: Signal<Option<Callback<()>>>,
    /// Badges and stars (P8.01).
    #[prop(optional, into)]
    on_badges: Signal<Option<Callback<()>>>,
    /// The year recap (P8.06).
    #[prop(optional, into)]
    on_recap: Signal<Option<Callback<()>>>,
    /// Who is inactive, for the filter.
    #[prop(optional, into)]
    inactive: Signal<HashSet<String>>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |id: &'static str| Signal::derive(move || t(ui.lang.get(), id, None));
    let query = search.unwrap_or_else(|| RwSignal::new(String::new()));
    let filters = Filters::new();

    let everyone = Signal::derive(move || match state.get() {
        PeopleState::Ready(list) => list,
        _ => Vec::new(),
    });
    let shown = Memo::new(move |_| {
        let lang = ui.lang.get();
        let q = query.get().trim().to_string();
        let inactive = inactive.get();
        let list: Vec<Person> = everyone
            .get()
            .into_iter()
            .filter(|p| matches(p, &q) && filters.keep(lang, p, &inactive))
            .collect();
        ordered(&list)
    });
    let any_pair =
        Signal::derive(move || everyone.with(|l| l.iter().any(|p| !p.same_student_id.is_empty())));

    // Filter choices from the list itself.
    let distinct = move |f: fn(&Person, Lang) -> Vec<String>| {
        Signal::derive(move || {
            let lang = ui.lang.get();
            let mut v: Vec<String> = everyone.get().iter().flat_map(|p| f(p, lang)).collect();
            v.sort();
            v.dedup();
            v.into_iter().map(|x| (x.clone(), x)).collect::<Vec<_>>()
        })
    };
    let title_opts = distinct(|p, lang| {
        p.titles
            .iter()
            .map(|tn| title_name(lang, tn.builtin.as_deref(), &tn.name))
            .collect()
    });
    let level_opts = distinct(|p, _| p.level.clone().into_iter().collect());
    let group_opts = distinct(|p, _| p.group.clone().into_iter().collect());
    let inactive_opts = Signal::derive(move || {
        let lang = ui.lang.get();
        vec![
            ("only".to_string(), t(lang, "people-inactive-only", None)),
            ("hide".to_string(), t(lang, "people-inactive-hide", None)),
        ]
    });
    let same_opts = Signal::derive(move || {
        vec![(
            "pairs".to_string(),
            t(ui.lang.get(), "people-same-only", None),
        )]
    });

    let filter_row = move || {
        view! {
            <div class="people-filters">
                <Filter label=tr("people-filter-title") options=title_opts value=filters.title phone=phone />
                <Filter label=tr("people-filter-level") options=level_opts value=filters.level phone=phone />
                {(!phone).then(|| view! { <Filter label=tr("people-filter-group") options=group_opts value=filters.group phone=phone /> })}
                <Filter label=tr("people-filter-inactive") options=inactive_opts value=filters.inactive phone=phone />
                // Phone (415:93220) draws no Same student ID filter: the pair sits together anyway.
                <Show when=move || !phone && any_pair.get()>
                    <Filter label=tr("people-filter-same") options=same_opts value=filters.same phone=phone />
                </Show>
            </div>
        }
    };

    let offline_line = move || {
        offline.get().then(|| {
            let mut a = FluentArgs::new();
            a.set("time", fetched_at.get());
            view! {
                <p class="offline-message t-label-regular" role="status">
                    <IconView icon=Icon::Offline size=18 />
                    <span>{t(ui.lang.get(), "people-offline", Some(&a))}</span>
                </p>
            }
        })
    };

    let count = move || {
        let mut a = FluentArgs::new();
        a.set("shown", shown.with(Vec::len));
        a.set("total", everyone.with(Vec::len));
        let key = if contacts.get() {
            "people-count"
        } else {
            "people-count-limited"
        };
        t(ui.lang.get(), key, Some(&a))
    };

    let no_match = move || {
        let mut a = FluentArgs::new();
        a.set("q", query.get().trim().to_string());
        let lang = ui.lang.get();
        let body = if contacts.get() {
            "people-no-match-body"
        } else {
            "people-no-match-body-limited"
        };
        view! {
            <StateBlock icon=Icon::Workshop title=t(lang, "people-no-match", Some(&a))
                body=t(lang, body, None) />
        }
    };

    let error_block = move |code: String| {
        let mut a = FluentArgs::new();
        a.set("code", code);
        let lang = ui.lang.get();
        view! {
            <StateBlock icon=Icon::Alert title=t(lang, "people-error", None)
                body=t(lang, "server-error", Some(&a))
                action=Box::new(move || view! {
                    <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                }.into_any()) />
        }
    };

    // PC: the table.
    let table = move || {
        let lang = ui.lang.get();
        let rows = shown
            .get()
            .into_iter()
            .map(|(p, pair)| {
                let id = p.id.clone();
                let pid = id.clone();
                let selected = Signal::derive(move || picked.get().as_deref() == Some(pid.as_str()));
                let in_pair = pair != Pair::None;
                let title = first_title(lang, &p).unwrap_or_default();
                let caption = match &pair {
                    Pair::Last(sid, n) => Some(pair_caption(lang, sid, *n)),
                    _ => None,
                };
                view! {
                    <div class="people-row" role="row" tabindex="0" class:people-picked=selected
                        class:people-pair=in_pair class:people-closed=p.closed
                        aria-selected=move || selected.get().to_string()
                        on:click={let id = id.clone(); move |_| picked.set(Some(id.clone()))}
                        on:keydown={let id = id.clone(); move |ev: leptos::ev::KeyboardEvent| {
                            if ev.key() == "Enter" || ev.key() == " " { ev.prevent_default(); picked.set(Some(id.clone())); }
                        }}>
                        <span class="people-name t-label" role="cell">{p.full_name.clone()}</span>
                        <span class="people-user t-label-regular" role="cell">{handle(&p)}</span>
                        <span class="people-title t-label-regular" role="cell">{title}</span>
                        <span class="people-level t-label-regular" role="cell">{p.level.clone().unwrap_or_default()}</span>
                    </div>
                    {caption.map(|c| view! { <p class="people-pair-caption t-caption">{c}</p> })}
                }
            })
            .collect_view();
        view! {
            <div class="people-table" role="table">
                <div class="people-head t-caption" role="row">
                    <span role="columnheader">{tr("people-col-name")}</span>
                    <span role="columnheader">{tr("people-col-username")}</span>
                    <span role="columnheader">{tr("people-col-title")}</span>
                    <span role="columnheader">{tr("people-col-level")}</span>
                </div>
                {rows}
            </div>
        }
    };

    // Phone: the list.
    let list = move || {
        let lang = ui.lang.get();
        let rows = shown
            .get()
            .into_iter()
            .map(|(p, pair)| {
                let id = p.id.clone();
                let mut cap = handle(&p);
                if let Some(mut tl) = first_title(lang, &p) {
                    // French lists keep the title in lower case after the comma (Figma).
                    if lang == Lang::Fr {
                        tl = lower_first(&tl);
                    }
                    if !cap.is_empty() {
                        cap.push_str(if lang == Lang::Ar { "، " } else { ", " });
                    }
                    cap.push_str(&tl);
                }
                let caption = match &pair {
                    Pair::Last(_, n) => {
                        let mut a = FluentArgs::new();
                        a.set("n", *n);
                        Some(t(lang, "people-same-caption-short", Some(&a)))
                    }
                    _ => None,
                };
                let in_pair = pair != Pair::None;
                view! {
                    <div class="people-phone-row" class:people-pair=in_pair>
                        <ListRow title=p.full_name.clone() caption=cap end=RowEnd::Chevron
                            on_click=Callback::new(move |_| on_open.run(id.clone())) />
                        {caption.map(|c| view! { <p class="people-pair-caption t-caption">{c}</p> })}
                    </div>
                }
            })
            .collect_view();
        view! { <ListCard>{rows}</ListCard> }
    };

    let links = move || {
        let rows = [
            ("ina-title", on_inactive.get()),
            ("bdg-title", on_badges.get()),
            ("rca-heading", on_recap.get()),
            ("titles-title", on_titles.get()),
            ("powers-title", on_powers.get()),
            ("grant-title", on_grant.get()),
            ("pq-title", on_questions.get()),
            ("tkr-title", on_ticket_rules.get()),
        ]
        .into_iter()
        .filter_map(|(k, cb)| {
            cb.map(|cb| view! { <ListRow title=tr(k) end=RowEnd::Chevron on_click=cb /> })
        })
        .collect::<Vec<_>>();
        (!rows.is_empty()).then(|| {
            view! {
                <div class="people-links">
                    <SectionHeader title=tr("people-links") />
                    <ListCard>{rows}</ListCard>
                </div>
            }
        })
    };
    let body = move || match state.get() {
        // 132:57778 and 132:58078: the filters stay while loading and on an error.
        PeopleState::Loading => view! {
            {filter_row}
            {(0..8).map(|_| view! { <SkeletonRow /> }).collect_view()}
        }
        .into_any(),
        PeopleState::Error(code) => view! { {filter_row} {error_block(code)} }.into_any(),
        PeopleState::Blocked => ().into_any(),
        PeopleState::Ready(_) => {
            if shown.with(Vec::is_empty) && !query.get().trim().is_empty() {
                no_match().into_any()
            } else if phone {
                view! { {filter_row} {list} {links} }.into_any()
            } else {
                view! {
                    {filter_row}
                    {table}
                    <p class="people-count t-caption">{count}</p>
                    {links}
                }
                .into_any()
            }
        }
    };

    let blocked = Signal::derive(move || state.get() == PeopleState::Blocked);
    let picked_person = Signal::derive(move || {
        let id = picked.get()?;
        everyone.get().into_iter().find(|p| p.id == id)
    });

    let inspector = move || {
        let lang = ui.lang.get();
        match state.get() {
            PeopleState::Loading => {
                return view! {
                    <aside class="people-inspector">
                        {(0..5).map(|_| view! { <SkeletonRow /> }).collect_view()}
                    </aside>
                }
                .into_any();
            }
            PeopleState::Error(_) | PeopleState::Blocked => {
                return view! { <aside class="people-inspector"></aside> }.into_any();
            }
            PeopleState::Ready(_) => {}
        }
        // Nothing picked (a click on empty space closes it): the panel goes away.
        let Some(p) = picked_person.get() else {
            return ().into_any();
        };
        let pair = !p.same_student_id.is_empty();
        let line = person_line(lang, &p, pair);
        let other = pair
            .then(|| {
                everyone
                    .get()
                    .into_iter()
                    .find(|o| p.same_student_id.contains(&o.id))
            })
            .flatten();
        let pair_message = other.clone().map(|o| {
            let mut a = FluentArgs::new();
            a.set("who", handle(&o));
            a.set(
                "since",
                Day::parse(&o.since)
                    .map(|d| d.month_year(lang))
                    .unwrap_or_default(),
            );
            let key = if o
                .titles
                .iter()
                .any(|tn| tn.builtin.as_deref() == Some("member"))
            {
                "people-same-message-member"
            } else {
                "people-same-message"
            };
            view! {
                <p class="people-message t-label-regular" role="status">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(lang, key, Some(&a))}</span>
                </p>
            }
        });
        let card_of = StoredValue::new(p.id.clone());
        let card_view = move || match card.get() {
            None | Some(CardState::Loading) => (0..3)
                .map(|_| view! { <SkeletonRow /> })
                .collect_view()
                .into_any(),
            Some(CardState::Failed) => ().into_any(),
            Some(CardState::Ready(c)) => {
                let who = card_of.get_value();
                card_rows(
                    lang,
                    &c,
                    catalogue.get(),
                    Callback::new(move |tab| on_open_at.run((who.clone(), tab))),
                )
                .into_any()
            }
        };
        let pid = p.id.clone();
        let actions = if let Some(o) = other {
            let oid = o.id.clone();
            let mut a = FluentArgs::new();
            a.set("who", handle(&o));
            let open_label = t(lang, "people-open-other", Some(&a));
            let close = on_close_account;
            let pid2 = pid.clone();
            view! {
                <div class="people-actions">
                    <Button label=open_label kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| on_open.run(oid.clone())) />
                    <Button label=tr("people-close-account") kind=ButtonKind::Quiet disabled=offline
                        on_click=Callback::new(move |_| if let Some(c) = close { c.run(pid2.clone()) }) />
                </div>
            }
            .into_any()
        } else {
            let pid2 = pid.clone();
            view! {
                <div class="people-actions">
                    <Button label=tr("people-open") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| on_open.run(pid.clone())) />
                    <Show when=move || gives_titles.get()>
                        <Button label=tr("people-give-title") kind=ButtonKind::Quiet disabled=offline
                            on_click={let pid2 = pid2.clone(); Callback::new(move |_| on_give_title.run(Some(pid2.clone())))} />
                    </Show>
                </div>
            }
            .into_any()
        };
        // A same-ID account shows the message and its actions first (415:92930).
        if pair {
            view! {
                <aside class="people-inspector panel-closes">
                    <PanelClose on_close=Callback::new(move |_| picked.set(None)) />
                    <h2 class="people-who t-title">{p.full_name.clone()}</h2>
                    <p class="people-line t-body">{line}</p>
                    {pair_message}
                    {actions}
                    {card_view}
                </aside>
            }
            .into_any()
        } else {
            view! {
                <aside class="people-inspector panel-closes">
                    <PanelClose on_close=Callback::new(move |_| picked.set(None)) />
                    <h2 class="people-who t-title">{p.full_name.clone()}</h2>
                    <p class="people-line t-body">{line}</p>
                    {card_view}
                    {actions}
                </aside>
            }
            .into_any()
        }
    };

    let blocked_view = move || {
        view! {
            <StateBlock icon=Icon::Lock title=tr("people-blocked") body=tr("people-blocked-body") />
        }
    };

    if phone {
        view! {
            <div class="people people-phone">
                <div class="me-head">
                    <h1 class="me-title t-large-title">{tr("tool-people")}</h1>
                    {on_inbox.map(|cb| view! { <InboxBell count=inbox on_click=cb /> })}
                </div>
                <Show when=move || !blocked.get() fallback=blocked_view>
                    {offline_line}
                    <SearchField hint=tr("people-search") value=query clear_label=tr("search-clear") />
                    {body}
                </Show>
            </div>
        }
        .into_any()
    } else {
        let exporting = ExportForm::new("people", &PARTS);
        let listed = Signal::derive(move || {
            shown.with(|l| l.iter().map(|(p, _)| p.clone()).collect::<Vec<_>>())
        });
        let row = |lang: Lang, p: &Person| ExportRow {
            id: p.id.clone(),
            title: p.full_name.clone(),
            line: person_line(lang, p, false),
        };
        view! {
            <div class="people" on:click=move |ev| if crate::screens::shell::on_empty(&ev) { picked.set(None) }>
                <section class="people-list">
                    <h1 class="t-large-title">{tr("tool-people")}</h1>
                    <Show when=move || !blocked.get() fallback=blocked_view>
                        {offline_line}
                        <div class="people-toolbar">
                            <SearchField hint=tr("people-search") value=query clear_label=tr("search-clear") />
                            <Button label=tr("people-export") kind=ButtonKind::Secondary
                                disabled=Signal::derive(move || shown.with(Vec::is_empty))
                                on_click=Callback::new(move |_| exporting.start(String::new())) />
                            <Show when=move || gives_titles.get()>
                                <Button label=tr("people-give-title") disabled=offline
                                    on_click=Callback::new(move |_| on_give_title.run(None)) />
                            </Show>
                        </div>
                        {body}
                    </Show>
                </section>
                {inspector}
            </div>
            {export_list(exporting, listed, "xp-people", row, people_table)}
        }
        .into_any()
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().chain(c).collect(),
        None => String::new(),
    }
}

/// The inspector's Titles and Powers (33:3516), or the one line when there are none.
fn card_rows(lang: Lang, c: &Card, cat: Catalogue, on_open: Callback<PersonTab>) -> impl IntoView {
    let titles_tab = Callback::new(move |()| on_open.run(PersonTab::Titles));
    let powers_tab = Callback::new(move |()| on_open.run(PersonTab::Powers));
    if c.titles.is_empty() && c.powers.is_empty() {
        return view! { <p class="people-line t-body">{t(lang, "people-nothing", None)}</p> }
            .into_any();
    }
    let titles = (!c.titles.is_empty()).then(|| {
        let rows = c
            .titles
            .iter()
            .map(|h: &HeldTitle| {
                let mut a = FluentArgs::new();
                a.set(
                    "since",
                    Day::parse(&h.since)
                        .map(|d| d.format(lang))
                        .unwrap_or_default(),
                );
                a.set("place", h.place.clone().unwrap_or_default());
                let key = if h.place.is_some() {
                    "people-title-since-place"
                } else if h.event.is_some() {
                    "people-title-since-event"
                } else {
                    "people-title-since"
                };
                view! {
                    <ListRow title=title_name(lang, h.builtin.as_deref(), &h.name)
                        caption=t(lang, key, Some(&a)) end=RowEnd::Chevron on_click=titles_tab />
                }
            })
            .collect_view();
        view! {
            <SectionHeader title=t(lang, "people-titles", None) />
            <ListCard>{rows}</ListCard>
        }
    });
    let powers = (!c.powers.is_empty()).then(|| {
        let rows = c
            .powers
            .iter()
            .map(|p: &HeldPower| {
                let name = cat
                    .powers
                    .iter()
                    .find(|i| i.key == p.key)
                    .map(|i| i.name.pick(lang.tag()).to_string())
                    .unwrap_or_else(|| p.key.clone());
                let what = t(
                    lang,
                    match (p.view, p.edit) {
                        (_, true) if p.view => "people-power-view-edit",
                        (_, true) => "people-power-edit",
                        _ => "people-power-view",
                    },
                    None,
                );
                let mut a = FluentArgs::new();
                a.set("what", what);
                a.set("place", p.place.clone().unwrap_or_default());
                let key = if p.place.is_some() {
                    "people-power-place"
                } else if p.event.is_some() {
                    "people-power-event"
                } else {
                    "people-power-club"
                };
                view! { <ListRow title=name caption=t(lang, key, Some(&a)) end=RowEnd::Chevron on_click=powers_tab /> }
            })
            .collect_view();
        view! {
            <SectionHeader title=t(lang, "people-powers", None) />
            <ListCard>{rows}</ListCard>
        }
    });
    view! { {titles} {powers} }.into_any()
}

/// What can be ticked in the export; the name is always there.
const PARTS: [&str; 8] = [
    "people-col-username",
    "people-col-title",
    "people-col-level",
    "people-filter-group",
    "people-col-since",
    "people-col-email",
    "people-col-phone",
    "people-col-student-id",
];

fn people_table(c: &Chosen, rows: &[&Person]) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let some = |v: &Option<String>| v.clone().unwrap_or_default();
    let titles = |p: &Person| {
        let all = p.titles.iter();
        all.map(|x| title_name(c.lang, x.builtin.as_deref(), &x.name))
            .collect::<Vec<_>>()
            .join(if c.pdf { "\n" } else { "; " })
    };
    let since = |p: &Person| match Day::parse(&p.since) {
        Some(d) if c.pdf => d.format(c.lang),
        _ => p.since.clone(),
    };
    let columns: [Column<Person>; 9] = [
        ("people-col-name", 1.8, Name, &|p| p.full_name.clone()),
        ("people-col-username", 1.3, Plain, &|p| some(&p.username)),
        ("people-col-title", 1.6, Plain, &titles),
        ("people-col-level", 0.7, Plain, &|p| some(&p.level)),
        ("people-filter-group", 0.7, Plain, &|p| some(&p.group)),
        ("people-col-since", 1.3, Plain, &since),
        ("people-col-email", 2.2, Plain, &|p| some(&p.email)),
        ("people-col-phone", 1.3, Plain, &|p| some(&p.phone)),
        ("people-col-student-id", 1.4, Plain, &|p| {
            some(&p.student_id)
        }),
    ];
    list_table(
        c,
        "tool-people",
        String::new(),
        "people-col-name",
        rows,
        &columns,
    )
}

/// Saves text as a file: the browser's download, or the webview's on PC and phone.
pub(crate) fn download(text: &str, name: &str, kind: &str) {
    let parts = js_sys::Array::of1(&wasm_bindgen::JsValue::from_str(text));
    let opts = web_sys::BlobPropertyBag::new();
    opts.set_type(kind);
    let Ok(blob) = web_sys::Blob::new_with_str_sequence_and_options(&parts, &opts) else {
        return;
    };
    save_blob(&blob, name);
}

/// Saves what was made on the device under this name.
pub(crate) fn save_blob(blob: &web_sys::Blob, name: &str) {
    use wasm_bindgen::JsCast;
    let Ok(url) = web_sys::Url::create_object_url_with_blob(blob) else {
        return;
    };
    let doc = window().document();
    if let Some(a) = doc
        .and_then(|d| d.create_element("a").ok())
        .and_then(|e| e.dyn_into::<web_sys::HtmlAnchorElement>().ok())
    {
        a.set_href(&url);
        a.set_download(name);
        a.click();
    }
    // A large file is still being copied when the click returns.
    set_timeout(
        move || {
            let _ = web_sys::Url::revoke_object_url(&url);
        },
        std::time::Duration::from_secs(60),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn person(id: &str, name: &str, same: &[&str]) -> Person {
        serde_json::from_value(serde_json::json!({
            "id": id, "full_name": name, "since": "2025-10-01",
            "same_student_id": same, "student_id": "202231045123"
        }))
        .unwrap()
    }

    #[test]
    fn a_same_id_pair_sits_together_and_the_last_row_carries_the_caption() {
        let list = vec![
            person("a", "Amina", &["c"]),
            person("b", "Mahdi", &[]),
            person("c", "Rayan", &["a"]),
        ];
        let o = ordered(&list);
        let ids: Vec<&str> = o.iter().map(|(p, _)| p.id.as_str()).collect();
        assert_eq!(ids, ["a", "c", "b"]);
        assert_eq!(o[0].1, Pair::Inside);
        assert_eq!(o[1].1, Pair::Last("202231045123".into(), 2));
        assert_eq!(o[2].1, Pair::None);
    }

    #[test]
    fn search_finds_names_usernames_and_phones() {
        let mut p = person("a", "Amina Belkacem", &[]);
        p.username = Some("amina.bk".into());
        p.phone = Some("+213550412793".into());
        assert!(matches(&p, "belk"));
        assert!(matches(&p, "@amina"));
        assert!(matches(&p, "0550 41"));
        assert!(!matches(&p, "yacine"));
    }
}

/// The debug page `#people-<state>`: Figma's sample people in each state (33:3516 and
/// the frames beside it).
#[cfg(debug_assertions)]
#[component]
pub fn PeoplePreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool, Who, use_pc};
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let ar = lang == Lang::Ar;
    let long = state == "long";
    let same = state == "same";
    let n = |en: &str, arabic: &str| {
        if ar {
            arabic.to_string()
        } else {
            en.to_string()
        }
    };
    // id, name, username, builtin title, level, group
    type Row<'a> = (
        &'a str,
        String,
        &'a str,
        Option<&'a str>,
        &'a str,
        Option<&'a str>,
    );
    let rows: Vec<Row> = vec![
        (
            "p1",
            n("Ayoub Bensalem", "أيوب بن سالم"),
            "ayoub",
            Some("head_of_logistics"),
            "M1",
            Some("1"),
        ),
        (
            "p2",
            if long {
                "Mohamed El Amine Abderrahmane Benabdelmoumene".to_string()
            } else {
                n("Amina Belkacem", "أمينة بلقاسم")
            },
            "amina.bk",
            Some("media_team"),
            "L3",
            Some("2"),
        ),
        (
            "p3",
            n("Mahdi Haddad", "مهدي حداد"),
            "mahdi.h",
            Some("vice_president"),
            "M1",
            Some("1"),
        ),
        (
            "p4",
            n("Lina Kaci", "لينا قاسي"),
            "lina.k",
            Some("mentor"),
            "L3",
            Some("2"),
        ),
        (
            "p5",
            n("Yacine Ouali", "ياسين والي"),
            "yacine",
            Some("member"),
            "L2",
            Some("1"),
        ),
        (
            "p6",
            n("Sara Meziane", "سارة مزيان"),
            "sara.mz",
            Some("member"),
            "L1",
            Some("3"),
        ),
        (
            "p7",
            n("Rayan Boudiaf", "ريان بوضياف"),
            "rayan.b",
            Some("member"),
            "L2",
            Some("1"),
        ),
        (
            "p8",
            n("Nour Hamidi", "نور حميدي"),
            "nour.h",
            None,
            "L1",
            Some("2"),
        ),
    ];
    let mut people: Vec<Person> = rows
        .into_iter()
        .map(|(id, name, user, title, level, group)| {
            let title_text = if long && id == "p1" {
                "Head of logistics and the inventory of the robotics lab".to_string()
            } else {
                title
                    // The stored name is the English one (P0.34 reads a different one as
                    // a rename).
                    .map(|b| t(Lang::En, &format!("title-{}", b.replace('_', "-")), None))
                    .unwrap_or_default()
            };
            serde_json::from_value(serde_json::json!({
                "id": id, "full_name": name, "username": user,
                "titles": title.map(|b| vec![serde_json::json!({
                    "name": title_text,
                    "builtin": if long && id == "p1" { None } else { Some(b) },
                })]).unwrap_or_default(),
                "level": level, "group": group, "since": "2025-10-01",
            }))
            .unwrap()
        })
        .collect();
    if same {
        people.retain(|p| p.id != "p8");
        let twin: Person = serde_json::from_value(serde_json::json!({
            "id": "p9", "full_name": n("Rayan Boudiaf", "ريان بوضياف"), "username": "rayan2005",
            "level": "L2", "group": "1", "since": "2026-12-07",
            "student_id": "202231045", "same_student_id": ["p7"],
        }))
        .unwrap();
        if let Some(r) = people.iter_mut().find(|p| p.id == "p7") {
            r.same_student_id = vec!["p9".into()];
            r.student_id = Some("202231045".into());
        }
        people.push(twin);
    }
    let pstate = match state.as_str() {
        "loading" => PeopleState::Loading,
        "error" => PeopleState::Error("D-503".into()),
        "nopower" => PeopleState::Blocked,
        _ => PeopleState::Ready(people),
    };
    let catalogue: Catalogue = serde_json::from_value(serde_json::json!({
        "groups": [],
        "powers": [
            { "key": "workshops", "sort": 10, "per_event": true, "grp": "workshops",
              "name": { "en": "Workshops", "fr": "Ateliers", "ar": "الورشات" } },
            { "key": "pictures", "sort": 50, "per_event": true, "grp": "media",
              "name": { "en": "Media", "fr": "Médias", "ar": "الإعلام" } }
        ]
    }))
    .unwrap();
    let card: Card = if same {
        Card::default()
    } else {
        serde_json::from_value(serde_json::json!({
            "titles": [{ "name": "Media team", "builtin": "media_team", "since": "2026-10-01" }],
            "powers": [
                { "key": "pictures", "view": true, "edit": true },
                { "key": "workshops", "event": "e1", "place": "Embedded Systems", "view": true, "edit": false }
            ]
        }))
        .unwrap()
    };
    let picked = RwSignal::new(Some(if same { "p9" } else { "p2" }.to_string()));
    let search = RwSignal::new(if state == "empty" {
        "0550 41".to_string()
    } else {
        String::new()
    });
    let offline = state == "offline";
    let links = state == "links";
    let nothing = Callback::new(|_| ());
    let open = Callback::new(|_: String| ());
    let give = Callback::new(|_: Option<String>| ());
    let pc = use_pc();
    let pstate = StoredValue::new(pstate);
    let catalogue = StoredValue::new(catalogue);
    let card = StoredValue::new(card);
    let screen = move |phone: bool| {
        view! {
            <People state=pstate.get_value() catalogue=catalogue.get_value() picked=picked
                card=Some(CardState::Ready(card.get_value())) contacts=false gives_titles=true
                offline=offline fetched_at="09:40".to_string() phone=phone search=search inbox=3u32
                on_retry=nothing on_open=open on_open_at=Callback::new(move |(id, _)| open.run(id)) on_give_title=give on_inbox=nothing
                on_titles=Signal::stored(links.then_some(nothing))
                on_powers=Signal::stored(links.then_some(nothing))
                on_grant=Signal::stored(links.then_some(nothing))
                on_questions=Signal::stored(links.then_some(nothing)) />
        }
    };
    let tools = Signal::stored(vec![
        Tool::People,
        Tool::WorkshopManagement,
        Tool::CheckIn,
        Tool::Media,
        Tool::Logistics,
    ]);
    view! {
        <Show when=move || pc.get() fallback=move || view! {
            <PhoneShell who=Signal::stored(Who::PowerHolder) selected=RwSignal::new(TabId::Manage)
                bare=true inbox=3u32 offline=false on_inbox=nothing on_search=nothing>
                {screen(true)}
            </PhoneShell>
        }>
            <PcShell expanded=RwSignal::new(true) tools=tools selected=RwSignal::new("people")>
                {screen(false)}
            </PcShell>
        </Show>
    }
}
