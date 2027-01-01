//! P6.19 A project from the inside (238:77513): its tasks, its team and what it is, for who is
//! on it and for its mentor, who adds tasks, checks what is handed in and adds people. On PC
//! the tasks with "Waiting for you" and the team beside them (238:78204).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::learning::{State, TaskLine, TaskPage};
use wameedh_supa::projects::{Mate, Row, Space};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RichRead, RowEnd, Sheet, SkeletonRow,
    StateBlock, TextArea, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::contact_page::said_part;
use crate::screens::contacts::{capital, not_loaded, offline_line};
use crate::screens::no_posts::Finder;
use crate::screens::projects::FoundPeople;
use crate::screens::task_words::{day, names, say, sentences};
use crate::screens::ticket::failure;
use crate::screens::workshop_task_files::Opens;
use crate::screens::workshop_task_page::{HandedIn, TaskView, WorkActs, WorkForm, over_work};
use crate::shared::direction::dir_of;
use crate::shared::load::Load;
use crate::shared::names::first_name;
use wameedh_supa::learning::Named;
use wameedh_words::note::comma;

pub type SpaceState = Load<Space>;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Tasks,
    Team,
    About,
}

/// What its windows hold: somebody being added or changed, and leaving.
#[derive(Clone, Copy)]
pub struct SpaceForm {
    pub tab: RwSignal<Tab>,
    pub adding: RwSignal<bool>,
    pub finder: Finder,
    /// Who was found and pressed: id and name.
    pub picked: RwSignal<Option<(String, String)>>,
    pub part: RwSignal<String>,
    /// Somebody of the team, pressed by the mentor.
    pub mate: RwSignal<Option<Mate>>,
    pub mate_open: RwSignal<bool>,
    pub taking_off: RwSignal<bool>,
    pub leaving: RwSignal<bool>,
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// The mentor's word on what was handed in.
    pub comment: RwSignal<String>,
}

impl SpaceForm {
    pub fn new() -> Self {
        Self {
            tab: RwSignal::new(Tab::Tasks),
            adding: RwSignal::new(false),
            finder: Finder::new(),
            picked: RwSignal::new(None),
            part: RwSignal::new(String::new()),
            mate: RwSignal::new(None),
            mate_open: RwSignal::new(false),
            taking_off: RwSignal::new(false),
            leaving: RwSignal::new(false),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            comment: RwSignal::new(String::new()),
        }
    }

    pub fn clear(&self) {
        for s in [
            self.adding,
            self.mate_open,
            self.taking_off,
            self.leaving,
            self.busy,
        ] {
            s.set(false);
        }
        self.failed.set(None);
        self.comment.set(String::new());
    }

    pub fn add(&self) {
        self.finder.words.set(String::new());
        self.picked.set(None);
        self.part.set(String::new());
        self.failed.set(None);
        self.adding.set(true);
    }

    pub fn change(&self, m: Mate) {
        self.part.set(m.part.clone().unwrap_or_default());
        self.mate.set(Some(m));
        self.failed.set(None);
        self.mate_open.set(true);
    }
}

impl Default for SpaceForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct Acts {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    pub task: Callback<String>,
    pub new_task: Callback<()>,
    /// Who asks to join.
    pub requests: Callback<()>,
    /// Somebody's profile: id and name.
    pub person: Callback<(String, String)>,
    /// Adds who was picked, or writes the part of the mate that is open.
    pub mate: Callback<()>,
    pub take_off: Callback<()>,
    pub leave: Callback<()>,
    /// The projects to join, for who is on none.
    pub projects: Callback<()>,
}

/// "Omar and Meriem", or "Everyone".
pub fn who_of(lang: Lang, l: &TaskLine) -> String {
    if l.everyone {
        return t(lang, "psp-everyone", None);
    }
    let first: Vec<Named> =
        l.to.iter()
            .map(|p| Named {
                id: p.id.clone(),
                name: first_name(&p.name).to_string(),
            })
            .collect();
    names(lang, &first)
}

fn on_day(lang: Lang, key: &str, at: &str) -> String {
    say(lang, key, [("when", day(lang, at))])
}

