//! P3.04 A task's editor (96:2057, PC 96:2112): only a title is asked for. Whom it is for,
//! its session, what it asks, its files, until when hand-ins are taken, and the two switches.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::learning::{Named, State};
use wameedh_supa::workshop_tasks::{Scope, Task, Tasks};

use crate::app::Ui;
use crate::controls::menu::{MANY_SEP, split_many};
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, RichText, SearchField, Select, SelectOption, Sheet,
    Switch, TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::screens::contacts::not_loaded;
use crate::screens::door::Head;
use crate::screens::hand_ins::TickRow;
use crate::screens::learning::{failed_note, skeleton};
use crate::screens::search::plain;
use crate::screens::session_files::{AttachFiles, ContentForm};
use crate::screens::sessions::DateTimeSheet;
use crate::screens::task_words::{
    closed, count, group_named, listed, moment, say, sentences, session_name, short, team_name,
};
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;

/// The choice of every team, among the teams.
const EVERY: &str = "every";

#[derive(Clone, Copy)]
pub struct TaskForm {
    pub open: RwSignal<bool>,
    /// What there is to choose from, and the task when it exists.
    pub of: RwSignal<Load<Tasks>>,
    /// The task as it was; a new one has no id.
    pub was: RwSignal<Task>,
    pub title: RwSignal<String>,
    pub scope: RwSignal<String>,
    groups: RwSignal<String>,
    teams: RwSignal<String>,
    pub people: RwSignal<Vec<Named>>,
    how: RwSignal<String>,
    pub session: RwSignal<String>,
    pub content: ContentForm,
    pub day: RwSignal<String>,
    pub time: RwSignal<String>,
    late: RwSignal<bool>,
    counts: RwSignal<bool>,
    pub saving: RwSignal<bool>,
    pub failed: RwSignal<Option<String>>,
    /// Save was pressed: what is missing says so.
    pub tried: RwSignal<bool>,
    pub deleting: RwSignal<bool>,
    pub adding: RwSignal<bool>,
}

