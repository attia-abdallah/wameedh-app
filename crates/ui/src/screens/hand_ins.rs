//! P3.05 Hand-ins (92:968): a task's hand-ins in To check, Done and Missing, one opened with
//! its files and a comment, and Reopen until when. On PC the list stays at the left with the
//! one opened beside it. A mentor's list for their team is the short one of P3.06 (99:2178).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::learning::State;
use wameedh_supa::workshop_tasks::{HandIn, HandInPage, HandIns};
use wasm_bindgen::JsCast;

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption,
    Sheet, SkeletonRow, StateBlock, TextArea,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::pdf;
use crate::screens::contacts::not_loaded;
use crate::screens::learning::{Page, failed_note, offline_note, skeleton};
use crate::screens::sessions::{DateTimeSheet, PickBox};
use crate::screens::shell::{PanelClose, on_empty};
use crate::screens::task_words::{
    closed, done, handed, listed, moment, n_of, named, say, sentences, short, team_name,
};
use crate::screens::unlock::first_name;
use crate::screens::workshop_task_files::{FileRows, Opens};
use crate::screens::workshop_task_page::over_work;
use crate::shared::export::{Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::Load;

/// Which hand-ins show: "check", "done" or "missing".
const TABS: [&str; 3] = ["check", "done", "missing"];

/// Reopening: for whom, and until when. One window for the lists and the task's editor.
#[derive(Clone, Copy)]
pub struct ReopenForm {
    pub open: RwSignal<bool>,
    pub task: RwSignal<String>,
    /// For these alone, and what they are called: "Amina", "3", "team 4".
    pub only: RwSignal<Option<(String, Vec<String>)>>,
    /// "everyone" or "some".
    pub how: RwSignal<String>,
    /// Reopening it for everyone takes who may edit the task.
    pub may_all: RwSignal<bool>,
    pub list: RwSignal<Load<Vec<HandIn>>>,
    pub picked: RwSignal<Vec<String>>,
    pub day: RwSignal<String>,
    pub time: RwSignal<String>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
}

impl ReopenForm {
    fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            task: RwSignal::new(String::new()),
            only: RwSignal::new(None),
            how: RwSignal::new("everyone".into()),
            may_all: RwSignal::new(true),
            list: RwSignal::new(Load::Loading),
            picked: RwSignal::new(Vec::new()),
            day: RwSignal::new(String::new()),
            time: RwSignal::new("23:59".into()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
        }
    }

    pub fn until(&self) -> String {
        format!("{}T{}", self.day.get_untracked(), self.time.get_untracked())
    }

    /// Who it is for; none for everyone.
    pub fn who(&self) -> Option<Vec<String>> {
        match self.only.get_untracked() {
            Some((_, who)) => Some(who),
            None if self.how.get_untracked() == "everyone" => None,
            None => Some(self.picked.get_untracked()),
        }
    }
}

#[derive(Clone, Copy)]
pub struct HandsForm {
    pub list: RwSignal<Load<HandIns>>,
    pub tab: RwSignal<String>,
    /// Who is opened: a person's id, or a team's.
    pub one: RwSignal<Option<String>>,
    pub page: RwSignal<Load<HandInPage>>,
    pub comment: RwSignal<String>,
    pub saving: RwSignal<bool>,
    /// What didn't go, over the one opened or over the list.
    pub failed: RwSignal<Option<String>>,
    pub picking: RwSignal<bool>,
    pub picked: RwSignal<Vec<String>>,
    pub menu: RwSignal<bool>,
    /// "Close hand-ins now?".
    pub closing: RwSignal<bool>,
    pub reopen: ReopenForm,
}

impl HandsForm {
    pub fn new() -> Self {
        Self {
            list: RwSignal::new(Load::Loading),
            tab: RwSignal::new("check".into()),
            one: RwSignal::new(None),
            page: RwSignal::new(Load::Loading),
            comment: RwSignal::new(String::new()),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            picking: RwSignal::new(false),
            picked: RwSignal::new(Vec::new()),
            menu: RwSignal::new(false),
            closing: RwSignal::new(false),
            reopen: ReopenForm::new(),
        }
    }