/// "Omar and Meriem. By Sun 13 Dec", "Omar. Handed in Mon 7 Dec".
pub fn task_line(lang: Lang, l: &TaskLine) -> String {
    let when = match l.state {
        State::Done => l
            .done_at
            .as_deref()
            .map(|at| on_day(lang, "psp-validated-on", at)),
        State::Handed => l.at.as_deref().map(|at| on_day(lang, "psp-handed-on", at)),
        State::Overdue => l.due.as_deref().map(|at| on_day(lang, "ls-was-due", at)),
        _ => l.due.as_deref().map(|at| on_day(lang, "psp-by", at)),
    };
    let who = Some(who_of(lang, l)).filter(|w| !w.is_empty());
    sentences(who.into_iter().chain(when))
}

fn standing(l: &TaskLine) -> &'static str {
    match l.state {
        State::Done => "psp-validated",
        State::Handed => "psp-handed",
        State::Reopened => "ls-reopened",
        _ => "psp-to-do",
    }
}

/// Its first letter small, inside a sentence; "PCB routing" keeps its capitals.
fn lower(title: &str) -> String {
    let mut c = title.chars();
    match (c.next(), c.next()) {
        (Some(a), Some(b)) if a.is_uppercase() && (b.is_lowercase() || b.is_whitespace()) => a
            .to_lowercase()
            .chain(std::iter::once(b))
            .chain(c)
            .collect(),
        _ => title.to_string(),
    }
}

/// "Next: wire the soil sensor, by Sun 13 Dec".
pub fn next_line(lang: Lang, r: &Row) -> Option<String> {
    let n = r.next.as_ref()?;
    let what = say(lang, "psp-next", [("task", lower(&n.title))]);
    Some(match &n.due {
        Some(at) => format!(
            "{what}{}{}",
            comma(lang),
            say(lang, "psp-by-in", [("when", day(lang, at))])
        ),
        None => what,
    })
}

fn to_check(s: &Space) -> impl Iterator<Item = &TaskLine> {
    s.tasks.iter().filter(|l| l.state == State::Handed)
}