impl TaskForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(Load::Loading),
            was: RwSignal::new(Task::default()),
            title: RwSignal::new(String::new()),
            scope: RwSignal::new("all".into()),
            groups: RwSignal::new(String::new()),
            teams: RwSignal::new(String::new()),
            people: RwSignal::new(Vec::new()),
            how: RwSignal::new("team".into()),
            session: RwSignal::new(String::new()),
            content: ContentForm::new(),
            day: RwSignal::new(String::new()),
            time: RwSignal::new("23:59".into()),
            late: RwSignal::new(false),
            counts: RwSignal::new(true),
            saving: RwSignal::new(false),
            failed: RwSignal::new(None),
            tried: RwSignal::new(false),
            deleting: RwSignal::new(false),
            adding: RwSignal::new(false),
        }
    }

    /// Shows this task; a new one's `was` says whom it is for when it opens.
    pub fn fill(&self, all: &Tasks, task: &Task) {
        self.title.set(task.title.clone());
        self.scope.set(
            match task.scope {
                Scope::All => "all",
                Scope::Groups => "groups",
                Scope::Teams => "teams",
                Scope::People => "people",
            }
            .into(),
        );
        let to = task.to.join(MANY_SEP);
        let only = |s: Scope| {
            if task.scope == s {
                to.clone()
            } else {
                String::new()
            }
        };
        self.groups.set(only(Scope::Groups));
        self.teams.set(if task.every_team {
            EVERY.into()
        } else {
            only(Scope::Teams)
        });
        self.people.set(if task.scope == Scope::People {
            let named = task.to.iter().zip(&task.names);
            named
                .map(|(id, name)| Named {
                    id: id.clone(),
                    name: name.clone(),
                })
                .collect()
        } else {
            Vec::new()
        });
        self.how
            .set(if task.one_each { "each" } else { "team" }.into());
        self.session.set(task.session.clone().unwrap_or_default());
        self.content
            .fill(Some(task.body.clone()), Some(task.files.clone()));
        self.content.limits.set(all.limits);
        let due = task.due.as_deref().and_then(|d| d.split_once('T'));
        let (day, time) = due.unwrap_or(("", "23:59"));
        self.day.set(day.into());
        self.time.set(time.into());
        self.late.set(task.late);
        self.counts.set(task.counts);
        self.saving.set(false);
        self.failed.set(None);
        self.tried.set(false);
        self.deleting.set(false);
        self.adding.set(false);
        // What it says now is what it was: nothing is changed yet.
        self.was.set(self.task_of(task.clone()));
    }

    /// The task as it is written, over what the form doesn't hold.
    fn task_of(&self, was: Task) -> Task {
        let scope = match self.scope.get().as_str() {
            "groups" => Scope::Groups,
            "teams" => Scope::Teams,
            "people" => Scope::People,
            _ => Scope::All,
        };
        let every = scope == Scope::Teams && self.teams.with(|v| v == EVERY);
        let people = self.people.get();
        let (to, names) = match scope {
            Scope::Groups => (self.groups.with(|g| split_many(g)), Vec::new()),
            Scope::Teams if !every => (self.teams.with(|g| split_many(g)), Vec::new()),
            Scope::People => people.into_iter().map(|p| (p.id, p.name)).unzip(),
            _ => (Vec::new(), Vec::new()),
        };
        self.content.body.track();
        self.content.files.track();
        let day = self.day.get();
        Task {
            title: self.title.with(|x| x.trim().to_string()),
            scope,
            to,
            names,
            every_team: every,
            one_each: scope == Scope::Teams && self.how.with(|h| h == "each"),
            session: Some(self.session.get()).filter(|s| !s.is_empty()),
            // A text from a newer app isn't replaced by this one's.
            body: self.content.text().unwrap_or_else(|| was.body.clone()),
            files: self.content.attached(),
            due: (!day.is_empty()).then(|| format!("{day}T{}", self.time.get())),
            late: self.late.get(),
            counts: self.counts.get(),
            ..was
        }
    }

    /// The task to save, or nothing when something it needs is missing.
    pub fn task(&self) -> Option<Task> {
        untrack(|| {
            let x = self.task_of(self.was.get());
            self.missing(&x).is_none().then_some(x)
        })
    }

    /// What is missing, by its message.
    fn missing(&self, x: &Task) -> Option<&'static str> {
        if x.title.is_empty() {
            return Some("te-no-title");
        }
        if x.to.is_empty() && !x.every_team {
            return match x.scope {
                Scope::Groups => Some("te-no-groups"),
                Scope::Teams => Some("te-no-teams"),
                Scope::People => Some("te-no-people"),
                Scope::All => None,
            };
        }
        None
    }

    fn lacks(self, key: &'static str) -> Signal<Option<String>> {
        let ui = expect_context::<Ui>();
        Signal::derive(move || {
            let x = self.task_of(self.was.get());
            (self.tried.get() && self.missing(&x) == Some(key)).then(|| t(ui.lang.get(), key, None))
        })
    }

    pub fn changed(self) -> Signal<bool> {
        Signal::derive(move || {
            let was = self.was.get();
            self.of.with(|o| matches!(o, Load::Ready(_)))
                && (self.task_of(was.clone()) != was || self.content.is_sending())
        })
    }
}

impl Default for TaskForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct EditorActs {
    pub attach: Callback<(u32, web_sys::File)>,
    pub save: Callback<()>,
    pub delete: Callback<()>,
    /// Asks before closing the hand-ins, and opens them again.
    pub close: Callback<()>,
    pub reopen: Callback<()>,
    pub retry: Callback<()>,
}

fn options(pairs: impl IntoIterator<Item = (String, String)>) -> Vec<SelectOption> {
    pairs
        .into_iter()
        .map(|(value, label)| SelectOption { value, label })
        .collect()
}

/// "Team 4", with its group when there are several.
fn team_in(lang: Lang, all: &Tasks, m: &wameedh_supa::learning::TeamWords) -> String {
    let name = team_name(lang, m);
    let several = all.teams.iter().any(|x| x.grp != m.grp);
    match &m.grp {
        Some(g) if several => {
            let grp = say(lang, "gr-group-in", [("name", g.clone())]);
            listed(lang, [name, grp])
        }
        _ => name,
    }
}