    /// Another task's.
    pub fn clear(&self) {
        self.list.set(Load::Loading);
        self.tab.set("check".into());
        self.clear_one();
        self.picking.set(false);
        self.picked.set(Vec::new());
        self.menu.set(false);
        self.closing.set(false);
    }

    /// Nobody is opened, or somebody else.
    pub fn clear_one(&self) {
        self.one.set(None);
        self.page.set(Load::Loading);
        self.comment.set(String::new());
        self.failed.set(None);
        self.saving.set(false);
    }
}

impl Default for HandsForm {
    fn default() -> Self {
        Self::new()
    }
}

/// Whom an email goes to: accounts with their names, and how the list calls them.
pub type Email = Callback<(Vec<(String, String)>, String)>;

/// Whom to reopen a task for.
#[derive(Clone, Debug)]
pub struct Ask {
    pub task: String,
    /// Whether everyone may be chosen.
    pub may_all: bool,
    pub only: Option<(String, Vec<String>)>,
    /// The people first, not everyone.
    pub some: bool,
}

#[derive(Clone, Copy)]
pub struct HandActs {
    pub open_one: Callback<String>,
    pub done: Callback<()>,
    pub ask: Callback<Ask>,
    pub close: Callback<()>,
    pub edit: Callback<String>,
    pub email: Email,
    pub task: Callback<String>,
    pub open: Opens,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

fn tab_of(h: &HandIn) -> &'static str {
    match h.state {
        State::Handed => "check",
        State::Done => "done",
        _ => "missing",
    }
}

/// Its name: a person's, or "Team 4".
pub fn who_of(lang: Lang, h: &HandIn) -> String {
    match (&h.team, &h.name) {
        (Some(m), _) => team_name(lang, m),
        (None, Some(n)) => n.clone(),
        _ => String::new(),
    }
}

/// How one stands. `bare`: the date alone, where the tab already says it (a phone).
fn line_of(lang: Lang, h: &HandIn, bare: bool) -> String {
    let at = h.at.as_deref();
    match h.state {
        State::Handed => match (&h.by, at) {
            (Some(by), Some(at)) => listed(lang, [by.clone(), moment(lang, at)]),
            (_, Some(at)) if bare && !h.late => moment(lang, at),
            _ => handed(lang, at, h.late),
        },
        State::Done => done(lang, h.done_at.as_deref()),
        State::Reopened => say(
            lang,
            "ls-reopened-until",
            [("when", moment(lang, h.until.as_deref().unwrap_or_default()))],
        ),
        _ => t(lang, "ls-not-handed", None),
    }
}

/// How one stands in a list of everyone.
fn stands(lang: Lang, h: &HandIn) -> String {
    match h.state {
        State::Handed => handed(lang, h.at.as_deref(), h.late),
        State::Done => t(lang, "ls-done", None),
        _ => line_of(lang, h, false),
    }
}

/// "Task 3. 31 of 58 handed in. Closes Sat 12 Dec, 23:59".
fn list_line(lang: Lang, l: &HandIns, phone: bool) -> String {
    let key = if l.task.for_team {
        "hi-n-of-teams"
    } else {
        "hi-n-of"
    };
    let end = match (&l.closed_at, &l.task.due) {
        (Some(at), _) => Some(closed(lang, Some(at), l.closed_by.as_deref())),
        (None, Some(at)) if l.task.state == State::Closed => Some(closed(lang, Some(at), None)),
        (None, Some(at)) if !phone && l.task.state == State::Open => {
            Some(say(lang, "hi-closes", [("when", moment(lang, at))]))
        }
        _ => None,
    };
    sentences(
        [
            short(lang, l.task.n, &l.task.title),
            n_of(lang, key, l.handed, l.of),
        ]
        .into_iter()
        .chain(end),
    )
}

/// The accounts of these, with their names, and what an email says it went to.
fn mail_of(lang: Lang, all: &[HandIn]) -> (Vec<(String, String)>, String) {
    let mut people = Vec::new();
    let mut teams = Vec::new();
    for h in all {
        let name = who_of(lang, h);
        if h.team.is_some() {
            teams.push(name.clone());
        }
        for (i, p) in h.people.iter().enumerate() {
            let name = if i == 0 { name.clone() } else { String::new() };
            people.push((p.clone(), name));
        }
    }
    (people, listed(lang, teams))
}

