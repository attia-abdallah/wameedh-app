//! Tasks and tickets (P7.01: phone 278:31188, PC 278:31906) and Club tickets (P7.12: phone
//! 289:35349, PC 289:35796): each row is a conversation, the newest first, and on PC the one
//! picked opens beside the list.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_supa::tasks::{DraftPart, Lists, Row, Status};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption, SkeletonRow,
    StateBlock,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::{Avatar, capital, comma, not_loaded, offline_line};
use crate::screens::shell::{PanelClose, on_empty};
use crate::screens::ticket_words::{
    Due, args, by_due, day_said, due, is_note, last_line, opener, target_name, to_phrase, when,
};
use crate::shared::load::Load;

pub type ListsState = Load<Lists>;
pub type ClubState = Load<Vec<Row>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    Mine,
    Opened,
    Due,
}

/// What is shown, kept while the app is open.
#[derive(Clone, Copy)]
pub struct Look {
    pub view: RwSignal<View>,
    /// The ticket open.
    pub picked: RwSignal<Option<String>>,
    /// Club tickets, over the reader's own.
    pub club: RwSignal<bool>,
    /// In Club tickets: the done ones, and one title's (its id, empty for all).
    pub done: RwSignal<bool>,
    pub team: RwSignal<String>,
}

impl Look {
    pub fn new() -> Self {
        Self {
            view: RwSignal::new(View::Mine),
            picked: RwSignal::new(None),
            club: RwSignal::new(false),
            done: RwSignal::new(false),
            team: RwSignal::new(String::new()),
        }
    }

