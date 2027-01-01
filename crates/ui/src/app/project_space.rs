//! The project space (P6.19), beside the Projects hub: its tasks, handing them in, checking
//! them, the team, and leaving. What was opened is kept on the device, to show offline.

use super::task_editor::Host as EditorOn;
use super::{Nav, finder, handing, task_editor, workshop_task_files};
use crate::screens::contacts::not_loaded;
use crate::screens::learning::Page;
use crate::screens::learning::skeleton;
use crate::screens::project_space::{
    Acts, NoProject, ProjectSpace, ProjectTask, SpaceForm, TaskActs,
};
use crate::screens::projects::{Beside, HomeState};
use crate::screens::workshop_task_page::WorkForm;
use crate::shared::kept::shown_or_kept;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::learning::{TaskPage, Whose};
use wameedh_supa::projects::Space;
use wameedh_supa::workshop_tasks::{Scope, Task};

/// What is open: the project, and a task of it.
type At = Option<(String, Option<String>)>;

fn at_of(b: &Beside) -> At {
    match b {
        Beside::Space(p) => Some((p.clone(), None)),
        Beside::Task(p, t) => Some((p.clone(), Some(t.clone()))),
        _ => None,
    }
}

pub fn start(
    nav: Nav,
    beside: RwSignal<Beside>,
    home: RwSignal<HomeState>,
    editor: task_editor::Section,
    person: Callback<(String, String)>,
    // The lists of the hub: who left, who asks, the task to do next.
    changed: Callback<()>,
) -> Callback<bool, AnyView> {
    let Nav {
        account,
        offline,
        ui,
        ..
    } = nav;
    let space = RwSignal::new(Load::<Space>::Loading);
    let task = RwSignal::new(Load::<TaskPage>::Loading);
    let form = SpaceForm::new();
    let work = WorkForm::new();
    let at = Memo::new(move |_| beside.with(at_of));
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let project = move || at.with_untracked(|a| a.as_ref().map(|a| a.0.clone()));
    let task_id = move || at.with_untracked(|a| a.as_ref().and_then(|a| a.1.clone()));

    // Gone meanwhile, it says so; another failure leaves what shows.
    fn show<T: Clone + Send + Sync + 'static>(into: RwSignal<Load<T>>, new: Load<T>) {
        let ready = |l: &Load<T>| matches!(l, Load::Ready(_));
        let gone = matches!(&new, Load::Error(c) if c == "W-404");
        if ready(&new) || gone || !into.with_untracked(ready) {
            into.set(new);
        }
    }
    let load_space = move || {
        let (Some(id), Some(who)) = (project(), untrack(user)) else {
            return;
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.project_space(&s, &id).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() == Some(&who) && project().as_ref() == Some(&id) {
                show(
                    space,
                    shown_or_kept(got, &format!("wameedh.project_space.{who}.{id}")),
                );
            }
        });
    };
    let load_task = move || {
        let (Some(id), Some(who)) = (task_id(), untrack(user)) else {
            return;
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.project_task_page(&s, &id).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() == Some(&who) && task_id().as_ref() == Some(&id) {
                show(
                    task,
                    shown_or_kept(got, &format!("wameedh.project_task.{who}.{id}")),
                );
            }
        });
    };
    let again = move || {
        load_space();
        load_task();
        changed.run(());
    };
    let hands = handing::start(
        account,
        ui,
        work,
        task,
        Callback::new(move |()| {
            load_space();
            changed.run(());
        }),
    );

    // Another place: what was read of the last one goes.
    Effect::new(move |was: Option<At>| {
        let now = at.get();
        let was = was.flatten();
        if was == now {
            return now;
        }
        let of = |a: &At| a.as_ref().map(|a| a.0.clone());
        let editing = editor.on.get_untracked() == EditorOn::Project;
        if editing && editor.open.get_untracked() {
            editor.shut.run(());
        }
        hands.save.run(());
        if of(&was) != of(&now) {
            space.set(Load::Loading);
            form.tab.set(Default::default());
        }
        form.clear();
        load_space();
        let same = now
            .as_ref()
            .and_then(|a| a.1.as_deref())
            .is_some_and(|t| hands.is_for(t));
        if !same {
            hands.forget.run(());
            work.clear();
            task.set(Load::Loading);
        }
        load_task();
        now
    });
    // Somebody else's account: nothing of the last one stays.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            hands.forget.run(());
            work.clear();
            form.clear();
            space.set(Load::Loading);
            task.set(Load::Loading);
            load_space();
            load_task();
        }
        who
    });
    Effect::new(move |was: Option<bool>| {
        let off = offline.get();
        if was == Some(true) && !off {
            load_space();
            load_task();
        }
        off
    });
    Effect::new(move |was: Option<u32>| {
        let now = editor.saved.get();
        if was.is_some_and(|w| w != now) && at.with_untracked(Option::is_some) {
            again();
        }
        now
    });
    // The task that shows was deleted: back to the project.
    Effect::new(move |_| {
        let Some(gone) = editor.deleted.get() else {
            return;
        };
        // After the editor's own step in the history is gone.
        set_timeout(
            move || {
                if task_id().as_ref() == Some(&gone)
                    && let Some(p) = project()
                {
                    beside.set(Beside::Space(p));
                }
            },
            std::time::Duration::from_millis(100),
        );
    });
    // Me's row: the project they are on, once the list says which.
    Effect::new(move |_| {
        if beside.with(|b| *b != Beside::Mine) {
            return;
        }
        let mine = home.with(|h| match h {
            Load::Ready(h) => h.projects.iter().find(|r| r.mine).map(|r| r.id.clone()),
            _ => None,
        });
        if let Some(id) = mine {
            beside.set(Beside::Space(id));
        }
    });

    finder::answer(account, form.finder, move || account.signed_in());
    let failed = move |code: ErrorCode| form.failed.set(Some(code.as_str().into()));
    let mate = Callback::new(move |()| {
        let added = form.adding.get_untracked();
        let who = if added {
            form.picked.get_untracked().map(|p| p.0)
        } else {
            form.mate.get_untracked().map(|m| m.id)
        };
        let (Some(p), Some(who)) = (project(), who) else {
            return;
        };
        let part = form.part.get_untracked();
        form.busy.set(true);
        form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.project_mate(&s, &p, &who, part.trim()).await,
                Err(code) => Err(code),
            };
            form.busy.set(false);
            match got {
                Ok(()) => {
                    form.adding.set(false);
                    form.mate_open.set(false);
                    again();
                }
                Err(code) => failed(code),
            }
        });
    });
    let take_off = Callback::new(move |()| {
        let (Some(p), Some(m)) = (project(), form.mate.get_untracked()) else {
            return;
        };
        form.busy.set(true);
        form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.project_mate_off(&s, &p, &m.id).await,
                Err(code) => Err(code),
            };
            form.busy.set(false);
            match got {
                // Already off is what was wanted.
                Ok(()) | Err(ErrorCode::W404) => {
                    form.taking_off.set(false);
                    again();
                }
                Err(code) => failed(code),
            }
        });
    });
    let leave = Callback::new(move |()| {
        let Some(p) = project() else { return };
        form.busy.set(true);
        form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.leave_project(&s, &p).await,
                Err(code) => Err(code),
            };
            form.busy.set(false);
            match got {
                Ok(()) | Err(ErrorCode::W404) => {
                    form.leaving.set(false);
                    changed.run(());
                    if project().as_ref() == Some(&p) {
                        beside.set(Beside::List);
                    }
                }
                Err(code) => failed(code),
            }
        });
    });
    let check = Callback::new(move |good: bool| {
        let Some(id) = task_id() else { return };
        if form.busy.get_untracked() {
            return;
        }
        form.busy.set(true);
        form.failed.set(None);
        let comment = form.comment.get_untracked();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.check_project_task(&s, &id, good, comment.trim()).await,
                Err(code) => Err(code),
            };
            form.busy.set(false);
            match got {
                Ok(()) => {
                    form.comment.set(String::new());
                    again();
                }
                Err(code) => failed(code),
            }
        });
    });
    let edit = move |t: Task| {
        if let Some(p) = project() {
            editor.edit.run((EditorOn::Project, p, t));
        }
    };
    let acts = Acts {
        back: Callback::new(move |()| beside.set(Beside::List)),
        retry: Callback::new(move |()| {
            space.set(Load::Loading);
            load_space();
        }),
        task: Callback::new(move |id: String| {
            if let Some(p) = project() {
                beside.set(Beside::Task(p, id));
            }
        }),
        new_task: Callback::new(move |()| {
            edit(Task {
                scope: Scope::All,
                ..Task::default()
            })
        }),
        requests: Callback::new(move |()| beside.set(Beside::Requests)),
        person,
        mate,
        take_off,
        leave,
        projects: Callback::new(move |()| beside.set(Beside::List)),
    };
    let open = workshop_task_files::opener(account, Some(Whose::Project), move |said| {
        if let Some(said) = said {
            work.failed.set(Some(said));
        }
    });
    let to_space = Callback::new(move |()| {
        if let Some(p) = project() {
            beside.set(Beside::Space(p));
        }
    });
    let edit_task = Callback::new(move |()| {
        if let Some(id) = task_id() {
            edit(Task {
                id,
                ..Task::default()
            });
        }
    });
    let called = Signal::derive(move || {
        let id = at.with(|a| a.as_ref().map(|a| a.0.clone()));
        home.with(|h| match h {
            Load::Ready(h) => h
                .projects
                .iter()
                .find(|r| Some(&r.id) == id.as_ref())
                .map(|r| r.name.clone())
                .unwrap_or_default(),
            _ => String::new(),
        })
    });
    let task_acts = TaskActs {
        back: to_space,
        retry: Callback::new(move |()| {
            task.set(Load::Loading);
            load_task();
        }),
        open,
        edit: edit_task,
        check,
        work: hands.acts,
    };
    #[derive(Clone, Copy, PartialEq)]
    enum Shows {
        Editor,
        Mine,
        Space,
        Task,
    }
    let what = Memo::new(move |_| {
        if editor.open.get() && editor.on.get() == EditorOn::Project {
            return Shows::Editor;
        }
        match beside.get() {
            Beside::Task(..) => Shows::Task,
            Beside::Mine => Shows::Mine,
            _ => Shows::Space,
        }
    });
    Callback::new(move |phone: bool| {
        (move || match what.get() {
            Shows::Editor => editor.screen.run(phone),
            Shows::Task => view! {
                <ProjectTask state=task form=form work=work acts=task_acts offline=offline phone=phone />
            }
            .into_any(),
            Shows::Space => view! {
                <ProjectSpace state=space form=form acts=acts me=Signal::derive(user) called=called offline=offline phone=phone />
            }
            .into_any(),
            Shows::Mine => (move || match home.get() {
                Load::Loading => {
                    view! { <Page phone=phone on_back=acts.back>{skeleton(4)}</Page> }.into_any()
                }
                Load::Error(code) => {
                    let lang = ui.lang.get();
                    view! { <Page phone=phone on_back=acts.back>{not_loaded(lang, "prj-error", code, changed)}</Page> }
                        .into_any()
                }
                Load::Ready(_) => {
                    view! { <NoProject on_back=acts.back on_see=acts.projects phone=phone /> }.into_any()
                }
            })
            .into_any(),
        })
        .into_any()
    })
}