fn table(
    lang: Lang,
    c: &crate::shared::export::Chosen,
    l: &HandIns,
    rows: &[&HandIn],
) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let at = |v: &Option<String>| match v {
        Some(v) if c.pdf => moment(lang, v),
        Some(v) => v.replace('T', " "),
        None => String::new(),
    };
    let columns: [Column<HandIn>; 4] = [
        ("hi-who", 2.0, Name, &|h| who_of(c.lang, h)),
        ("hi-how", 1.6, Plain, &|h| match h.state {
            State::Handed if h.late => t(c.lang, "hi-late", None),
            State::Handed => t(c.lang, "ls-handed", None),
            _ => stands(c.lang, h),
        }),
        ("hi-handed-on", 1.8, Plain, &|h| at(&h.at)),
        ("hi-done-on", 1.8, Plain, &|h| at(&h.done_at)),
    ];
    let line = list_line(c.lang, l, false);
    list_table(c, "hi-title", line, "hi-who", rows, &columns)
}

/// The ⋯ of the list: what is done to the whole task.
#[component]
fn Menu(form: HandsForm, acts: HandActs, list: HandIns, export: ExportForm) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let id = StoredValue::new(list.task.id.clone());
    let (may, any) = (list.may_edit, !list.list.is_empty());
    let over = list.task.state == State::Closed;
    let row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body" on:click=move |_| { form.menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let ask = move |some: bool| {
        Callback::new(move |()| {
            acts.ask.run(Ask {
                task: id.get_value(),
                may_all: may,
                only: None,
                some,
            });
        })
    };
    let rows = move || {
        view! {
            {may.then(|| row("hi-edit", Callback::new(move |()| acts.edit.run(id.get_value()))))}
            {(may && !over).then(|| row("te-close-now", Callback::new(move |()| form.closing.set(true))))}
            {(may && over).then(|| row("hi-open-again", ask(false)))}
            {any.then(|| view! {
                {row("hi-reopen-some", ask(true))}
                {row("hi-select", Callback::new(move |()| { form.picked.set(Vec::new()); form.picking.set(true) }))}
                {row("xp-export", Callback::new(move |()| export.start(String::new())))}
            })}
        }
    };
    (may || any).then(|| {
        view! {
            <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" && form.menu.get_untracked() { ev.stop_propagation(); form.menu.set(false) }>
                <IconButton icon=Icon::More label=tr("inv-more") on_click=Callback::new(move |()| form.menu.update(|o| *o = !*o)) />
                <Show when=move || form.menu.get()>
                    <div class="menu-away" on:click=move |_| form.menu.set(false)></div>
                    <div class="menu md-menu" role="menu" aria-label=tr("inv-more")>{rows()}</div>
                </Show>
            </span>
        }
    })
}

/// A row to tick: the box, a name and how they stand.
#[component]
pub fn TickRow(
    id: String,
    name: String,
    line: String,
    picked: RwSignal<Vec<String>>,
) -> impl IntoView {
    let on = RwSignal::new(picked.with_untracked(|p| p.contains(&id)));
    Effect::new(move |was: Option<bool>| {
        let now = on.get();
        if was.is_some_and(|w| w != now) {
            picked.update(|p| {
                p.retain(|x| *x != id);
                if now {
                    p.push(id.clone());
                }
            });
        }
        now
    });
    // The box answers its own clicks.
    let toggle = move |ev: web_sys::MouseEvent| {
        let own = ev
            .target()
            .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
            .is_some_and(|e| e.closest(".check").ok().flatten().is_some());
        if !own {
            on.update(|o| *o = !*o);
        }
    };
    view! {
        <div class="row hi-tick" on:click=toggle>
            <Checkbox checked=on label=Signal::stored(name.clone()) />
            <span class="row-text">
                <span class="row-title t-body-strong" dir="auto">{name}</span>
                <span class="row-caption t-label-regular">{line}</span>
            </span>
        </div>
    }
}

