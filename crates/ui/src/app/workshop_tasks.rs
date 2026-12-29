//! A workshop's tasks in Workshop management (P3.04, P3.05): the list and its order, a
//! task's hand-ins, and the way to its editor.

use super::checks::Host;
use super::task_editor::Host as EditorOn;
use super::{Nav, Route, Screen, checks, email_people, task_editor};
use crate::controls::SelectOption;
use crate::screens::email_people::To;
use crate::screens::hand_ins::HandsScreen;
use crate::screens::task_words::{say, short};
use crate::screens::workshop_tasks::{TasksActs, TasksScreen, TasksState};
use crate::shared::kept::time_now;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_supa::workshop_tasks::Task;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose tasks are open, and the task whose hand-ins are.
    pub open: RwSignal<Option<String>>,
    pub task: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    /// From an address: the workshop, and the task.
    pub hand_ins: Callback<(String, String)>,
    pub screen: Screen,
}

pub fn start(
    nav: Nav,
    emails: email_people::Section,
    checks: checks::Section,
    editor: task_editor::Section,
) -> Section {
    let Nav {
        account,
        ui,
        offline,
        route,
        ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let task = RwSignal::new(None::<String>);
    let state = RwSignal::new(TasksState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let ordering = RwSignal::new(false);
    let menu = RwSignal::new(false);
    let failed = RwSignal::new(None::<String>);
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));
    let load = move || {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let of = w.clone();
        account.read_kept(
            state,
            format!("tasks.{w}"),
            move || is_open(&w),
            async move |supa, s| {
                let got = supa.workshop_tasks(&s, &of).await;
                if got.is_ok() {
                    loaded_at.set(Some(time_now()));
                }
                got
            },
        );
    };
    let open_for = Callback::new(move |w: Option<String>| {
        if editor.on.get_untracked() == EditorOn::Tasks {
            editor.shut.run(());
        }
        state.set(Load::Loading);
        loaded_at.set(None);
        ordering.set(false);
        menu.set(false);
        failed.set(None);
        task.set(None);
        open.set(w);
        load();
    });
    let hand_ins = Callback::new(move |(w, t): (String, String)| {
        open_for.run(Some(w));
        task.set(Some(t));
    });
    // The learning space shows hand-ins of its own: back here, these are read again.
    Effect::new(move |_| {
        let (Some(t), Route::Tabs) = (task.get(), route.get()) else {
            return;
        };
        if checks.task.with_untracked(|x| x.as_ref() != Some(&t)) {
            checks.open_for.run(Some(t));
        }
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            open_for.run(None);
        }
        who
    });
    Effect::new(move |was: Option<(u32, u32, bool)>| {
        let now = (checks.changed.get(), editor.saved.get(), offline.get());
        if let Some(w) = was
            && (w.0 != now.0 || w.1 != now.1 || w.2 && !now.2)
        {
            load();
            // An edited task's hand-ins say its title and its end.
            if w.1 != now.1 && task.with_untracked(Option::is_some) {
                checks.reload.run(());
            }
        }
        now
    });
    Effect::new(move |_| {
        let gone = editor.deleted.get();
        if gone.is_some() && task.get_untracked() == gone {
            // After the editor's own step in the history is gone.
            set_timeout(
                move || task.set(None),
                std::time::Duration::from_millis(100),
            );
        }
    });

    let edit = move |of: Task| {
        if let Some(w) = open.get_untracked() {
            editor.edit.run((EditorOn::Tasks, w, of));
        }
    };
    let order = Callback::new(move |ids: Vec<String>| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let before = state.get_untracked();
        failed.set(None);
        state.update(|s| {
            if let Load::Ready(l) = s {
                l.tasks
                    .sort_by_key(|x| ids.iter().position(|i| *i == x.id).unwrap_or(usize::MAX));
                // Those for everyone are numbered down the list.
                let mut n = 0;
                for x in l.tasks.iter_mut().filter(|x| x.n.is_some()) {
                    n += 1;
                    x.n = Some(n);
                }
            }
        });
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.order_tasks(&s, &w, &ids).await,
                Err(code) => Err(code),
            };
            if let Err(code) = got
                && is_open(&w)
            {
                state.set(before);
                let said = [("code", code.as_str().to_string())];
                failed.set(Some(say(ui.lang.get_untracked(), "te-order-failed", said)));
            }
        });
    });
    let acts = TasksActs {
        open: Callback::new(move |t: String| task.set(Some(t))),
        new: Callback::new(move |()| {
            edit(Task {
                counts: true,
                ..Task::default()
            });
        }),
        order,
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load();
        }),
        back: Callback::new(move |()| open_for.run(None)),
    };
    let hands = checks.acts.run(Host {
        open_one: Callback::new(move |who: String| checks.open_one.run(Some(who))),
        task: Callback::new(move |t: String| {
            if task.with_untracked(|x| x.as_ref() != Some(&t)) {
                task.set(Some(t));
            }
        }),
        edit: Callback::new(move |id: String| {
            edit(Task {
                id,
                ..Task::default()
            });
        }),
        email: Callback::new(move |(people, filter): (Vec<(String, String)>, String)| {
            if let Some(w) = open.get_untracked() {
                emails.write.run(To {
                    workshop: w,
                    people,
                    filter,
                });
            }
        }),
        // On PC the arrow is over the list; on a phone the one opened closes first.
        back: Callback::new(move |()| {
            if !nav.pc.get_untracked() && checks.form.one.with_untracked(Option::is_some) {
                checks.open_one.run(None);
            } else {
                checks.open_for.run(None);
                task.set(None);
            }
        }),
    });
    let names = Signal::derive(move || {
        let lang = ui.lang.get();
        state.with(|s| match s {
            Load::Ready(l) => l
                .tasks
                .iter()
                .map(|x| SelectOption {
                    value: x.id.clone(),
                    label: short(lang, x.n, &x.title),
                })
                .collect::<Vec<_>>(),
            _ => Vec::new(),
        })
    });
    let shown = Memo::new(move |_| {
        if editor.open.get() && editor.on.get() == EditorOn::Tasks {
            2
        } else {
            u8::from(task.with(Option::is_some))
        }
    });
    let screen = Screen::new(move |phone| {
        (move || match shown.get() {
            2 => editor.screen.run(phone),
            1 => view! { <HandsScreen form=checks.form acts=hands tasks=names offline=offline phone=phone /> }
                .into_any(),
            _ => view! {
                <TasksScreen state=state ordering=ordering menu=menu failed=failed acts=acts offline=offline
                    loaded_at=loaded_at phone=phone />
            }
            .into_any(),
        })
        .into_any()
    });
    Section {
        open,
        task,
        open_for,
        hand_ins,
        screen,
    }
}