#[component]
pub fn TaskEditor(
    form: TaskForm,
    acts: EditorActs,
    leaving: Leaving,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let is_new = move || form.was.with(|w| w.id.is_empty());
    let called = move |lang: Lang| form.was.with(|w| short(lang, w.n, &w.title));
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        if is_new() {
            t(lang, "te-new", None)
        } else {
            called(lang)
        }
    });
    let body = move || match form.of.get() {
        Load::Loading => skeleton(6).into_any(),
        Load::Error(code) => not_loaded(ui.lang.get(), "te-error", code, acts.retry),
        Load::Ready(all) => {
            view! { <Fields form=form acts=acts all=all offline=offline phone=phone /> }.into_any()
        }
    };
    let lost = Signal::derive(move || {
        let lang = ui.lang.get();
        if is_new() {
            t(lang, "te-leave-new", None)
        } else {
            say(lang, "te-leave-body", [("task", called(lang))])
        }
    });
    let delete_title = Signal::derive(move || {
        let lang = ui.lang.get();
        form.was.with(|w| match w.n {
            Some(n) => say(lang, "te-delete-n", [("n", n.to_string())]),
            None => say(lang, "te-delete-title", [("title", w.title.clone())]),
        })
    });
    let project = move || form.of.with(|o| matches!(o, Load::Ready(o) if o.project));
    let delete_body = Signal::derive(move || {
        let lang = ui.lang.get();
        let handed = form.was.with(|w| w.handed);
        if handed > 0 && project() {
            return t(lang, "psp-delete-handed", None);
        }
        if handed == 0 {
            return t(lang, "te-delete-none", None);
        }
        let of = form.was.with(|w| w.scope == Scope::Teams && !w.one_each);
        let who = if of {
            "te-delete-teams"
        } else {
            "te-delete-people"
        };
        format!(
            "{} {}",
            count(lang, who, handed),
            t(lang, "te-delete-body", None)
        )
    });
    view! {
        <div class="wm ls te" class:wm-phone=phone>
            <Head title=title on_back=leaving.close() phone=phone />
            {body}
        </div>
        <LeaveQuestion leaving=leaving title=tr("te-leave") stay=tr("te-stay") lost=lost />
        <Sheet open=form.deleting title=delete_title body=delete_body form=true confirm_dialog=true actions_start=true
            actions=Box::new(move || view! {
                <Button label=tr("te-keep") kind=ButtonKind::Quiet on_click=Callback::new(move |()| form.deleting.set(false)) />
                <Button label=tr("te-delete") kind=ButtonKind::Destructive on_click=Callback::new(move |()| { form.deleting.set(false); acts.delete.run(()) }) />
            }.into_any())>
            ""
        </Sheet>
    }
}