/// The list itself.
#[component]
pub fn HandList(
    form: HandsForm,
    acts: HandActs,
    /// The workshop's tasks, to choose another on PC.
    #[prop(into)]
    tasks: Signal<Vec<SelectOption>>,
    /// A mentor's, for their team: named after the task, without the three lists.
    #[prop(optional)]
    team: bool,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ready = move || match form.list.get() {
        Load::Ready(l) => Some(l),
        _ => None,
    };
    let title = move || {
        let lang = ui.lang.get();
        if form.picking.get() {
            return say(
                lang,
                "hi-n-selected",
                [("n", form.picked.with(Vec::len).to_string())],
            );
        }
        match ready() {
            Some(l) if team => named(lang, l.task.n, &l.task.title),
            _ => t(lang, "hi-title", None),
        }
    };
    let export = ExportForm::new("hand-ins", &["hi-how", "hi-handed-on", "hi-done-on"]);
    let more = move || {
        (!form.picking.get())
            .then(ready)
            .flatten()
            .map(|l| view! { <Menu form=form acts=acts list=l export=export /> })
    };
    let all = Signal::derive(move || ready().map(|l| l.list).unwrap_or_default());
    // On PC another task's hand-ins are a choice away.
    let task = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(l) = ready()
            && task.get_untracked() != l.task.id
        {
            task.set(l.task.id);
        }
    });
    let back = Callback::new(move |()| {
        if form.picking.get_untracked() {
            form.picking.set(false);
        } else {
            acts.back.run(());
        }
    });
    let picked_rows = move || {
        let has = form.picked.get();
        all.get()
            .into_iter()
            .filter(|h| has.contains(&h.who))
            .collect::<Vec<_>>()
    };
    let foot = move || {
        let lang = ui.lang.get();
        let n = form.picked.with(Vec::len);
        let nobody = Signal::derive(move || offline.get() || form.picked.with(Vec::is_empty));
        let reopen = say(lang, "hi-reopen-for", [("who", n.to_string())]);
        view! {
            <div class="hi-foot hi-foot-short" class:at-foot=phone>
                <Button label=tr("hi-email") kind=ButtonKind::Secondary disabled=nobody
                    on_click=Callback::new(move |()| acts.email.run(mail_of(lang, &untrack(picked_rows)))) />
                <Button label=reopen disabled=nobody on_click=Callback::new(move |()| {
                    let who = form.picked.get_untracked();
                    let task = untrack(ready).map(|l| l.task.id).unwrap_or_default();
                    acts.ask.run(Ask { task, may_all: false, only: Some((who.len().to_string(), who)), some: false });
                }) />
            </div>
        }
    };
    let rows = move |l: &HandIns| {
        let lang = ui.lang.get();
        let tab = form.tab.get();
        let shown: Vec<HandIn> = l
            .list
            .iter()
            .filter(|h| team || tab_of(h) == tab)
            .cloned()
            .collect();
        if shown.is_empty() {
            let (title, body) = match tab.as_str() {
                "missing" => (t(lang, "hi-none-missing", None), String::new()),
                "check" if l.handed > 0 => (
                    t(lang, "hi-none-left", None),
                    t(lang, "hi-none-left-body", None),
                ),
                "done" if l.handed > 0 => (t(lang, "hi-none-done", None), String::new()),
                _ => {
                    let body = l.task.due.as_deref().map(|at| {
                        let (day, time) = at.split_once('T').unwrap_or((at, ""));
                        say(
                            lang,
                            "hi-none-body",
                            [
                                ("task", short(lang, l.task.n, &l.task.title)),
                                ("day", moment(lang, day)),
                                ("time", time.to_string()),
                            ],
                        )
                    });
                    (t(lang, "hi-none", None), body.unwrap_or_default())
                }
            };
            return view! { <StateBlock icon=Icon::Workshop title=title body=body /> }.into_any();
        }
        let missing = shown.clone();
        let mail = (!team && tab == "missing" && missing.len() > 1).then(|| {
            let label = say(lang, "hi-email-n", [("n", missing.len().to_string())]);
            let said = sentences([
                short(lang, l.task.n, &l.task.title),
                t(lang, "ls-not-handed", None),
            ]);
            view! {
                <div class="hi-foot hi-foot-wide" class:at-foot=phone>
                    <Button label=label kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |()| acts.email.run((mail_of(lang, &missing).0, said.clone()))) />
                </div>
            }
        });
        let rows = shown
            .into_iter()
            .map(|h| {
                let (who, here) = (h.who.clone(), h.who.clone());
                let caption = if team {
                    stands(lang, &h)
                } else {
                    line_of(lang, &h, phone)
                };
                view! {
                    <ListRow title=who_of(lang, &h) caption=caption end=RowEnd::Chevron
                        selected=Signal::derive(move || !phone && form.one.with(|o| o.as_ref() == Some(&here)))
                        on_click=Callback::new(move |()| acts.open_one.run(who.clone())) />
                }
            })
            .collect_view();
        view! { <ListCard>{rows}</ListCard>{mail} }.into_any()
    };
    let body = move || {
        let lang = ui.lang.get();
        let l = match form.list.get() {
            Load::Loading => return skeleton(5).into_any(),
            Load::Error(code) => return not_loaded(lang, "hi-error", code, acts.retry),
            Load::Ready(l) => l,
        };
        if form.picking.get() {
            let rows = l
                .list
                .iter()
                .map(|h| {
                    view! { <TickRow id=h.who.clone() name=who_of(lang, h) line=stands(lang, h) picked=form.picked /> }
                })
                .collect_view();
            return view! { <ListCard>{rows}</ListCard>{foot} }.into_any();
        }
        let missing = l.of.saturating_sub(l.to_check + l.done);
        let numbers = [l.to_check, l.done, missing];
        let tabs = (!team).then(|| {
            let tabs = TABS
                .into_iter()
                .zip(numbers)
                .map(|(tab, n)| {
                    let label = t(lang, &format!("hi-tab-{tab}"), None);
                    let label = if n > 0 { format!("{label} {n}") } else { label };
                    view! {
                        <button type="button" class="view t-label" aria-pressed=move || (form.tab.get() == tab).to_string()
                            on:click=move |_| form.tab.set(tab.into())>{label}</button>
                    }
                })
                .collect_view();
            view! { <div class="views">{tabs}</div> }
        });
        let line = if team {
            let team = l.task.team.as_ref().map(|m| team_name(lang, m));
            sentences(
                team.into_iter()
                    .chain([n_of(lang, "hi-n-of", l.handed, l.of)]),
            )
        } else {
            list_line(lang, &l, phone)
        };
        view! {
            <p class="t-body ls-line">{line}</p>
            {(!phone && !team).then(|| view! {
                {move || (tasks.with(Vec::len) > 1).then(|| view! {
                    <div class="hi-task">
                        <Select label=tr("hi-task") options=tasks value=task on_pick=acts.task />
                    </div>
                })}
            })}
            {tabs}
            {move || rows(&l)}
        }
        .into_any()
    };
    let head = move || {
        view! {
            <h1 class="t-large-title" dir="auto">{title}</h1>
            {move || form.one.with(Option::is_none).then(|| form.failed.get().map(failed_note)).flatten()}
        }
    };
    let row = move |lang: Lang, h: &HandIn| ExportRow {
        id: h.who.clone(),
        title: who_of(lang, h),
        line: stands(lang, h),
    };
    let window = export_list(export, all, "xp-people", row, move |c, rows| {
        let l = untrack(ready).unwrap_or_default();
        table(c.lang, c, &l, rows)
    });
    let tail = view! { <CloseQuestion form=form acts=acts />{window} };
    if team || phone {
        return view! {
            <Page phone=phone on_back=back end=Some(view! { {more} }.into_any())>
                {(!phone).then(|| view! {
                    <div class="hi-title">
                        {head()}{more}
                        {move || form.picking.get().then(|| view! { <IconButton icon=Icon::Close label=tr("profile-cancel") on_click=back /> })}
                    </div>
                })}
                {phone.then(head)}
                {body}
            </Page>
            {tail}
        }
        .into_any();
    }
    view! {
        <aside class="ls ls-side hi-side">
            <div class="ls-side-head">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                <div class="hi-title">{head()}{more}</div>
            </div>
            {body}
        </aside>
        {tail}
    }
    .into_any()
}