/// The space itself. `called`: the project's name as the hub has it, until it is read.
#[component]
pub fn ProjectSpace(
    #[prop(into)] state: Signal<SpaceState>,
    form: SpaceForm,
    acts: Acts,
    #[prop(into)] me: Signal<Option<String>>,
    #[prop(into)] called: Signal<String>,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let space = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(s) => Some(s.clone()),
            _ => None,
        })
    });
    let runs = Memo::new(move |_| space.with(|s| s.as_ref().is_some_and(|s| s.runs)));
    let name = Memo::new(move |_| {
        space
            .with(|s| s.as_ref().map(|s| s.name.clone()))
            .unwrap_or_else(|| called.get())
    });
    let segment = move |tab: Tab, key: &'static str| {
        view! {
            <button type="button" class="pj-segment t-label" aria-pressed=move || (form.tab.get() == tab).to_string()
                on:click=move |_| form.tab.set(tab)>{tr(key)}</button>
        }
    };
    let segments = move || {
        view! {
            <div class="pj-segments" role="group" aria-label=name>
                {segment(Tab::Tasks, "psp-tasks")}
                {segment(Tab::Team, "psp-team")}
                {segment(Tab::About, "psp-about")}
            </div>
        }
    };
    let old = move || offline.get().then(|| offline_line(ui.lang.get(), None));
    let new_task = move |kind: ButtonKind| {
        move || {
            runs.get().then(|| {
                view! { <Button label=tr("psp-new-task") kind=kind disabled=offline on_click=acts.new_task /> }
            })
        }
    };
    // What waits for the mentor: who asks to join, and what was handed in.
    let waiting = move |counted: bool| {
        move || {
            let lang = ui.lang.get();
            let s = space.get().filter(|s| s.runs)?;
            let checks = to_check(&s).count();
            // The one that waits the longest.
            let first = to_check(&s)
                .min_by(|a, b| a.at.cmp(&b.at))
                .map(|l| l.id.clone());
            let asked = (s.waiting > 0).then(|| {
                let n = if counted {
                    super::task_words::count(lang, "prj-n-waiting", s.waiting)
                } else {
                    s.waiting.to_string()
                };
                view! { <ListRow title=tr("prj-requests") caption=n end=RowEnd::Chevron on_click=acts.requests /> }
            });
            let handed = first.map(|id| {
                view! {
                    <ListRow title=tr("psp-to-check") caption=checks.to_string() end=RowEnd::Chevron
                        on_click=Callback::new(move |()| acts.task.run(id.clone())) />
                }
            });
            (asked.is_some() || handed.is_some())
                .then(|| view! { <ListCard>{asked}{handed}</ListCard> })
        }
    };
    let tasks = move |s: &Space| {
        let lang = ui.lang.get();
        if s.tasks.is_empty() {
            let body = match (&s.mentor, s.runs) {
                (Some(m), false) => say(
                    lang,
                    "psp-none-body",
                    [("name", first_name(&m.name).to_string())],
                ),
                _ => String::new(),
            };
            return view! { <StateBlock icon=Icon::Workshop title=tr("psp-none") body=body /> }
                .into_any();
        }
        let rows = s
            .tasks
            .iter()
            .map(|l| {
                let id = l.id.clone();
                let waits = l.state.takes();
                view! {
                    <div class="pj-row">
                        <button type="button" class="pj-open" on:click=move |_| acts.task.run(id.clone())>
                            <span class="pj-words">
                                <span class="t-headline" dir=dir_of(&l.title)>{l.title.clone()}</span>
                                <span class="t-caption pj-quiet">{task_line(lang, l)}</span>
                            </span>
                            <span class="t-label pj-stands" class:pj-quiet=!waits>{t(lang, standing(l), None)}</span>
                            <IconView icon=Icon::Chevron size=20 />
                        </button>
                    </div>
                }
            })
            .collect_view();
        view! { <div class="pj-rows">{rows}</div> }.into_any()
    };
    let team = move |s: &Space| {
        let lang = ui.lang.get();
        let mine = me.get();
        let called = move |id: &str, name: &str| {
            if mine.as_deref() == Some(id) {
                say(lang, "psp-you", [("name", name.to_string())])
            } else {
                name.to_string()
            }
        };
        let mentor = s.mentor.as_ref().map(|m| {
            let one = (m.id.clone(), m.name.clone());
            view! {
                <ListRow title=called(&m.id, &m.name) caption=tr("prj-mentor") end=RowEnd::Chevron
                    on_click=Callback::new(move |()| acts.person.run(one.clone())) />
            }
        });
        let runs = s.runs;
        let mates = s
            .team
            .iter()
            .map(|m| {
                let of = m.clone();
                let press = Callback::new(move |()| {
                    if runs {
                        form.change(of.clone());
                    } else {
                        acts.person.run((of.id.clone(), of.name.clone()));
                    }
                });
                let title = called(&m.id, &m.name);
                match m.part.clone().filter(|p| !p.is_empty()) {
                    Some(part) => view! { <ListRow title=title caption=part end=RowEnd::Chevron on_click=press /> }.into_any(),
                    None => view! { <ListRow title=title end=RowEnd::Chevron on_click=press /> }.into_any(),
                }
            })
            .collect_view();
        view! {
            <ListCard>{mentor}{mates}</ListCard>
            {runs.then(|| view! {
                <div><Button label=tr("psp-add") kind=ButtonKind::Secondary disabled=offline on_click=Callback::new(move |()| form.add()) /></div>
            })}
        }
        .into_any()
    };
    let about = move |s: &Space| {
        let lang = ui.lang.get();
        let dir = dir_of(&wameedh_supa::text::plain(&s.objective));
        let objective = (!s.objective.is_empty()).then(|| {
            view! { <div class="t-body pj-objective" dir=dir><RichRead blocks=s.objective.clone() /></div> }
        });
        let repository = s.repository.clone().map(|r| {
            let to = format!("https://github.com/{r}");
            view! {
                <ListRow title=tr("psp-repository") caption=r end=RowEnd::Chevron
                    on_click=Callback::new(move |()| { crate::shared::drive::open_link(&to); }) />
            }
        });
        let started = Day::parse(&s.started).map(|d| {
            let on = format!("{} {}", d.short_with_weekday(lang), d.year);
            view! { <ListRow title=tr("psp-started") end=RowEnd::Value(Signal::stored(capital(&on))) /> }
        });
        let parts: Vec<_> = s.parts.iter().map(|p| said_part(lang, p)).collect();
        view! {
            {objective}
            <ListCard>{repository}{started}{parts}</ListCard>
            {s.inside.then(|| view! {
                <div><Button label=tr("psp-leave") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |()| {
                    form.failed.set(None);
                    form.leaving.set(true);
                }) /></div>
            })}
        }
        .into_any()
    };
    let body = move || {
        let lang = ui.lang.get();
        let tab = form.tab.get();
        match state.get() {
            Load::Loading => view! {
                <div class="ib-loading" role="status" aria-label=tr("psp-loading")>
                    {(0..4).map(|_| view! { <SkeletonRow /> }).collect_view()}
                </div>
            }
            .into_any(),
            Load::Error(code) if code == "W-404" => view! {
                <StateBlock icon=Icon::Projects title=tr("prj-gone") body=tr("prj-gone-body")
                    action=Box::new(move || view! {
                        <Button label=tr("prj-all") kind=ButtonKind::Secondary on_click=acts.projects />
                    }.into_any()) />
            }
            .into_any(),
            Load::Error(code) => not_loaded(lang, "psp-error", code, acts.retry),
            Load::Ready(s) => match tab {
                Tab::Tasks => tasks(&s),
                Tab::Team => team(&s),
                Tab::About => about(&s),
            },
        }
    };
    let sheets = view! { <SpaceSheets space=space form=form acts=acts /> };
    if phone {
        return view! {
            <div class="auth-nav give-nav ct-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                <span class="ls-nav-end">{new_task(ButtonKind::Quiet)}</span>
            </div>
            <div class="pj-page">
                <p class="t-label pj-quiet">{tr("prj-yours")}</p>
                <h1 class="t-large-title" dir=move || dir_of(&name.get())>{name}</h1>
                {old}
                {segments}
                {move || (form.tab.get() == Tab::Tasks).then(|| waiting(true))}
                {body}
            </div>
            {sheets}
        }
        .into_any();
    }
    let side = move || {
        let s = space.get()?;
        let waits = waiting(false)().map(|card| {
            view! { <h2 class="t-label pj-quiet">{tr("psp-waiting")}</h2>{card} }
        });
        let team = (form.tab.get() != Tab::Team && !s.team.is_empty()).then(|| {
            let rows = s
                .team
                .iter()
                .map(|m| {
                    let part = m.part.clone().unwrap_or_default();
                    view! { <ListRow title=m.name.clone() end=RowEnd::Value(Signal::stored(part)) /> }
                })
                .collect_view();
            view! { <h2 class="t-label pj-quiet">{tr("psp-team")}</h2><ListCard>{rows}</ListCard> }
        });
        (waits.is_some() || team.is_some())
            .then(|| view! { <aside class="pj-side">{waits}{team}</aside> })
    };
    let repository = move || {
        let to = space.with(|s| s.as_ref()?.repository.clone())?;
        let to = format!("https://github.com/{to}");
        Some(view! {
            <Button label=tr("psp-repository") kind=ButtonKind::Quiet
                on_click=Callback::new(move |()| { crate::shared::drive::open_link(&to); }) />
        })
    };
    view! {
        <div class="pj-pane pj-space">
            <header class="pj-top">
                <h1 class="t-large-title" dir=move || dir_of(&name.get())>{name}</h1>
                {repository}
                {new_task(ButtonKind::Primary)}
            </header>
            {old}
            <div class="pj-two">
                <div class="pj-main">{segments}{body}</div>
                {side}
            </div>
        </div>
        {sheets}
    }
    .into_any()
}

