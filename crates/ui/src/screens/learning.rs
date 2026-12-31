//! P3.01 The learning space of a workshop (94:2063, PC 94:2189): the team, what is due next,
//! then the sessions down the copper trace with their tasks. On PC the trace stays at the
//! left and what is open is beside it. Also P3.07 A session (96:2193) and P3.03 The team
//! (99:2356). The other pages of the space have their own files.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::learning::{SessionPage, Space, State, TaskLine, TaskPage, TeamPage, TeamWords};
use wameedh_supa::session_content::Attached;
use wameedh_supa::workshop_tasks::{MyPeople, PersonWork};

use crate::addresses::Learn;
use crate::app::Ui;
use crate::controls::{
    Button, IconButton, ListCard, ListRow, RowEnd, SectionHeader, SkeletonCard, SkeletonRow,
    StateBlock, TextFiles,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contacts::not_loaded;
use crate::screens::task_words::{
    count, due, named, names, say, sentences, session_name, session_when, short, standing,
    team_line, team_name,
};
use crate::screens::workshop_task_files::{FileRows, Words};
use crate::screens::workshop_task_page::{TaskView, WorkActs, WorkForm};
use crate::shared::load::Load;

/// What the pages of the space show.
#[derive(Clone, Copy)]
pub struct Pages {
    pub space: RwSignal<Load<Space>>,
    /// What is open over the trace, the last one on top; nothing on a phone: the trace.
    pub path: RwSignal<Vec<Learn>>,
    pub session: RwSignal<Load<SessionPage>>,
    pub task: RwSignal<Load<TaskPage>>,
    pub team: RwSignal<Load<TeamPage>>,
    pub people: RwSignal<Load<MyPeople>>,
    pub person: RwSignal<Load<PersonWork>>,
    pub work: WorkForm,
    /// A session's file that didn't open.
    pub failed: RwSignal<Option<String>>,
}

impl Pages {
    /// What shows. On PC the last session begun, before anything is chosen.
    pub fn top(&self, phone: bool) -> Option<Learn> {
        let chosen = self.path.with(|p| p.last().cloned());
        if chosen.is_some() || phone {
            return chosen;
        }
        self.space.with(|s| match s {
            Load::Ready(s) => {
                let last = s.sessions.iter().rev().find(|x| x.begun)?;
                Some(Learn::Session(last.id.clone()))
            }
            _ => None,
        })
    }

    pub fn new() -> Self {
        Self {
            space: RwSignal::new(Load::Loading),
            path: RwSignal::new(Vec::new()),
            session: RwSignal::new(Load::Loading),
            task: RwSignal::new(Load::Loading),
            team: RwSignal::new(Load::Loading),
            people: RwSignal::new(Load::Loading),
            person: RwSignal::new(Load::Loading),
            work: WorkForm::new(),
            failed: RwSignal::new(None),
        }
    }
}

impl Default for Pages {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    /// Opens over what is open; Back comes back to it.
    pub go: Callback<Learn>,
    /// From the trace: instead of what is open.
    pub pick: Callback<Learn>,
    pub back: Callback<()>,
    pub retry: Callback<()>,
    pub open: Callback<Attached>,
    pub open_session: Callback<Attached>,
    pub work: WorkActs,
    /// What shows a session's pictures and plays its videos.
    pub text: Option<TextFiles>,
}

/// "You're offline…", in its line over a page.
pub fn offline_note(text: impl IntoView + 'static) -> impl IntoView {
    view! {
        <p class="form-message t-label-regular" role="status">
            <IconView icon=Icon::Offline size=18 /><span>{text}</span>
        </p>
    }
}

/// What went wrong, over what it is about.
pub fn failed_note(text: String) -> impl IntoView {
    view! {
        <p class="form-message form-message-error t-label-regular" role="alert">
            <IconView icon=Icon::Alert size=18 /><span>{text}</span>
        </p>
    }
}

pub fn skeleton(rows: usize) -> impl IntoView {
    view! { <div class="wm-loading">{(0..rows).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }
}

/// What still waits for the reader, the soonest first; past its end comes last.
fn waiting(tasks: &[TaskLine]) -> Vec<TaskLine> {
    let mut all: Vec<TaskLine> = tasks.iter().filter(|l| l.state.takes()).cloned().collect();
    all.sort_by_key(|l| {
        let at = match l.state {
            State::Reopened => l.until.clone(),
            _ => l.due.clone(),
        };
        (l.state == State::Overdue, at.is_none(), at)
    });
    all
}

/// The task due next, on its raised card. `numbered`: over a session, with "Task 3".
#[component]
fn NowCard(line: TaskLine, on_open: Option<Callback<()>>, numbered: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let title = line.title.clone();
    let shown = line.clone();
    let words = move || {
        let lang = ui.lang.get();
        let l = &shown;
        match &l.reopened_by {
            Some(by) if l.state == State::Reopened && !numbered => {
                say(lang, "ls-reopened-by", [("name", by.clone())])
            }
            _ if numbered && l.n.is_some() => sentences([short(lang, l.n, ""), due(lang, l)]),
            _ => due(lang, l),
        }
    };
    let whole = line.state == State::Reopened && !numbered;
    view! {
        <section class="ls-now">
            <p class="t-label">{words}</p>
            <h2 class="t-title" dir="auto">{move || if whole { named(ui.lang.get(), line.n, &title) } else { title.clone() }}</h2>
            {on_open.map(|go| view! {
                <div class="ls-now-open">
                    <Button label=Signal::derive(move || t(ui.lang.get(), "ls-open", None)) on_click=go />
                </div>
            })}
        </section>
    }
}

/// A task as a row: its title, then its team and when it is due, or how it stands.
#[component]
fn TaskRow(line: TaskLine, runs: bool, on_open: Callback<()>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let l = StoredValue::new(line);
    let title = Signal::derive(move || l.with_value(|l| named(ui.lang.get(), l.n, &l.title)));
    let line = Signal::derive(move || {
        let lang = ui.lang.get();
        l.with_value(|l| {
            let team = l.team.as_ref().map(|m| team_name(lang, m));
            sentences(team.into_iter().chain([standing(lang, l, runs).0]))
        })
    });
    view! { <ListRow title=title caption=line end=RowEnd::Chevron on_click=on_open /> }
}

/// What a session or a team is asked for: the next due on its card, the rest in rows.
#[component]
fn Asked(
    tasks: Vec<TaskLine>,
    runs: bool,
    numbered: bool,
    /// The card alone, without the tasks that wait for nothing.
    due_only: bool,
    #[prop(into)] offline: Signal<bool>,
    go: Callback<Learn>,
) -> impl IntoView {
    let due = if runs { Vec::new() } else { waiting(&tasks) };
    let first = due.first().cloned();
    let id = first.as_ref().map(|l| l.id.clone());
    let others: Vec<TaskLine> = if due_only {
        due.into_iter().skip(1).collect()
    } else {
        tasks
            .into_iter()
            .filter(|l| Some(&l.id) != id.as_ref())
            .collect()
    };
    let rows = (!others.is_empty()).then(|| {
        let rows = others
            .into_iter()
            .map(|l| {
                let to = Learn::Task(l.id.clone());
                view! { <TaskRow line=l runs=runs on_open=Callback::new(move |()| go.run(to.clone())) /> }
            })
            .collect_view();
        view! { <ListCard>{rows}</ListCard> }
    });
    view! {
        {first.map(|l| {
            let to = Learn::Task(l.id.clone());
            let open = Callback::new(move |()| go.run(to.clone()));
            move || view! {
                <NowCard line=l.clone() numbered=numbered on_open=(!offline.get()).then_some(open) />
            }
        })}
        {rows}
    }
}

/// The sessions with their tasks under them, then the tasks of no session.
#[component]
fn Trace(space: Space, on: Signal<Option<Learn>>, pick: Callback<Learn>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let runs = space.runs;
    let task = move |l: TaskLine| {
        let to = Learn::Task(l.id.clone());
        let here = to.clone();
        let filled = l.state == State::Done || runs && l.state == State::Closed;
        let l = StoredValue::new(l);
        let state = Memo::new(move |_| l.with_value(|l| standing(ui.lang.get(), l, runs)));
        view! {
            <li class="ls-stop ls-stop-task" class:ls-over=filled>
                <button type="button" class="ls-stop-open" aria-current=move || (on.get().as_ref() == Some(&here)).then_some("true")
                    on:click=move |_| pick.run(to.clone())>
                    <span class="t-body ls-ink" dir="auto">{move || l.with_value(|l| named(ui.lang.get(), l.n, &l.title))}</span>
                    <span class=move || if state.with(|s| s.1) { "t-label ls-ink" } else { "t-label-regular" }>{move || state.get().0}</span>
                </button>
            </li>
        }
    };
    let mut tasks = space.tasks;
    let stops = space
        .sessions
        .into_iter()
        .map(|s| {
            let its: Vec<TaskLine> = tasks
                .extract_if(.., |l| l.session.as_ref() == Some(&s.id))
                .collect();
            let to = Learn::Session(s.id.clone());
            let here = to.clone();
            let begun = s.begun;
            let s = StoredValue::new(s);
            view! {
                <li class="ls-stop" class:ls-over=begun>
                    <button type="button" class="ls-stop-open" aria-current=move || (on.get().as_ref() == Some(&here)).then_some("true")
                        on:click=move |_| pick.run(to.clone())>
                        <span class="t-label">{move || s.with_value(|s| session_when(ui.lang.get(), s, false))}</span>
                        <span class="t-body-strong" class:ls-ink=begun dir="auto">{move || s.with_value(|s| session_name(ui.lang.get(), s))}</span>
                    </button>
                </li>
                {its.into_iter().map(task).collect_view()}
            }
        })
        .collect_view();
    view! { <ol class="ls-trace">{stops}{tasks.into_iter().map(task).collect_view()}</ol> }
}

/// The teams of the reader: theirs, and those they mentor.
#[component]
fn Teams(
    own: Option<TeamWords>,
    mentors: Vec<TeamWords>,
    /// What is open beside it on PC: its row is marked, like a session's.
    on: Signal<Option<Learn>>,
    pick: Callback<Learn>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    if own.is_none() && mentors.is_empty() {
        return ().into_any();
    }
    let row = move |m: TeamWords, runs: bool| {
        let to = if runs {
            Learn::MyTeam(m.id.clone())
        } else {
            Learn::Team(m.id.clone())
        };
        let title = m.clone();
        let here = to.clone();
        let line = Signal::derive(move || {
            let lang = ui.lang.get();
            if runs {
                let n = (m.to_check > 0).then(|| count(lang, "mw-n-check", m.to_check));
                return sentences([t(lang, "ls-you-mentor", None)].into_iter().chain(n));
            }
            m.mentor.as_ref().map_or(String::new(), |x| {
                say(lang, "ls-mentor", [("name", x.name.clone())])
            })
        });
        view! {
            <ListRow title=Signal::derive(move || team_line(ui.lang.get(), &title)) caption=line
                selected=Signal::derive(move || on.with(|o| o.as_ref() == Some(&here)))
                end=RowEnd::Chevron on_click=Callback::new(move |()| pick.run(to.clone())) />
        }
    };
    view! {
        <ListCard>
            {own.map(|m| row(m, false))}
            {mentors.into_iter().map(|m| row(m, true)).collect_view()}
        </ListCard>
    }
    .into_any()
}

/// The space itself: a phone's whole page, the PC's column at the left.
#[component]
fn SpaceView(
    #[prop(into)] name: Signal<String>,
    pages: Pages,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let title = move || match pages.space.get() {
        Load::Ready(s) => s.name,
        _ => name.get(),
    };
    let repo = move || match pages.space.get() {
        Load::Ready(s) if phone => s.repo,
        _ => None,
    };
    let on = Signal::derive(move || pages.path.with(|p| p.first().cloned()).or(pages.top(phone)));
    let body = move || {
        let lang = ui.lang.get();
        match pages.space.get() {
            Load::Loading => skeleton(4).into_any(),
            Load::Error(code) => not_loaded(lang, "ls-error", code, acts.retry),
            Load::Ready(s) => {
                let bare = s.sessions.is_empty() && s.tasks.is_empty();
                let due = (phone && !s.runs).then(|| {
                    view! {
                        <Asked tasks=s.tasks.clone() runs=false numbered=false due_only=true offline=offline go=acts.pick />
                    }
                });
                view! {
                    <Teams own=s.team.clone() mentors=s.mentors.clone() on=on pick=acts.pick />
                    {due}
                    {if bare {
                        view! { <StateBlock icon=Icon::Workshop title=t(lang, "ls-none", None) body=t(lang, "ls-none-body", None) /> }.into_any()
                    } else {
                        view! { <Trace space=s on=on pick=acts.pick /> }.into_any()
                    }}
                }
                .into_any()
            }
        }
    };
    let github = Signal::derive(move || t(ui.lang.get(), "ls-github", None));
    let back = move || {
        view! { <IconButton icon=Icon::Back label=Signal::derive(move || t(ui.lang.get(), "go-back", None)) on_click=acts.back /> }
    };
    let head = move || {
        view! {
            <h1 class="t-large-title" dir="auto">{title}</h1>
            {move || (offline.get() && pages.space.with(|s| matches!(s, Load::Ready(_)))).then(|| view! {
                <p class="t-label ls-line" role="status">{t(ui.lang.get(), if phone { "ls-offline" } else { "ls-offline-pc" }, None)}</p>
            })}
        }
    };
    if phone {
        return view! {
            <div class="wm mw wm-phone ls">
                <nav class="auth-nav give-nav">
                    {back()}
                    {move || repo().map(|to| view! {
                        <span class="ls-nav-end">
                            <IconButton icon=Icon::GitHub label=github
                                on_click=Callback::new(move |()| acts.open.run(Attached { link: Some(to.clone()), ..Attached::default() })) />
                        </span>
                    })}
                </nav>
                {head()}
                {body}
            </div>
        }
        .into_any();
    }
    view! {
        <aside class="ls ls-side">
            <div class="ls-side-head">{back()}{head()}</div>
            {body}
        </aside>
    }
    .into_any()
}

/// A page opened from the space: with its own Back on a phone; on PC the one over the trace
/// leads out of it.
#[component]
pub fn Page(
    phone: bool,
    on_back: Callback<()>,
    /// At the end of the phone's bar.
    #[prop(optional_no_strip)]
    end: Option<AnyView>,
    children: Children,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    if !phone {
        return view! { <div class="ls ls-pane">{children()}</div> }.into_any();
    }
    view! {
        <div class="wm mw wm-phone ls">
            <nav class="auth-nav give-nav">
                <IconButton icon=Icon::Back label=Signal::derive(move || t(ui.lang.get(), "go-back", None)) on_click=on_back />
                {end.map(|e| view! { <span class="ls-nav-end">{e}</span> })}
            </nav>
            {children()}
        </div>
    }
    .into_any()
}

/// P3.07.
#[component]
fn SessionView(
    pages: Pages,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let runs = move || pages.space.with(|s| matches!(s, Load::Ready(s) if s.runs));
    let body = move || {
        let lang = ui.lang.get();
        match pages.session.get() {
            Load::Loading => view! { <SkeletonCard />{skeleton(5)} }.into_any(),
            Load::Error(code) => not_loaded(lang, "ls-session-error", code, acts.retry),
            Load::Ready(p) => {
                let has = !p.files.is_empty() || !p.body.is_empty();
                view! {
                    {move || (offline.get() && has).then(|| offline_note(
                        t(ui.lang.get(), if phone { "ls-session-offline" } else { "ls-session-offline-pc" }, None)))}
                    <p class="t-label ls-line">{session_when(lang, &p.line, true)}</p>
                    <h1 class="t-large-title" dir="auto">{session_name(lang, &p.line)}</h1>
                    {p.prepare.map(|x| view! { <p class="t-body ls-line" dir="auto">{x}</p> })}
                    <Asked tasks=p.tasks runs=runs() numbered=true due_only=false
                        offline=Signal::stored(false) go=acts.go />
                    <Words blocks=p.body files=acts.text />
                    {move || pages.failed.get().map(failed_note)}
                    <FileRows files=p.files on_open=acts.open_session />
                }
                .into_any()
            }
        }
    };
    view! { <Page phone=phone on_back=acts.back>{body}</Page> }
}

/// "Team 4. Mentor: Nour Hamidi".
fn team_head(lang: Lang, m: &TeamWords) -> String {
    let by = m
        .mentor
        .as_ref()
        .map(|x| say(lang, "ls-mentor", [("name", x.name.clone())]));
    sentences([team_name(lang, m)].into_iter().chain(by))
}

/// P3.03.
#[component]
fn TeamView(
    pages: Pages,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let known = move || match (pages.team.get(), pages.space.get()) {
        (Load::Ready(p), _) => Some(p.team),
        (_, Load::Ready(s)) => s.team,
        _ => None,
    };
    let body = move || {
        let lang = ui.lang.get();
        match pages.team.get() {
            Load::Loading => skeleton(6).into_any(),
            Load::Error(code) => not_loaded(lang, "ls-team-error", code, acts.retry),
            Load::Ready(p) => {
                let with = (!p.people.is_empty())
                    .then(|| say(lang, "ls-with", [("names", names(lang, &p.people))]));
                let job = match p.team.job.clone() {
                    Some(title) => view! {
                        <h1 class="t-large-title" dir="auto">{title}</h1>
                        <Words blocks=p.body files=None />
                    }
                    .into_any(),
                    None => {
                        let who = match &p.team.mentor {
                            Some(m) => say(lang, "ls-no-job-by", [("name", m.name.clone())]),
                            None => t(lang, "ls-no-job-body", None),
                        };
                        view! { <StateBlock icon=Icon::Workshop title=t(lang, "ls-no-job", None) body=who /> }
                            .into_any()
                    }
                };
                view! {
                    {job}
                    <Asked tasks=p.tasks runs=false numbered=false due_only=false
                        offline=Signal::stored(false) go=acts.go />
                    {(!p.files.is_empty()).then(|| view! { <SectionHeader title=t(lang, "ls-team-files", None) /> })}
                    {move || pages.work.failed.get().map(failed_note)}
                    <FileRows files=p.files on_open=acts.open />
                    {with.map(|w| view! { <p class="t-body ls-line">{w}</p> })}
                }
                .into_any()
            }
        }
    };
    view! {
        <Page phone=phone on_back=acts.back>
            {move || known().map(|m| view! { <p class="t-label ls-line">{team_head(ui.lang.get(), &m)}</p> })}
            {move || (offline.get() && pages.team.with(|s| matches!(s, Load::Ready(_))))
                .then(|| offline_note(t(ui.lang.get(), "offline-web", None)))}
            {body}
        </Page>
    }
}

#[component]
pub fn LearningScreen(
    /// The workshop's, before the space is read.
    #[prop(into)]
    name: Signal<String>,
    pages: Pages,
    acts: Acts,
    #[prop(into)] offline: Signal<bool>,
    /// What the pages of who runs it show (P3.05, P3.06).
    others: Callback<(Learn, bool), AnyView>,
    /// An editor open over the page: a task's, or the team's job.
    over: Callback<bool, Option<AnyView>>,
    phone: bool,
) -> impl IntoView {
    let top = Memo::new(move |_| pages.top(phone));
    let one = move |at: Learn| {
        match at {
        Learn::Space => ().into_any(),
        Learn::Session(_) => {
            view! { <SessionView pages=pages acts=acts offline=offline phone=phone /> }.into_any()
        }
        Learn::Task(_) => view! {
            <TaskView state=pages.task form=pages.work acts=acts.work on_open=acts.open on_back=acts.back
                on_retry=acts.retry offline=offline phone=phone />
        }
        .into_any(),
        Learn::Team(_) => {
            view! { <TeamView pages=pages acts=acts offline=offline phone=phone /> }.into_any()
        }
        other => others.run((other, phone)),
    }
    };
    if phone {
        return (move || match over.run(true).ok_or(top.get()) {
            Ok(editor) => editor,
            Err(Some(at)) if at != Learn::Space => one(at),
            _ => view! { <SpaceView name=name pages=pages acts=acts offline=offline phone=true /> }
                .into_any(),
        })
        .into_any();
    }
    view! {
        <div class="ls-split">
            <SpaceView name=name pages=pages acts=acts offline=offline phone=false />
            {move || over.run(false).or_else(|| top.get().map(one)).or_else(|| {
                pages.space.with(|s| matches!(s, Load::Loading))
                    .then(|| view! { <div class="ls ls-pane">{skeleton(5)}</div> }.into_any())
            })}
        </div>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_soonest_waits_first() {
        let l = |id: &str, state, due: Option<&str>, until: Option<&str>| TaskLine {
            id: id.into(),
            state,
            due: due.map(Into::into),
            until: until.map(Into::into),
            ..TaskLine::default()
        };
        let all = [
            l("free", State::Open, None, None),
            l("late", State::Overdue, Some("2026-12-01T23:59"), None),
            l("done", State::Done, Some("2026-12-02T23:59"), None),
            l("friday", State::Open, Some("2026-12-18T23:59"), None),
            l(
                "again",
                State::Reopened,
                Some("2026-12-03T23:59"),
                Some("2026-12-14T23:59"),
            ),
        ];
        let ids: Vec<String> = waiting(&all).into_iter().map(|l| l.id).collect();
        assert_eq!(ids, ["again", "friday", "free", "late"]);
    }
}