#[component]
fn CloseQuestion(form: HandsForm, acts: HandActs) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let body = Signal::derive(move || {
        let lang = ui.lang.get();
        let left = match form.list.get() {
            Load::Ready(l) => l.of.saturating_sub(l.handed),
            _ => 0,
        };
        let seen = t(lang, "hi-close-body", None);
        if left == 0 {
            return seen;
        }
        format!(
            "{} {seen}",
            super::task_words::count(lang, "hi-close-left", left)
        )
    });
    view! {
        <Sheet open=form.closing title=tr("hi-close") body=body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("ls-not-yet") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.closing.set(false)) />
                <Button label=tr("hi-close-now") on_click=Callback::new(move |()| { form.closing.set(false); acts.close.run(()) }) />
            }.into_any())>
            ""
        </Sheet>
    }
}

/// One hand-in. `task`: its title leads the line under the name (a mentor's, P3.06).
#[component]
pub fn HandInView(
    form: HandsForm,
    acts: HandActs,
    #[prop(optional)] task: bool,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let body = move || {
        let lang = ui.lang.get();
        let p = match form.page.get() {
            Load::Loading => return skeleton(3).into_any(),
            Load::Error(code) => return not_loaded(lang, "hi-one-error", code, acts.retry),
            Load::Ready(p) => p,
        };
        let l = p.task.clone();
        // A team's hand-in is the team's; one person's has their first name on its buttons.
        let (name, called) = match (&p.person, &l.team) {
            (None, Some(m)) => {
                let name = team_name(lang, m);
                let inside = match &m.name {
                    Some(n) => n.clone(),
                    None => say(lang, "hi-team-in", [("n", m.n.to_string())]),
                };
                (name, inside)
            }
            (Some(n), _) if p.people.len() == 1 => (n.clone(), first_name(n)),
            (Some(n), _) => (n.clone(), n.clone()),
            _ => (String::new(), String::new()),
        };
        let has = p.work.is_some();
        let by = p.work.as_ref().and_then(|w| w.by.clone());
        let by = by.filter(|_| p.person.is_none());
        let line = match l.state {
            State::Handed | State::Done => over_work(lang, &l, by.as_deref()),
            State::Reopened => {
                let until = l.until.as_deref().unwrap_or_default();
                say(lang, "ls-reopened-until", [("when", moment(lang, until))])
            }
            State::Closed => {
                let when = l.due.as_deref().map(|at| closed(lang, Some(at), None));
                sentences([t(lang, "ls-not-handed", None)].into_iter().chain(when))
            }
            _ => t(lang, "ls-not-handed", None),
        };
        let line = if task {
            sentences([named(lang, l.n, &l.title), line])
        } else {
            line
        };
        let work = p.work.clone().unwrap_or_default();
        let files = work.files.clone();
        let off = Signal::derive(move || offline.get() || form.saving.get());
        let mail = HandIn {
            who: p.who.clone(),
            name: p.person.clone(),
            team: l.team.clone().filter(|_| p.person.is_none()),
            people: p.people.clone(),
            ..HandIn::default()
        };
        let ask = {
            let (task, who, called) = (l.id.clone(), p.who.clone(), called.clone());
            Callback::new(move |()| {
                acts.ask.run(Ask {
                    task: task.clone(),
                    may_all: false,
                    only: Some((called.clone(), vec![who.clone()])),
                    some: false,
                });
            })
        };
        let again = say(lang, "hi-reopen-for", [("who", called.clone())]);
        let email = move || {
            let mail = mail.clone();
            view! {
                <Button label=tr("hi-email") kind=ButtonKind::Secondary disabled=offline
                    on_click=Callback::new(move |()| acts.email.run(mail_of(lang, std::slice::from_ref(&mail)))) />
            }
        };
        let foot = match l.state {
            State::Handed => view! {
                <Button label=again kind=ButtonKind::Secondary disabled=off on_click=ask />
                <Button label=tr("ls-done") busy=form.saving disabled=offline on_click=acts.done />
            }
            .into_any(),
            State::Done => {
                view! { <Button label=again kind=ButtonKind::Secondary disabled=off on_click=ask /> }.into_any()
            }
            // Still open: there is nothing to open again.
            State::Open | State::Overdue => email().into_any(),
            _ => view! {
                {email()}
                <Button label=again disabled=off on_click=ask />
            }
            .into_any(),
        };
        let comment = match l.state {
            State::Handed => Some(
                view! {
                    <div class="hi-comment"><TextArea label=say(lang, "hi-comment-for", [("who", called)]) value=form.comment disabled=form.saving /></div>
                }
                .into_any(),
            ),
            State::Done => work.comment.clone().map(|c| {
                view! {
                    <div class="ls-comment">
                        {work.done_by.clone().map(|n| view! { <p class="t-label ls-line">{n}</p> })}
                        <p class="t-body" dir="auto">{c}</p>
                    </div>
                }
                .into_any()
            }),
            _ => None,
        };
        view! {
            {move || form.failed.get().map(failed_note)}
            {move || offline.get().then(|| offline_note(t(ui.lang.get(), "hi-offline", None)))}
            <h1 class="t-large-title" dir="auto">{name}</h1>
            <p class="t-body ls-line">{line}</p>
            {has.then(|| view! {
                {work.note.clone().map(|n| view! { <p class="t-body" class:ls-line=phone class:ls-ink=!phone dir="auto">{n}</p> })}
                <FileRows files=files on_open=acts.open handed=true />
            })}
            {comment}
            <div class="hi-foot" class:at-foot=phone>{foot}</div>
        }
        .into_any()
    };
    view! { <Page phone=phone on_back=acts.back>{body}</Page> }
}