/// Adding somebody, changing their part or taking them off, and leaving.
#[component]
fn SpaceSheets(
    #[prop(into)] space: Signal<Option<Space>>,
    form: SpaceForm,
    acts: Acts,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let of = move || {
        space.with(|s| {
            s.as_ref().map_or_else(Default::default, |s| {
                let mentor = s.mentor.as_ref().map(|m| first_name(&m.name).to_string());
                (s.name.clone(), mentor, s.repository.is_some())
            })
        })
    };
    let mate = move || {
        form.mate
            .with(|m| m.as_ref().map(|m| m.name.clone()))
            .unwrap_or_default()
    };
    let not_saved = move || {
        let key = match form.failed.with(|f| f.as_deref() == Some("D-409")) {
            true => "psp-no-place",
            false => "prj-not-saved",
        };
        failure(ui.lang.get(), key, form.failed.get())
    };
    let leave_says = Signal::derive(move || {
        let lang = ui.lang.get();
        let (_, mentor, repository) = of();
        let told = mentor.map(|m| say(lang, "psp-leave-told", [("name", m)]));
        let stays = t(
            lang,
            if repository {
                "psp-leave-repository"
            } else {
                "psp-leave-stays"
            },
            None,
        );
        told.into_iter()
            .chain([stays])
            .collect::<Vec<_>>()
            .join(" ")
    });
    let profile = Callback::new(move |()| {
        form.mate_open.set(false);
        if let Some(m) = form.mate.get_untracked() {
            acts.person.run((m.id, m.name));
        }
    });
    let ask_off = Callback::new(move |()| {
        form.mate_open.set(false);
        form.failed.set(None);
        form.taking_off.set(true);
    });
    view! {
        <Sheet open=form.adding title=Signal::derive(move || say(ui.lang.get(), "psp-add-to", [("project", of().0)])) form=true
            actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.adding.set(false)) />
                <Button label=tr("psp-add-do") busy=form.busy disabled=Signal::derive(move || form.picked.with(Option::is_none)) on_click=acts.mate />
            }.into_any())>
            <TextField label=tr("prj-find-mentor") value=form.finder.words autocomplete="off" />
            <FoundPeople finder=form.finder picked=form.picked />
            <TextField label=tr("psp-part") value=form.part autocomplete="off" />
            {not_saved}
        </Sheet>
        <Sheet open=form.mate_open title=Signal::derive(mate) form=true
            actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.mate_open.set(false)) />
                <Button label=tr("wb-save") busy=form.busy on_click=acts.mate />
            }.into_any())>
            <TextField label=tr("psp-part") value=form.part autocomplete="off" />
            <ListCard>
                <ListRow title=tr("prj-profile") end=RowEnd::Chevron on_click=profile />
                <ListRow title=tr("psp-take-off") destructive=true end=RowEnd::Nothing on_click=ask_off />
            </ListCard>
            {not_saved}
        </Sheet>
        <Sheet open=form.taking_off
            title=Signal::derive(move || say(ui.lang.get(), "psp-take-off-title", [("name", first_name(&mate()).to_string()), ("project", of().0)]))
            body=tr("psp-take-off-body") confirm_dialog=true actions=Box::new(move || view! {
                {not_saved}
                <Button label=tr("psp-take-off") kind=ButtonKind::Destructive busy=form.busy on_click=acts.take_off />
                <Button label=tr("profile-cancel") kind=ButtonKind::Secondary on_click=Callback::new(move |()| form.taking_off.set(false)) />
            }.into_any()) />
        <Sheet open=form.leaving title=Signal::derive(move || say(ui.lang.get(), "psp-leave-title", [("project", of().0)])) body=leave_says
            form=true confirm_dialog=true actions_start=true actions=Box::new(move || view! {
                <Button label=tr("profile-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.leaving.set(false)) />
                <Button label=tr("psp-leave-do") kind=ButtonKind::Destructive busy=form.busy on_click=acts.leave />
            }.into_any())>
            {not_saved}
        </Sheet>
    }
}

