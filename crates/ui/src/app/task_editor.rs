//! A task's editor (P3.04), opened from Workshop management and from a mentor's team: what
//! there is to choose from, saving, closing, reopening and deleting.

use super::{Nav, Screen, checks, workshop_task_files};
use crate::screens::hand_ins::Ask;
use crate::screens::task_editor::{EditorActs, TaskEditor, TaskForm};
use crate::screens::task_words::say;
use crate::shared::leaving::Leaving;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::Supa;
use wameedh_supa::auth::Session;
use wameedh_supa::learning::{Named, Whose};
use wameedh_supa::projects::Mate;
use wameedh_supa::session_content::Attached;
use wameedh_supa::workshop_tasks::{Scope, Task, Tasks};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: RwSignal<bool>,
    /// Who opened it: that page shows it.
    pub on: RwSignal<Host>,
    /// The workshop, and the task: by its id, or a new one with whom it is for.
    pub edit: Callback<(Host, String, Task)>,
    /// Closes it without asking.
    pub shut: Callback<()>,
    /// Counts what was saved or deleted, and whether the last was deleted.
    pub saved: RwSignal<u32>,
    pub deleted: RwSignal<Option<String>>,
    pub screen: Screen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Host {
    Tasks,
    Learning,
    /// The project space (P6.19): the place is a project, not a workshop.
    Project,
}

impl Host {
    fn whose(self) -> Whose {
        match self {
            Host::Project => Whose::Project,
            _ => Whose::Workshop,
        }
    }
}

pub fn ids(files: &[Attached]) -> Vec<String> {
    files.iter().filter_map(|f| f.file.clone()).collect()
}

/// What a project's task can be made of, and the one that is changed.
async fn of_project(
    supa: &Supa,
    s: &Session,
    project: &str,
    task: &str,
) -> Result<Tasks, ErrorCode> {
    let all = supa.project_space(s, project).await?;
    let known = match task {
        "" => None,
        id => Some(supa.project_task_page(s, id).await?),
    };
    let tasks = known.into_iter().map(|p| Task {
        scope: if p.line.everyone {
            Scope::All
        } else {
            Scope::People
        },
        to: p.line.to.iter().map(|x| x.id.clone()).collect(),
        names: p.line.to.iter().map(|x| x.name.clone()).collect(),
        handed: u32::from(p.work.is_some()),
        id: p.line.id,
        title: p.line.title,
        due: p.line.due,
        body: p.body,
        files: p.files,
        ..Task::default()
    });
    let person = |m: &Mate| Named {
        id: m.id.clone(),
        name: m.name.clone(),
    };
    Ok(Tasks {
        project: true,
        may_all: true,
        people: all.team.iter().map(person).collect(),
        tasks: tasks.collect(),
        id: all.id,
        name: all.name,
        now: all.now,
        limits: all.limits,
        ..Tasks::default()
    })
}

