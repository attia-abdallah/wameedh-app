//! P3.04 Tasks (96:2025, PC 96:2099): a workshop's tasks with who each is for and how it
//! goes. A task opens its hand-ins; New task and Edit open its editor (`task_editor`).

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::learning::State;
use wameedh_supa::workshop_tasks::{Scope, Task, Tasks};

use crate::app::Ui;
use crate::controls::{Button, IconButton, ListCard, ListRow, RowEnd, StateBlock};
use crate::i18n::t;
use crate::icons::Icon;
use crate::pdf;
use crate::screens::contacts::{not_loaded, offline_line};
use crate::screens::door::Head;
use crate::screens::learning::{failed_note, skeleton};
use crate::screens::reorder::{ReorderList, ReorderRow, moved};
use crate::screens::task_words::{
    day, group_named, listed, moment, n_of, named, say, sentences, team_name,
};
use crate::screens::unlock::first_name;
use crate::shared::export::{Chosen, Column, ExportForm, ExportRow, export_list, list_table};
use crate::shared::load::Load;

pub type TasksState = Load<Tasks>;

/// Who it is for: "Everyone", "Group A, group C", "Every team", "Team 4", "Amina, Rayan".
pub fn who_for(lang: Lang, all: &Tasks, task: &Task) -> String {
    let inside = |i: usize, name: String| {
        if i == 0 {
            return name;
        }
        let mut letters = name.chars();
        match letters.next() {
            Some(c) => c.to_lowercase().chain(letters).collect(),
            None => name,
        }
    };
    match task.scope {
        Scope::All => t(lang, "te-everyone", None),
        Scope::Teams if task.every_team => t(lang, "te-every-team", None),
        Scope::Groups => {
            let has = all.groups.iter().filter(|g| task.to.contains(&g.id));
            let names = has
                .enumerate()
                .map(|(i, g)| inside(i, group_named(lang, &g.name)));
            listed(lang, names)
        }
        Scope::Teams => {
            let has = all.teams.iter().filter(|m| task.to.contains(&m.id));
            // A team's own name keeps its capital.
            let names = has.enumerate().map(|(i, m)| match m.name {
                Some(_) => team_name(lang, m),
                None => inside(i, team_name(lang, m)),
            });
            listed(lang, names)
        }
        Scope::People => listed(lang, task.names.iter().map(|n| first_name(n))),
    }
}

/// "Everyone. 52 of 58 done", "Everyone. Closed, 47 handed in", "Team 4, by Nour Hamidi".
fn task_line(lang: Lang, all: &Tasks, task: &Task) -> String {
    let who = who_for(lang, all, task);
    let over = task.state == State::Closed;
    let how = if over && task.done > 0 && task.to_check == 0 {
        Some(n_of(lang, "te-n-done", task.done, task.of))
    } else if over {
        Some(say(lang, "te-closed-n", [("n", task.handed.to_string())]))
    } else {
        task.due.as_deref().map(|at| {
            let when = match task.scope {
                Scope::People => day(lang, at),
                _ => moment(lang, at),
            };
            say(lang, "ls-due", [("when", when)])
        })
    };
    match (&how, &task.by) {
        (None, Some(by)) if task.scope != Scope::All => {
            listed(lang, [who, say(lang, "te-by", [("name", by.clone())])])
        }
        _ => sentences([who].into_iter().chain(how)),
    }
}

fn table(c: &Chosen, all: &Tasks, rows: &[&Task]) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let columns: [Column<Task>; 5] = [
        ("te-task", 3.0, Name, &|x| named(c.lang, x.n, &x.title)),
        ("te-for", 2.0, Plain, &|x| who_for(c.lang, all, x)),
        ("te-close", 1.8, Plain, &|x| match x.due.as_deref() {
            Some(at) if c.pdf => moment(c.lang, at),
            Some(at) => at.replace('T', " "),
            None => String::new(),
        }),
        ("ls-handed", 1.2, Plain, &|x| {
            n_of(c.lang, "te-n-of", x.handed, x.of)
        }),
        ("ls-done", 1.2, Plain, &|x| {
            n_of(c.lang, "te-n-of", x.done, x.of)
        }),
    ];
    list_table(c, "te-title", all.name.clone(), "te-task", rows, &columns)
}

#[derive(Clone, Copy)]
pub struct TasksActs {
    pub open: Callback<String>,
    pub new: Callback<()>,
    /// Their ids, in the new order.
    pub order: Callback<Vec<String>>,
    pub retry: Callback<()>,
    pub back: Callback<()>,
}