/// The page in Workshop management: a phone shows one or the other, the PC both.
#[component]
pub fn HandsScreen(
    form: HandsForm,
    acts: HandActs,
    #[prop(into)] tasks: Signal<Vec<SelectOption>>,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let one = Memo::new(move |_| form.one.with(Option::is_some));
    if phone {
        return (move || {
            if one.get() {
                view! { <HandInView form=form acts=acts offline=offline phone=true /> }.into_any()
            } else {
                view! { <HandList form=form acts=acts tasks=tasks offline=offline phone=true /> }
                    .into_any()
            }
        })
        .into_any();
    }
    let close = Callback::new(move |()| form.clear_one());
    // Beside it a click on empty space closes it too, but never on a comment being written.
    let away = move |ev: web_sys::MouseEvent| {
        if on_empty(&ev) && one.get_untracked() && form.comment.with_untracked(String::is_empty) {
            close.run(());
        }
    };
    view! {
        <div class="ls-split" on:click=away>
            <HandList form=form acts=acts tasks=tasks offline=offline phone=false />
            {move || (one.get() && !form.picking.get()).then(|| view! {
                <section class="hi-one">
                    <PanelClose on_close=close />
                    <HandInView form=form acts=acts offline=offline phone=false />
                </section>
            })}
        </div>
    }
    .into_any()
}