    pub fn clear(&self) {
        self.view.set(View::Mine);
        self.picked.set(None);
        self.club.set(false);
        self.done.set(false);
        self.team.set(String::new());
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub retry: Callback<()>,
    pub retry_club: Callback<()>,
    /// Starts a new one.
    pub add: Callback<()>,
    /// Out of Tasks and tickets, to Me.
    pub leave: Callback<()>,
    /// A part of a workshop's draft: the workshop and the part.
    pub part: Callback<(String, String)>,
}

/// The day and the time now, for what is late.
pub type Now = Signal<(Day, String)>;

/// One conversation.
#[component]
fn TicketRow(
    r: Row,
    #[prop(into)] me: Signal<String>,
    now: Now,
    /// In Club tickets who it is to is always said.
    club: bool,
    /// In Due every row says when it is due, not only the late ones.
    dated: bool,
    picked: RwSignal<Option<String>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let id = StoredValue::new(r.id.clone());
    let on = move || !phone && picked.with(|p| p.as_deref() == Some(id.read_value().as_str()));
    let inside = move || {
        let lang = ui.lang.get();
        let me = me.get();
        let (today, clock) = now.get();
        let mine = r.by.as_ref().is_some_and(|b| b.id == me) && r.from.is_none();
        let to = to_phrase(lang, &r);
        let from = opener(lang, &r);
        let head = match to {
            None if is_note(&r) => t(lang, "tkt-note", None),
            Some(to) if club => format!("{from} {to}"),
            Some(to) if mine => capital(&to),
            // To the reader alone, who it is from says enough.
            Some(to)
                if r.to
                    .iter()
                    .any(|x| x.title.is_some() || x.id.as_deref() != Some(me.as_str())) =>
            {
                format!("{from}{}{to}", comma(lang))
            }
            _ => from.clone(),
        };
        // Who one looks for: whoever it is with.
        let face = match (&r.to.first(), mine) {
            (Some(x), true) => target_name(lang, x.builtin.as_deref(), &x.name),
            _ => from,
        };
        let late = r.status != Status::Done && due(&r, today, &clock) == Some(Due::Late);
        let due_day = r.due.as_deref().map(|d| day_said(lang, d, today));
        let due_line = due_day.filter(|_| late || dated).map(|d| {
            let key = if late { "tkt-was-due" } else { "tkt-due-on" };
            (t(lang, key, Some(&args([("day", d.into())]))), late)
        });
        let fresh = (r.new > 0).then(|| {
            let mut a = FluentArgs::new();
            a.set("n", r.new);
            t(lang, "tkt-new", Some(&a))
        });
        let strong = r.new > 0 || r.unseen;
        let done = r.status == Status::Done && !club;
        view! {
            <Avatar name=face class="tkt-face" />
            <span class="tkt-text">
                <span class="tkt-top">
                    <span class="tkt-head t-label"><bdi>{head}</bdi></span>
                    <span class="tkt-when t-caption">{when(lang, &r.day, &r.time, today)}</span>
                </span>
                <span class="tkt-title t-body" class:tkt-strong=strong><bdi>{r.title.clone()}</bdi></span>
                <span class="tkt-last t-caption"><bdi>{last_line(lang, &me, &r)}</bdi></span>
                {(due_line.is_some() || fresh.is_some() || done).then(|| view! {
                    <span class="tkt-marks t-caption">
                        {due_line.map(|(line, late)| view! {
                            <span class="tkt-mark" class:tkt-late=late>{late.then(|| view! { <IconView icon=Icon::Alert size=14 /> })}{line}</span>
                        })}
                        {done.then(|| view! { <span class="tkt-mark">{t(lang, "tkt-done", None)}</span> })}
                        {fresh.map(|f| view! { <span class="tkt-mark tkt-fresh">{f}</span> })}
                    </span>
                })}
            </span>
        }
    };
    view! {
        <li>
            <button type="button" class="tkt-row" class:tkt-on=on aria-current=move || on().then_some("true")
                on:click=move |_| picked.set(Some(id.get_value()))>{inside}</button>
        </li>
    }
}

fn loading(label: Signal<String>) -> AnyView {
    view! {
        <div class="ib-loading" role="status" aria-label=label>
            {(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}
        </div>
    }
    .into_any()
}

/// The form as a phone's page.
#[component]
pub fn FormPage(on_back: Callback<()>, children: Children) -> impl IntoView {
    let ui = expect_context::<Ui>();
    view! {
        <div class="auth-nav give-nav ct-nav">
            <IconButton icon=Icon::Back label=Signal::derive(move || t(ui.lang.get(), "go-back", None)) on_click=on_back />
        </div>
        <div class="ct-page">{children()}</div>
    }
}

#[component]
pub fn Tickets(
    #[prop(into)] state: Signal<ListsState>,
    #[prop(into)] club: Signal<ClubState>,
    look: Look,
    acts: Acts,
    now: Now,
    phone: bool,
    /// The reader's id.
    #[prop(into)]
    me: Signal<String>,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    /// A new one is being written: on a phone its page, on PC beside the list.
    #[prop(into)]
    writing: Signal<bool>,
    /// The form, and the ticket open.
    form: ViewFn,
    one: ViewFn,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let lists = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(l) => Some(l.clone()),
            _ => None,
        })
    });
    let row = move |r: Row, club: bool, dated: bool| {
        view! { <TicketRow r=r me=me now=now club=club dated=dated picked=look.picked phone=phone /> }
    };
    let rows = move |all: Vec<Row>, club: bool, dated: bool| {
        view! { <ul class="tkt-list">{all.into_iter().map(|r| row(r, club, dated)).collect_view()}</ul> }
    };

    // The reader's own.
    let views = move || {
        let view = move |v: View, label: &'static str| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (look.view.get() == v).to_string()
                    on:click=move |_| if look.view.get_untracked() != v { look.view.set(v); look.picked.set(None); }>{tr(label)}</button>
            }
        };
        view! {
            <div class="views" role="group" aria-label=tr("tkt-title")>
                {view(View::Mine, "tkt-mine")}
                {view(View::Opened, "tkt-opened-view")}
                {view(View::Due, "tkt-due")}
            </div>
        }
    };
    let club_row = move || {
        let n = lists.with(|l| l.as_ref().and_then(|l| l.club))?;
        let mut a = FluentArgs::new();
        a.set("n", n);
        Some(view! {
            <ListCard>
                <ListRow title=tr("tkt-club") caption=t(ui.lang.get(), "tkt-club-open", Some(&a)) end=RowEnd::Chevron
                    on_click=Callback::new(move |_| { look.picked.set(None); look.club.set(true); }) />
            </ListCard>
        })
    };
    let empty = move |title: &'static str, body: &'static str, add: bool| {
        let action = add.then(|| {
            let b = move || {
                view! { <Button label=tr("tkt-add") kind=ButtonKind::Secondary disabled=offline on_click=acts.add /> }
                    .into_any()
            };
            Box::new(b) as Children
        });
        match action {
            Some(a) => {
                view! { <StateBlock icon=Icon::List title=tr(title) body=tr(body) action=a /> }
                    .into_any()
            }
            None => {
                view! { <StateBlock icon=Icon::List title=tr(title) body=tr(body) /> }.into_any()
            }
        }
    };
    let part_row = move |p: DraftPart| {
        let lang = ui.lang.get();
        let from =
            p.by.as_ref()
                .map_or_else(|| t(lang, "app-name", None), |b| b.name.clone());
        let to = (p.workshop.clone(), p.part.clone());
        view! {
            <li>
                <button type="button" class="tkt-row" on:click=move |_| acts.part.run(to.clone())>
                    <Avatar name=from.clone() class="tkt-face" />
                    <span class="tkt-text">
                        <span class="tkt-top">
                            <span class="tkt-head t-label"><bdi>{from}</bdi></span>
                            <span class="tkt-when t-caption">{when(lang, &p.day, &p.time, now.get().0)}</span>
                        </span>
                        <span class="tkt-title t-body"><bdi>{t(lang, &format!("wm-missing-{}", p.part), None)}</bdi></span>
                        <span class="tkt-last t-caption"><bdi>{p.name}</bdi></span>
                    </span>
                </button>
            </li>
        }
    };
    let mine = move || {
        let l = match state.with(|s| match s {
            Load::Loading => Err(None),
            Load::Error(code) => Err(Some(code.clone())),
            Load::Ready(l) => Ok(l.clone()),
        }) {
            Err(None) => return loading(tr("tkt-loading")),
            Err(Some(code)) => return not_loaded(ui.lang.get(), "tkt-error", code, acts.retry),
            Ok(l) => l,
        };
        match look.view.get() {
            View::Mine if l.mine.is_empty() && l.parts.is_empty() => {
                empty("tkt-none", "tkt-none-body", true)
            }
            View::Mine => view! {
                <ul class="tkt-list">
                    {l.mine.into_iter().map(|r| row(r, false, false)).collect_view()}
                    {l.parts.into_iter().map(part_row).collect_view()}
                </ul>
            }
            .into_any(),
            View::Opened if l.opened.is_empty() => {
                empty("tkt-none-opened", "tkt-opened-stay", true)
            }
            View::Opened => view! {
                {rows(l.opened, false, false)}
                <p class="tkt-foot t-caption">{tr("tkt-opened-stay")}</p>
            }
            .into_any(),
            View::Due => {
                let (today, clock) = now.get();
                let groups = by_due(&l.mine, today, &clock);
                if groups.is_empty() {
                    return empty("tkt-none-due", "tkt-none-due-body", false);
                }
                groups
                    .into_iter()
                    .map(|(d, all)| {
                        view! {
                            <section class="tkt-group">
                                <h2 class="t-body-strong">{tr(d.key())}</h2>
                                {rows(all, false, true)}
                            </section>
                        }
                    })
                    .collect_view()
                    .into_any()
            }
        }
    };

    // The club's.
    let all_club = Memo::new(move |_| {
        club.with(|s| match s {
            Load::Ready(l) => Some(l.clone()),
            _ => None,
        })
    });
    let of_team = move || {
        let team = look.team.get();
        all_club.get().map(|all| {
            all.into_iter()
                .filter(|r| {
                    team.is_empty()
                        || r.to
                            .iter()
                            .any(|x| x.title.as_deref() == Some(team.as_str()))
                })
                .collect::<Vec<_>>()
        })
    };
    let teams = Signal::derive(move || {
        let lang = ui.lang.get();
        let mut out = vec![SelectOption {
            value: String::new(),
            label: t(lang, "tkt-every-team", None),
        }];
        let mut found: Vec<SelectOption> = Vec::new();
        for x in all_club
            .get()
            .unwrap_or_default()
            .iter()
            .flat_map(|r| &r.to)
        {
            if let Some(id) = &x.title
                && !found.iter().any(|o| o.value == *id)
            {
                found.push(SelectOption {
                    value: id.clone(),
                    label: target_name(lang, x.builtin.as_deref(), &x.name),
                });
            }
        }
        found.sort_by(|a, b| a.label.cmp(&b.label));
        out.extend(found);
        out
    });
    let club_views = move || {
        let open_label = Signal::derive(move || {
            let lang = ui.lang.get();
            let n = if look.done.get() {
                None
            } else {
                of_team().map(|r| r.len())
            };
            match n {
                Some(n) => {
                    let mut a = FluentArgs::new();
                    a.set("n", n);
                    t(lang, "tkt-open-n", Some(&a))
                }
                None => t(lang, "tkt-open", None),
            }
        });
        let view = move |v: bool, label: Signal<String>| {
            view! {
                <button type="button" class="view t-label" aria-pressed=move || (look.done.get() == v).to_string()
                    on:click=move |_| if look.done.get_untracked() != v { look.picked.set(None); look.done.set(v); }>{label}</button>
            }
        };
        view! {
            <div class="views" role="group" aria-label=tr("tkt-club")>
                {view(false, open_label)}
                {view(true, tr("tkt-done"))}
            </div>
            <Select label=tr("tkt-team") options=teams value=look.team />
        }
    };
    let clubs = move || match club.with(|s| match s {
        Load::Loading => Err(None),
        Load::Error(code) => Err(Some(code.clone())),
        Load::Ready(_) => Ok(()),
    }) {
        Err(None) => loading(tr("tkt-club-loading")),
        Err(Some(code)) => not_loaded(ui.lang.get(), "tkt-club-error", code, acts.retry_club),
        Ok(()) => {
            let all = of_team().unwrap_or_default();
            if all.is_empty() {
                let (title, body) = if look.done.get() {
                    ("tkt-club-none-done", "tkt-club-none-done-body")
                } else {
                    ("tkt-club-none", "tkt-club-none-body")
                };
                empty(title, body, false)
            } else {
                rows(all, true, false).into_any()
            }
        }
    };
    let offline_note = move || {
        (offline.get() && !writing.get()).then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    let back = Callback::new(move |_: ()| {
        if look.club.get_untracked() {
            look.picked.set(None);
            look.club.set(false);
        } else {
            acts.leave.run(())
        }
    });
    let body = move || {
        if look.club.get() {
            view! { {club_views()} {clubs} }.into_any()
        } else {
            view! { {views()} {club_row} {mine} }.into_any()
        }
    };
    let title = Signal::derive(move || {
        t(
            ui.lang.get(),
            if look.club.get() {
                "tkt-club"
            } else {
                "tkt-title"
            },
            None,
        )
    });

    if phone {
        return view! {
            <div class="tkt ct-phone">
                {move || {
                    if writing.get() {
                        return form.run();
                    }
                    if look.picked.with(Option::is_some) {
                        return one.run();
                    }
                    view! {
                        <div class="auth-nav give-nav ct-nav">
                            <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                            {move || (!look.club.get()).then(|| view! {
                                <Button label=tr("tkt-add") kind=ButtonKind::Quiet on_click=acts.add />
                            })}
                        </div>
                        <div class="ct-page">
                            <h1 class="t-large-title">{title}</h1>
                            {offline_note}
                            {body}
                        </div>
                    }
                    .into_any()
                }}
            </div>
        }
        .into_any();
    }
    let pane = move || {
        if writing.get() {
            return form.run();
        }
        if look.picked.with(Option::is_some) {
            return view! {
                <PanelClose on_close=Callback::new(move |()| look.picked.set(None)) />
                {one.run()}
            }
            .into_any();
        }
        let any = if look.club.get() {
            of_team().is_some_and(|r| !r.is_empty())
        } else {
            lists.with(|l| {
                l.as_ref()
                    .is_some_and(|l| !(l.mine.is_empty() && l.opened.is_empty()))
            })
        };
        any.then(|| {
            view! {
                <div class="inspector-empty">
                    <p class="t-body">{tr("tkt-choose")}</p>
                </div>
            }
        })
        .into_any()
    };
    view! {
        <div class="tkt pc-main">
            <section class="list-pane tkt-pane" on:click=move |ev| if on_empty(&ev) { look.picked.set(None) }>
                <div class="ct-head">
                    <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                    <h1 class="t-title">{title}</h1>
                    {move || (!look.club.get()).then(|| view! {
                        <Button label=tr("tkt-add") kind=if writing.get() { ButtonKind::Secondary } else { ButtonKind::Primary } on_click=acts.add />
                    })}
                </div>
                {offline_note}
                {body}
            </section>
            <section class="inspector tkt-one">{pane}</section>
        </div>
    }
    .into_any()
}