#[component]
fn Fields(
    form: TaskForm,
    acts: EditorActs,
    all: Tasks,
    #[prop(into)] offline: Signal<bool>,
    phone: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let project = all.project;
    let all = StoredValue::new(all);
    let was = form.was;
    let off = Signal::derive(move || form.saving.get());
    let over = Memo::new(move |_| was.with(|w| !w.id.is_empty() && w.state == State::Closed));
    let scopes = Signal::derive(move || {
        let lang = ui.lang.get();
        all.with_value(|a| {
            let has = [
                ("all", if project { "psp-all" } else { "te-all" }, a.may_all),
                ("groups", "te-groups", !a.groups.is_empty()),
                ("teams", "te-teams", !a.teams.is_empty()),
                ("people", "te-choose", !a.people.is_empty()),
            ];
            let now = form.scope.get();
            let shown = has.into_iter().filter(|(k, _, any)| *any || *k == now);
            options(shown.map(|(k, w, _)| (k.to_string(), t(lang, w, None))))
        })
    });
    // Choosing people opens the list of them.
    let pick_scope = Callback::new(move |v: String| {
        let people = v == "people";
        form.scope.set(v);
        if people && form.people.with_untracked(Vec::is_empty) {
            form.adding.set(true);
        }
    });
    let scope_shown = Signal::derive(move || {
        (form.scope.with(|s| s == "people")).then(|| t(ui.lang.get(), "te-specific", None))
    });
    let groups = Signal::derive(move || {
        let lang = ui.lang.get();
        all.with_value(|a| {
            options(
                a.groups
                    .iter()
                    .map(|g| (g.id.clone(), group_named(lang, &g.name))),
            )
        })
    });
    let groups_shown = Signal::derive(move || {
        let lang = ui.lang.get();
        let has = form.groups.with(|g| split_many(g));
        (!has.is_empty()).then(|| {
            let x = Task {
                scope: Scope::Groups,
                to: has,
                ..Task::default()
            };
            all.with_value(|a| super::workshop_tasks::who_for(lang, a, &x))
        })
    });
    let teams = Signal::derive(move || {
        let lang = ui.lang.get();
        all.with_value(|a| {
            let every = a
                .may_all
                .then(|| (EVERY.to_string(), t(lang, "te-every-team", None)));
            let each = a.teams.iter().map(|m| (m.id.clone(), team_in(lang, a, m)));
            options(every.into_iter().chain(each))
        })
    });
    // Every team is none in particular.
    Effect::new(move |before: Option<String>| {
        let now = form.teams.get();
        let has = split_many(&now);
        if has.len() > 1 && has.iter().any(|x| x == EVERY) {
            let was_every = before.as_deref() == Some(EVERY);
            let new = if was_every {
                let rest: Vec<_> = has.into_iter().filter(|x| x != EVERY).collect();
                rest.join(MANY_SEP)
            } else {
                EVERY.to_string()
            };
            form.teams.set(new.clone());
            return new;
        }
        now
    });
    let how = move |key: &'static str, value: &'static str| {
        view! {
            <button type="button" role="radio" class="choice-option t-label" class:choice-chosen=move || form.how.get() == value
                aria-checked=move || (form.how.get() == value).to_string() disabled=off
                on:click=move |_| form.how.set(value.into())>{tr(key)}</button>
        }
    };
    let whom = move || {
        match form.scope.get().as_str() {
        "groups" => view! {
            <Select label=tr("te-which-groups") options=groups value=form.groups many=true shown=groups_shown
                error=form.lacks("te-no-groups") disabled=off />
        }
        .into_any(),
        "teams" => view! {
            <Select label=tr("te-which-teams") options=teams value=form.teams many=true
                error=form.lacks("te-no-teams") disabled=off />
            <div class="choice hi-how" role="radiogroup" aria-label=tr("te-one")>
                {how("te-one-team", "team")}
                {how("te-one-each", "each")}
            </div>
        }
        .into_any(),
        "people" => view! { <Chosen form=form off=off /> }.into_any(),
        _ => ().into_any(),
    }
    };
    let sessions = Signal::derive(move || {
        let lang = ui.lang.get();
        let none = (String::new(), t(lang, "te-no-session", None));
        all.with_value(|a| {
            let each = a.sessions.iter().map(|s| {
                let n = say(lang, "ls-session-n", [("n", s.n.to_string())]);
                let title = s.title.is_some().then(|| session_name(lang, s));
                (s.id.clone(), sentences([n].into_iter().chain(title)))
            });
            options([none].into_iter().chain(each))
        })
    });
    let picker = RwSignal::new(false);
    let focus = RwSignal::new("date");
    let ends = RwSignal::new(String::new());
    let no_end = if project { "psp-no-date" } else { "te-no-end" };
    let closing = Signal::derive(move || {
        let lang = ui.lang.get();
        options([
            ("pick".to_string(), t(lang, "te-pick-end", None)),
            (String::new(), t(lang, no_end, None)),
        ])
    });
    let closing_shown = Signal::derive(move || {
        let day = form.day.get();
        Some(if day.is_empty() {
            t(ui.lang.get(), no_end, None)
        } else {
            moment(ui.lang.get(), &format!("{day}T{}", form.time.get()))
        })
    });
    let end_now = RwSignal::new(String::new());
    Effect::new(move |_| {
        let now = if form.day.with(String::is_empty) {
            ""
        } else {
            "pick"
        };
        end_now.set(now.into());
    });
    let pick_end = Callback::new(move |v: String| {
        if v.is_empty() {
            form.day.set(String::new());
        } else {
            picker.set(true);
        }
    });
    let switch = move |key: &'static str, on: RwSignal<bool>| {
        view! {
            <div class="te-switch"><span class="t-body ls-ink">{tr(key)}</span><Switch on=on label=tr(key) disabled=off /></div>
        }
    };
    let stopped = move || {
        let lang = ui.lang.get();
        over.get().then(|| {
            let line =
                was.with(|w| closed(lang, w.closed_at.as_deref().or(w.due.as_deref()), w.closed_by.as_deref()));
            view! {
                <p class="t-body ls-line te-closed">{line}</p>
                <div class="te-again"><Button label=tr("te-reopen") kind=ButtonKind::Secondary disabled=offline on_click=acts.reopen /></div>
            }
        })
    };
    let made = Memo::new(move |_| was.with(|w| !w.id.is_empty()));
    let waits = Signal::derive(move || {
        offline.get() || form.content.files.with(|_| form.content.is_sending())
    });
    view! {
        {stopped}
        {move || form.failed.get().map(failed_note)}
        <TextField label=tr("te-name") value=form.title error=form.lacks("te-no-title") disabled=off autocomplete="off" />
        <Select label=tr("te-for-must") options=scopes value=form.scope shown=scope_shown on_pick=pick_scope disabled=off />
        {whom}
        {(!project).then(|| view! { <Select label=tr("te-session") options=sessions value=form.session disabled=off /> })}
        <RichText label=tr("te-text") value=form.content.body disabled=off files=None />
        <AttachFiles form=form.content can_edit=true attach=Some(acts.attach) />
        <Select label=tr(if project { "psp-due" } else { "te-close" }) options=closing value=end_now shown=closing_shown on_pick=pick_end disabled=off />
        {(!project).then(|| view! {
            {switch("te-counts", form.counts)}
            {switch("te-late", form.late)}
        })}
        {move || made.get().then(|| view! {
            {move || (!project && !over.get()).then(|| view! {
                <Button label=tr("te-close-now") kind=ButtonKind::Secondary disabled=offline on_click=acts.close />
            })}
            <Button label=tr("te-delete") kind=ButtonKind::Secondary disabled=offline on_click=Callback::new(move |()| form.deleting.set(true)) />
        })}
        <div class="hi-foot hi-foot-wide" class:at-foot=phone>
            <Button label=tr("wb-save") disabled=waits busy=form.saving on_click=acts.save />
        </div>
        <DateTimeSheet open=picker day=form.day starts=form.time ends=ends marked=Signal::stored(Vec::<String>::new())
            focus=focus single=true />
        <AddPeople form=form all=all.with_value(|a| a.people.clone()) />
    }
}