/// "Reopen for Amina", or "Reopen hand-ins for" everyone or the people chosen.
#[component]
pub fn ReopenSheet(form: ReopenForm, on_reopen: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let picker = RwSignal::new(false);
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        match form.only.get() {
            Some((who, _)) => say(lang, "hi-reopen-for", [("who", who)]),
            None => t(lang, "hi-reopen-title", None),
        }
    });
    let until = Signal::derive(move || {
        let at = format!("{}T{}", form.day.get(), form.time.get());
        moment(ui.lang.get(), &at)
    });
    let everyone = Memo::new(move |_| form.how.with(|h| h == "everyone"));
    let how = move |key: &'static str, value: &'static str| {
        view! {
            <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=move || form.how.get() == value
                aria-checked=move || (form.how.get() == value).to_string()
                on:click=move |_| form.how.set(value.into())>{tr(key)}</button>
        }
    };
    let people = move || {
        let lang = ui.lang.get();
        match form.list.get() {
            Load::Loading => (0..3)
                .map(|_| view! { <SkeletonRow /> })
                .collect_view()
                .into_any(),
            Load::Error(code) => failed_note(sentences([
                t(lang, "hi-error", None),
                say(lang, "ls-code", [("code", code)]),
            ]))
            .into_any(),
            Load::Ready(all) => {
                let rows = all
                    .iter()
                    .map(|h| {
                        view! { <TickRow id=h.who.clone() name=who_of(lang, h) line=stands(lang, h) picked=form.picked /> }
                    })
                    .collect_view();
                view! { <div class="hi-people"><ListCard>{rows}</ListCard></div> }.into_any()
            }
        }
    };
    let nobody = Signal::derive(move || {
        form.only.with(Option::is_none) && !everyone.get() && form.picked.with(Vec::is_empty)
    });
    let go = Signal::derive(move || {
        let lang = ui.lang.get();
        if form.only.with(Option::is_some) {
            return t(lang, "hi-reopen", None);
        }
        if everyone.get() {
            return t(lang, "hi-reopen-all", None);
        }
        let n = form.picked.with(Vec::len).to_string();
        say(lang, "hi-reopen-for", [("who", n)])
    });
    view! {
        <Sheet open=form.open title=title form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                {move || form.only.with(Option::is_some).then(|| view! {
                    <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.open.set(false)) />
                })}
                <Button label=go disabled=nobody busy=form.busy on_click=on_reopen />
            }.into_any())>
            {move || form.failed.get().map(failed_note)}
            {move || (form.only.with(Option::is_none)).then(|| view! {
                {move || form.may_all.get().then(|| view! {
                    <div class="choice hi-how" role="radiogroup" aria-label=title>
                        {how("hi-everyone", "everyone")}
                        {how("hi-choose", "some")}
                    </div>
                })}
                {move || (!everyone.get()).then(people)}
            })}
            <PickBox label=tr("hi-until") shown=until on_click=Callback::new(move |()| picker.set(true)) />
        </Sheet>
        <DateTimeSheet open=picker day=form.day starts=form.time ends=RwSignal::new(String::new())
            marked=Signal::stored(Vec::<String>::new()) focus=RwSignal::new("date") single=true />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::learning::{TaskLine, TeamWords};

    fn bare(s: &str) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn the_line_says_how_many_and_until_when() {
        let mut l = HandIns {
            task: TaskLine {
                n: Some(3),
                due: Some("2026-12-12T23:59".into()),
                ..TaskLine::default()
            },
            of: 58,
            handed: 31,
            ..HandIns::default()
        };
        assert_eq!(
            bare(&list_line(Lang::En, &l, false)),
            "Task 3. 31 of 58 handed in. Closes Sat 12 Dec, 23:59"
        );
        assert_eq!(
            bare(&list_line(Lang::En, &l, true)),
            "Task 3. 31 of 58 handed in"
        );
        l.closed_at = Some("2026-12-11T18:00".into());
        l.closed_by = Some("Lina Kaci".into());
        assert_eq!(
            bare(&list_line(Lang::En, &l, true)),
            "Task 3. 31 of 58 handed in. Closed by Lina Kaci, Fri 11 Dec, 18:00"
        );
    }

    #[test]
    fn a_teams_hand_in_goes_to_all_of_it() {
        let team = HandIn {
            who: "t".into(),
            team: Some(TeamWords {
                n: 4,
                ..TeamWords::default()
            }),
            people: vec!["a".into(), "b".into()],
            by: Some("Sara Meziane".into()),
            at: Some("2026-12-16T20:10".into()),
            state: State::Handed,
            ..HandIn::default()
        };
        assert_eq!(
            line_of(Lang::En, &team, false),
            "Sara Meziane, Wed 16 Dec, 20:10"
        );
        let (people, said) = mail_of(Lang::En, std::slice::from_ref(&team));
        assert_eq!(people.len(), 2);
        assert_eq!(bare(&said), "Team 4");
        assert_eq!(tab_of(&team), "check");
    }
}