/// Me's row, for who is on no project (238:78137).
#[component]
pub fn NoProject(on_back: Callback<()>, on_see: Callback<()>, phone: bool) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    view! {
        {phone.then(|| view! {
            <div class="auth-nav give-nav ct-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=on_back /></div>
        })}
        <div class="pj-page">
            <StateBlock icon=Icon::Workshop title=tr("psp-not-in") body=""
                action=Box::new(move || view! {
                    <Button label=tr("psp-see") kind=ButtonKind::Secondary on_click=on_see />
                }.into_any()) />
        </div>
    }
}

#[derive(Clone, Copy)]
pub struct TaskActs {
    pub back: Callback<()>,
    pub retry: Callback<()>,
    pub open: Opens,
    /// The mentor changes the task.
    pub edit: Callback<()>,
    /// Validated, or opened again.
    pub check: Callback<bool>,
    pub work: WorkActs,
}

/// A task of the project: handing it in, or for the mentor what was handed in.
#[component]
pub fn ProjectTask(
    #[prop(into)] state: Signal<Load<TaskPage>>,
    form: SpaceForm,
    work: WorkForm,
    acts: TaskActs,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let runs = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(p) if p.runs)));
    let edit = move || {
        runs.get().then(|| {
            view! { <Button label=tr("prj-edit") kind=ButtonKind::Quiet disabled=offline on_click=acts.edit /> }
        })
    };
    let checked = Callback::new(move |p: TaskPage| {
        (p.runs && !p.may).then(|| {
            view! { <CheckBox page=p form=form on_open=acts.open on_check=acts.check offline=offline /> }
                .into_any()
        })
    });
    let page = view! {
        <TaskView state=state form=work acts=acts.work on_open=acts.open on_back=acts.back on_retry=acts.retry
            offline=offline phone=phone end=edit checked=checked />
    };
    if phone {
        return page.into_any();
    }
    view! {
        <div class="pj-pane pj-task">
            <nav class="pj-task-bar">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=acts.back />
                <span class="ls-nav-end">{edit}</span>
            </nav>
            {page}
        </div>
    }
    .into_any()
}