#[component]
pub fn TasksScreen(
    #[prop(into)] state: Signal<TasksState>,
    /// The rows are being put in another order.
    ordering: RwSignal<bool>,
    menu: RwSignal<bool>,
    failed: RwSignal<Option<String>>,
    acts: TasksActs,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] loaded_at: Signal<Option<String>>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ready = move || match state.get() {
        Load::Ready(l) => Some(l),
        _ => None,
    };
    let all = Signal::derive(move || ready().map(|l| l.tasks).unwrap_or_default());
    let export = ExportForm::new("tasks", &["te-for", "te-close", "ls-handed", "ls-done"]);
    let row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body" on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let more = move || {
        let any = all.with(|a| !a.is_empty());
        let orders = any && ready().is_some_and(|l| l.may_all && l.tasks.len() > 1);
        (any && !ordering.get()).then(|| {
            view! {
                <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" && menu.get_untracked() { ev.stop_propagation(); menu.set(false) }>
                    <IconButton icon=Icon::More label=tr("inv-more") on_click=Callback::new(move |()| menu.update(|o| *o = !*o)) />
                    <Show when=move || menu.get()>
                        <div class="menu-away" on:click=move |_| menu.set(false)></div>
                        <div class="menu md-menu" role="menu" aria-label=tr("inv-more")>
                            {(orders && !offline.get()).then(|| row("te-order", Callback::new(move |()| ordering.set(true))))}
                            {row("xp-export", Callback::new(move |()| export.start(String::new())))}
                        </div>
                    </Show>
                </span>
            }
        })
    };
    let body = move || {
        let lang = ui.lang.get();
        let l = match state.get() {
            Load::Loading => return skeleton(5).into_any(),
            Load::Error(code) => {
                let new = view! {
                    <div class="hi-foot hi-foot-wide" class:at-foot=phone>
                        <Button label=tr("te-new") disabled=true on_click=acts.new />
                    </div>
                };
                return view! { {not_loaded(lang, "te-error", code, acts.retry)}{new} }.into_any();
            }
            Load::Ready(l) => l,
        };
        let button = move |key: &'static str, go: Callback<()>, off: Signal<bool>| {
            view! { <div class="hi-foot hi-foot-wide" class:at-foot=phone><Button label=tr(key) disabled=off on_click=go /></div> }
        };
        let new = button("te-new", acts.new, offline);
        if l.tasks.is_empty() {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "te-none", None) body=t(lang, "te-none-body", None) />
                {new}
            }
            .into_any();
        }
        if ordering.get() {
            let rows: Vec<ReorderRow> = l
                .tasks
                .iter()
                .map(|x| ReorderRow {
                    key: x.id.clone(),
                    label: named(lang, x.n, &x.title),
                    caption: task_line(lang, &l, x),
                    lock: false,
                })
                .collect();
            let ids: Vec<String> = l.tasks.iter().map(|x| x.id.clone()).collect();
            let done = button(
                "ls-done",
                Callback::new(move |()| ordering.set(false)),
                Signal::stored(false),
            );
            return view! {
                <ReorderList rows=rows joined=true on_open=Callback::new(|_| ())
                    on_move=Callback::new(move |(from, to)| if let Some(new) = moved(ids.clone(), from, to) { acts.order.run(new) })
                    more=Callback::new(|_| ().into_any()) />
                {done}
            }
            .into_any();
        }
        let rows = l
            .tasks
            .iter()
            .map(|x| {
                let id = x.id.clone();
                view! {
                    <ListRow title=named(lang, x.n, &x.title) caption=task_line(lang, &l, x) end=RowEnd::Chevron
                        on_click=Callback::new(move |()| acts.open.run(id.clone())) />
                }
            })
            .collect_view();
        view! { <ListCard>{rows}</ListCard>{new} }.into_any()
    };
    let export_row = move |lang: Lang, x: &Task| ExportRow {
        id: x.id.clone(),
        title: named(lang, x.n, &x.title),
        line: untrack(ready).map_or(String::new(), |l| task_line(lang, &l, x)),
    };
    let back = Callback::new(move |()| {
        if ordering.get_untracked() {
            ordering.set(false);
        } else {
            acts.back.run(());
        }
    });
    let note = move || {
        (offline.get() && ready().is_some()).then(|| offline_line(ui.lang.get(), loaded_at.get()))
    };
    view! {
        <div class="wm ls te" class:wm-phone=phone>
            {if phone {
                view! {
                    <nav class="auth-nav give-nav">
                        <IconButton icon=Icon::Back label=tr("go-back") on_click=back />
                        <span class="ls-nav-end">{more}</span>
                    </nav>
                    <h1 class="t-large-title">{tr("te-title")}</h1>
                }.into_any()
            } else {
                view! { <Head title=tr("te-title") on_back=back phone=false end=Box::new(move || view! { {more} }.into_any()) /> }.into_any()
            }}
            {note}
            {move || failed.get().map(failed_note)}
            {body}
            {export_list(export, all, "xp-tasks", export_row, move |c, rows| {
                table(c, &untrack(ready).unwrap_or_default(), rows)
            })}
        </div>
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::learning::{Named, TeamWords};

    fn bare(s: &str) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn a_task_says_whom_and_how_it_goes() {
        let all = Tasks {
            groups: ["A", "B", "C"]
                .map(|n| Named {
                    id: n.into(),
                    name: n.into(),
                })
                .into(),
            teams: vec![TeamWords {
                id: "t".into(),
                n: 4,
                ..TeamWords::default()
            }],
            ..Tasks::default()
        };
        let on = |x: Task| bare(&task_line(Lang::En, &all, &x));
        let task = Task {
            of: 58,
            handed: 52,
            done: 52,
            due: Some("2026-12-12T23:59".into()),
            ..Task::default()
        };
        assert_eq!(on(task.clone()), "Everyone. Due Sat 12 Dec, 23:59");
        let over = Task {
            state: State::Closed,
            ..task.clone()
        };
        assert_eq!(on(over.clone()), "Everyone. 52 of 58 done");
        let left = Task {
            handed: 47,
            to_check: 3,
            ..over
        };
        assert_eq!(on(left), "Everyone. Closed, 47 handed in");
        let team = Task {
            scope: Scope::Teams,
            to: vec!["t".into()],
            by: Some("Nour Hamidi".into()),
            due: None,
            ..task.clone()
        };
        assert_eq!(on(team), "Team 4, by Nour Hamidi");
        let groups = Task {
            scope: Scope::Groups,
            to: vec!["A".into(), "C".into()],
            ..task.clone()
        };
        assert_eq!(on(groups), "Group A, group C. Due Sat 12 Dec, 23:59");
        let some = Task {
            scope: Scope::People,
            names: vec!["Amina Belkacem".into(), "Rayan Boudiaf".into()],
            ..task
        };
        assert_eq!(on(some), "Amina, Rayan. Due Sat 12 Dec");
    }
}