/// The people it is for, and the way to add more.
#[component]
fn Chosen(form: TaskForm, #[prop(into)] off: Signal<bool>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let lacks = form.lacks("te-no-people");
    let rows = move || {
        let lang = ui.lang.get();
        let people = form.people.get();
        (!people.is_empty()).then(|| {
            let rows = people
                .into_iter()
                .map(|p| {
                    let gone = p.id.clone();
                    let label = say(lang, "te-take-off", [("name", p.name.clone())]);
                    view! {
                        <div class="row te-person">
                            <span class="row-text"><span class="row-title t-body" dir="auto">{p.name}</span></span>
                            <IconButton icon=Icon::Close label=label disabled=off
                                on_click=Callback::new(move |()| form.people.update(|v| v.retain(|x| x.id != gone))) />
                        </div>
                    }
                })
                .collect_view();
            view! { <ListCard>{rows}</ListCard> }
        })
    };
    view! {
        {rows}
        {move || lacks.get().map(failed_note)}
        <Button label=Signal::derive(move || t(ui.lang.get(), "te-add-people", None)) kind=ButtonKind::Quiet disabled=off
            on_click=Callback::new(move |()| form.adding.set(true)) />
    }
}

#[component]
fn AddPeople(form: TaskForm, all: Vec<Named>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let words = RwSignal::new(String::new());
    let picked = RwSignal::new(Vec::<String>::new());
    Effect::new(move |_| {
        if form.adding.get() {
            words.set(String::new());
            picked.set(
                form.people
                    .with_untracked(|p| p.iter().map(|x| x.id.clone()).collect()),
            );
        }
    });
    let all = StoredValue::new(all);
    let rows = move || {
        let typed = plain(&words.get());
        let rows = all.with_value(|a| {
            a.iter()
                .filter(|p| typed.split_whitespace().all(|w| plain(&p.name).contains(w)))
                .map(|p| view! { <TickRow id=p.id.clone() name=p.name.clone() line=String::new() picked=picked /> })
                .collect_view()
        });
        view! { <ListCard>{rows}</ListCard> }
    };
    let done = Callback::new(move |()| {
        let has = picked.get_untracked();
        form.people.update(|v| {
            v.retain(|p| has.contains(&p.id));
            let new: Vec<Named> = all.with_value(|a| {
                a.iter()
                    .filter(|p| has.contains(&p.id) && !v.iter().any(|x| x.id == p.id))
                    .cloned()
                    .collect()
            });
            v.extend(new);
        });
        form.adding.set(false);
    });
    view! {
        <Sheet open=form.adding title=tr("te-add-people") form=true tall=true
            actions=Box::new(move || view! { <Button label=tr("dt-done") on_click=done /> }.into_any())>
            <SearchField hint=tr("te-search") value=words clear_label=tr("search-clear") />
            <div class="hi-people">{move || form.adding.get().then(rows)}</div>
        </Sheet>
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_reads_back_as_it_was() {
        let owner = Owner::new();
        owner.with(|| {
            let f = TaskForm::new();
            let task = Task {
                id: "t".into(),
                title: "Read it".into(),
                scope: Scope::Groups,
                to: vec!["a".into(), "c".into()],
                due: Some("2026-12-12T23:59".into()),
                counts: true,
                ..Task::default()
            };
            f.of.set(Load::Ready(Tasks::default()));
            f.fill(&Tasks::default(), &task);
            assert_eq!(f.task(), Some(task));
            assert!(!f.changed().get_untracked());
            f.title.set(" ".into());
            assert!(f.changed().get_untracked());
            assert_eq!(f.task(), None);
            f.title.set("Read it".into());
            f.scope.set("people".into());
            assert_eq!(f.task(), None);
        });
    }
}