pub fn start(nav: Nav, checks: checks::Section) -> Section {
    let Nav {
        account,
        ui,
        offline,
        ..
    } = nav;
    let form = TaskForm::new();
    let workshop = RwSignal::new(None::<String>);
    let on = RwSignal::new(Host::Tasks);
    let whose = move || on.get_untracked().whose();
    let asked = StoredValue::new(Task::default());
    let saved = RwSignal::new(0u32);
    let deleted = RwSignal::new(None::<String>);
    let sent = workshop_task_files::SentNow::new();
    let is_open = move |w: &str| {
        form.open.get_untracked() && workshop.with_untracked(|o| o.as_deref() == Some(w))
    };
    // What it says when it opens; read again after closing or reopening, what is written stays.
    let load = move |keeps: bool| {
        let Some(w) = workshop.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) if whose() == Whose::Project => {
                    let id = asked.with_value(|t| t.id.clone());
                    of_project(&supa, &s, &w, &id).await
                }
                Ok((supa, s)) => supa.workshop_tasks(&s, &w).await,
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                return;
            }
            let of = asked.get_value();
            match got {
                Ok(all) => {
                    let known = all.tasks.iter().find(|x| x.id == of.id).cloned();
                    if keeps {
                        if let Some(now) = known {
                            form.was.update(|x| {
                                x.state = now.state;
                                x.closed_at = now.closed_at;
                                x.closed_by = now.closed_by;
                                x.handed = now.handed;
                                // Reopening sets another end.
                                if x.due != now.due {
                                    x.due = now.due.clone();
                                    if let Some((d, t)) =
                                        now.due.as_deref().and_then(|d| d.split_once('T'))
                                    {
                                        form.day.set(d.into());
                                        form.time.set(t.into());
                                    }
                                }
                            });
                        }
                        return;
                    }
                    if !of.id.is_empty() && known.is_none() {
                        form.of.set(Load::Error(ErrorCode::D500.as_str().into()));
                        return;
                    }
                    form.fill(&all, &known.unwrap_or(of));
                    form.of.set(Load::Ready(all));
                }
                Err(code) if !keeps => form.of.set(Err(code).into()),
                Err(_) => {}
            }
        });
    };
    let tidy = move || {
        let kept = form.was.with_untracked(|w| ids(&w.files));
        let unused: Vec<String> = sent
            .take()
            .into_iter()
            .filter(|id| !kept.contains(id))
            .collect();
        if let Some(w) = workshop.get_untracked() {
            workshop_task_files::tidy(account, (whose(), w), unused);
        }
    };
    let edit = Callback::new(move |(host, w, of): (Host, String, Task)| {
        tidy();
        on.set(host);
        form.of.set(Load::Loading);
        form.was.set(of.clone());
        form.failed.set(None);
        asked.set_value(of);
        workshop.set(Some(w));
        form.open.set(true);
        load(false);
    });
    // Closed: what was sent and isn't in the task goes to the trash.
    Effect::new(move |was: Option<bool>| {
        let now = form.open.get();
        if was == Some(true) && !now {
            tidy();
            form.content.fill(None, None);
        }
        now
    });
    let shut = Callback::new(move |()| form.open.set(false));
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            form.open.set(false);
        }
        who
    });
    // Reopened from its own window.
    Effect::new(move |was: Option<u32>| {
        let now = checks.changed.get();
        if was.is_some_and(|w| w != now) && form.open.get_untracked() {
            load(true);
        }
        now
    });
    let failed = move |key: &'static str, code: ErrorCode| {
        let said = say(
            ui.lang.get_untracked(),
            key,
            [("code", code.as_str().to_string())],
        );
        form.failed.set(Some(said));
    };

    let save = Callback::new(move |()| {
        if form.saving.get_untracked() {
            return;
        }
        form.tried.set(true);
        form.failed.set(None);
        let (Some(task), Some(w)) = (form.task(), workshop.get_untracked()) else {
            return;
        };
        form.saving.set(true);
        let of = whose();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) if of == Whose::Project => {
                    supa.save_project_task(&s, &w, &task).await
                }
                Ok((supa, s)) => supa.save_workshop_task(&s, &w, &task).await.map(|_| ()),
                Err(code) => Err(code),
            };
            if !is_open(&w) {
                saved.update(|n| *n += 1);
                return;
            }
            form.saving.set(false);
            match got {
                Ok(()) => {
                    // Files taken off a task that had them go too.
                    let before = form.was.with_untracked(|x| ids(&x.files));
                    let now = ids(&task.files);
                    let gone = before.into_iter().filter(|f| !now.contains(f)).collect();
                    workshop_task_files::tidy(account, (of, w), gone);
                    form.was.set(task);
                    form.open.set(false);
                    saved.update(|n| *n += 1);
                }
                Err(code) => failed("te-failed", code),
            }
        });
    });
    let id = move || form.was.with_untracked(|w| w.id.clone());
    let delete = Callback::new(move |()| {
        let (task, Some(w)) = (id(), workshop.get_untracked()) else {
            return;
        };
        form.saving.set(true);
        form.failed.set(None);
        let of = whose();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) if of == Whose::Project => supa.delete_project_task(&s, &task).await,
                Ok((supa, s)) => supa.delete_workshop_task(&s, &task).await,
                Err(code) => Err(code),
            };
            let here = is_open(&w);
            if here {
                form.saving.set(false);
            }
            match got {
                Ok(()) => {
                    form.open.set(false);
                    deleted.set(Some(task));
                    saved.update(|n| *n += 1);
                }
                Err(code) if here => failed("te-delete-failed", code),
                Err(_) => {}
            }
        });
    });
    let close = Callback::new(move |()| {
        let task = id();
        form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.close_task(&s, &task).await,
                Err(code) => Err(code),
            };
            match got {
                // The lists read again, and this page with them.
                Ok(()) => checks.changed.update(|n| *n += 1),
                Err(code) => failed("hi-close-failed", code),
            }
        });
    });
    let reopen = Callback::new(move |()| {
        checks.ask.run(Ask {
            task: id(),
            may_all: true,
            only: None,
            some: false,
        });
    });
    let acts = EditorActs {
        attach: workshop_task_files::attach(
            account,
            form.content,
            move || {
                workshop
                    .get_untracked()
                    .filter(|_| form.open.get_untracked())
                    .map(|w| (whose(), w))
            },
            sent,
        ),
        save,
        delete,
        close,
        reopen,
        retry: Callback::new(move |()| {
            form.of.set(Load::Loading);
            load(false);
        }),
    };
    let changed = form.changed();
    let screen = Screen::new(move |phone| {
        let leaving = Leaving::page(form.open, changed, form.saving.into());
        view! { <TaskEditor form=form acts=acts leaving=leaving offline=offline phone=phone /> }
            .into_any()
    });
    Section {
        open: form.open,
        on,
        edit,
        shut,
        saved,
        deleted,
        screen,
    }
}