/// What was handed in, for the mentor: a word if they want, then validated or opened again.
#[component]
fn CheckBox(
    page: TaskPage,
    form: SpaceForm,
    on_open: Opens,
    /// Validated, or opened again.
    on_check: Callback<bool>,
    #[prop(into)] offline: Signal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let l = page.line.clone();
    let work = page.work.clone()?;
    let (title, called) = match l.to.as_slice() {
        [one] => {
            let first = first_name(&one.name).to_string();
            (
                say(lang, "psp-their-work", [("name", first.clone())]),
                first,
            )
        }
        _ => (
            t(lang, "psp-team-work", None),
            t(lang, "psp-the-team", None),
        ),
    };
    let stands = match l.state {
        State::Reopened => t(lang, "ls-reopened", None),
        State::Done => sentences([t(lang, "psp-validated", None)]),
        _ => over_work(lang, &l, None),
    };
    let off = Signal::derive(move || offline.get() || form.busy.get());
    let acts = match l.state {
        State::Handed => Some(
            view! {
                <div class="hi-comment"><TextArea label=say(lang, "prj-word-for", [("name", called)]) value=form.comment disabled=form.busy /></div>
                <div class="hi-foot">
                    <Button label=tr("psp-reopen") kind=ButtonKind::Secondary disabled=off on_click=Callback::new(move |()| on_check.run(false)) />
                    <Button label=tr("psp-validate") busy=form.busy disabled=offline on_click=Callback::new(move |()| on_check.run(true)) />
                </div>
            }
            .into_any(),
        ),
        State::Done => Some(
            view! {
                <div class="hi-foot">
                    <Button label=tr("psp-reopen") kind=ButtonKind::Secondary busy=form.busy disabled=offline on_click=Callback::new(move |()| on_check.run(false)) />
                </div>
            }
            .into_any(),
        ),
        _ => None,
    };
    Some(view! {
        <section class="ls-work">
            <div class="ls-work-head">
                <h2 class="t-headline">{title}</h2>
                <span class="t-label">{stands}</span>
            </div>
            <HandedIn work=work for_team=l.for_team done=true on_open=on_open />
            {acts.map(|a| view! { <div class="ls-work-acts">{move || failure(ui.lang.get(), "prj-not-saved", form.failed.get())}{a}</div> })}
        </section>
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::projects::Next;

    fn bare(s: &str) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    fn named(name: &str) -> Named {
        Named {
            id: name.into(),
            name: name.into(),
        }
    }

    #[test]
    fn a_task_says_who_does_it_and_by_when() {
        let mut l = TaskLine {
            to: vec![named("Omar Bensaid"), named("Meriem Kaci")],
            due: Some("2026-12-13T23:59".into()),
            ..TaskLine::default()
        };
        assert_eq!(
            bare(&task_line(Lang::En, &l)),
            "Omar and Meriem. By Sun 13 Dec"
        );
        l.state = State::Handed;
        l.to.pop();
        l.at = Some("2026-12-07T19:00".into());
        assert_eq!(bare(&task_line(Lang::En, &l)), "Omar. Handed in Mon 7 Dec");
        l.state = State::Done;
        l.everyone = true;
        l.done_at = Some("2026-12-01T10:00".into());
        assert_eq!(
            bare(&task_line(Lang::En, &l)),
            "Everyone. Validated Tue 1 Dec"
        );
    }

    #[test]
    fn the_next_task_inside_a_sentence() {
        let next = |title: &str| {
            let r = Row {
                next: Some(Next {
                    title: title.into(),
                    due: Some("2026-12-13T23:59".into()),
                }),
                ..Row::default()
            };
            bare(&next_line(Lang::En, &r).unwrap())
        };
        assert_eq!(
            next("Wire the soil sensor"),
            "Next: wire the soil sensor, by Sun 13 Dec"
        );
        assert_eq!(next("PCB routing"), "Next: PCB routing, by Sun 13 Dec");
    }
}
