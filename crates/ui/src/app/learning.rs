//! The learning space of a workshop (P3.01 to P3.03, P3.07), and in it the team someone
//! mentors (P3.06): what is open over its trace, reading each page with the device's copy,
//! handing work in, the sign-off and the team's job.

use super::checks::Host;
use super::task_editor::Host as EditorOn;
use super::{
    Nav, Route, Screen, checks, email_people, managed, session_files, task_editor,
    workshop_task_files, workshops,
};
use crate::addresses::Learn;
use crate::screens::email_people::To;
use crate::screens::hand_ins::{HandInView, HandList};
use crate::screens::learning::{Acts, LearningScreen, Pages};
use crate::screens::my_team::{JobEditor, JobForm, MyTeamView, PersonView, Signing, TeamActs};
use crate::screens::session_files::Going;
use crate::screens::task_words::say;
use crate::screens::workshop_task_page::{WorkActs, stopped};
use crate::shared::leaving::Leaving;
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::learning::TaskPage;
use wameedh_supa::session_content::Attached;
use wameedh_supa::workshop_tasks::{Of, Scope, Task};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop's id or its address's end.
    pub open: RwSignal<Option<String>>,
    pub path: RwSignal<Vec<Learn>>,
    /// From one of its ways in: the workshop, its name, and what opens in it.
    pub open_for: Callback<(String, String, Learn)>,
    /// From an address: Back leads to the workshop's page.
    pub at: Callback<(String, Learn)>,
    pub screen: Screen,
}

/// How long after the last word the note is saved.
const REST: std::time::Duration = std::time::Duration::from_millis(1500);

/// A file's id, or a link's address.
fn key_of(f: &Attached) -> Option<String> {
    f.file.clone().or_else(|| f.link.clone())
}

#[allow(clippy::too_many_lines)]
pub fn start(
    nav: Nav,
    workshops: workshops::Section,
    managed: managed::Section,
    emails: email_people::Section,
    checks: checks::Section,
    editor: task_editor::Section,
) -> Section {
    let Nav {
        account,
        ui,
        offline,
        pc,
        route,
        ..
    } = nav;
    let pages = Pages::new();
    let path = pages.path;
    let work = pages.work;
    let open = RwSignal::new(None::<String>);
    let name = RwSignal::new(String::new());
    let from_address = StoredValue::new(false);
    let mailing = RwSignal::new(false);
    let team_failed = RwSignal::new(None::<String>);
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));
    let top = Memo::new(move |_| {
        open.with(Option::is_some)
            .then(|| pages.top(!pc.get()))
            .flatten()
    });
    let top_is = move |at: &Learn| top.with_untracked(|t| t.as_ref() == Some(at));
    // The workshop's own id: an address may say its name.
    let workshop = move || {
        pages.space.with_untracked(|s| match s {
            Load::Ready(s) => Some(s.id.clone()),
            _ => None,
        })
    };
    let failed = move |key: &'static str, code: ErrorCode| {
        let said = [("code", code.as_str().to_string())];
        say(ui.lang.get_untracked(), key, said)
    };

    let load_space = move || {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let of = w.clone();
        account.read_kept(
            pages.space,
            format!("learn.{w}"),
            move || is_open(&w),
            async move |supa, s| supa.learning_space(&s, &of).await,
        );
    };

    // The work put together: for which task the form is, and the note as the server has it.
    let form_of = StoredValue::new(None::<String>);
    let saved_note = StoredValue::new(String::new());
    let fill = move |p: &TaskPage| {
        let draft = p.draft.clone().unwrap_or_default();
        let note = draft.note.unwrap_or_default();
        work.clear();
        work.files.fill(None, Some(draft.files));
        work.files.limits.set(p.limits);
        saved_note.set_value(note.clone());
        work.note.set(note);
        form_of.set_value(Some(p.line.id.clone()));
    };
    let is_form = move |t: &str| form_of.with_value(|f| f.as_deref() == Some(t));
    Effect::new(move |_| {
        pages.task.with(|p| {
            if let Load::Ready(p) = p
                && !is_form(&p.line.id)
            {
                fill(p);
            }
        });
    });
    let note_to_save = move || {
        let now = work.note.get_untracked().trim().to_string();
        let may = pages
            .task
            .with_untracked(|p| matches!(p, Load::Ready(p) if p.may && is_form(&p.line.id)));
        (may && saved_note.with_value(|s| s.trim() != now)).then_some(now)
    };
    let save_note = move || {
        let (Some(note), Some(task)) = (note_to_save(), form_of.get_value()) else {
            return;
        };
        saved_note.set_value(note.clone());
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.change_work(&s, &task, &[], &[], Some(&note)).await,
                Err(code) => Err(code),
            };
            // Asked again with the next change, or as it is handed in.
            if got.is_err() && is_form(&task) {
                saved_note.set_value(String::from("\u{0}"));
            }
        });
    };
    let typed = StoredValue::new(0u32);
    Effect::new(move |was: Option<()>| {
        work.note.track();
        if was.is_none() || note_to_save().is_none() {
            return;
        }
        typed.update_value(|n| *n += 1);
        let turn = typed.get_value();
        set_timeout(
            move || {
                if typed.get_value() == turn && !work.handing.get_untracked() {
                    save_note();
                }
            },
            REST,
        );
    });

    let load_top = move |again: bool| {
        let Some(at) = top.get_untracked() else {
            return;
        };
        let here = {
            let at = at.clone();
            move || top_is(&at)
        };
        match at {
            Learn::Space => {}
            Learn::Session(id) => {
                if !pages
                    .session
                    .with_untracked(|p| matches!(p, Load::Ready(p) if p.line.id == id))
                {
                    pages.session.set(Load::Loading);
                }
                let key = format!("learn-session.{id}");
                account.read_kept(pages.session, key, here, async move |supa, s| {
                    supa.learning_session(&s, &id).await
                });
            }
            Learn::Task(id) => {
                if !pages
                    .task
                    .with_untracked(|p| matches!(p, Load::Ready(p) if p.line.id == id))
                {
                    pages.task.set(Load::Loading);
                }
                let key = format!("learn-task.{id}");
                account.read_kept(pages.task, key, here, async move |supa, s| {
                    supa.workshop_task_page(&s, &id).await
                });
            }
            Learn::Team(id) => {
                if !pages
                    .team
                    .with_untracked(|p| matches!(p, Load::Ready(p) if p.team.id == id))
                {
                    pages.team.set(Load::Loading);
                }
                let key = format!("learn-team.{id}");
                account.read_kept(pages.team, key, here, async move |supa, s| {
                    supa.team_page(&s, &id).await
                });
            }
            Learn::MyTeam(id) | Learn::MyGroup(id) => {
                let known = pages.people.with_untracked(|p| match p {
                    Load::Ready(p) => {
                        p.team.as_ref().is_some_and(|m| m.id == id)
                            || p.grp.as_ref().is_some_and(|g| g.id == id)
                    }
                    _ => false,
                });
                if !known {
                    pages.people.set(Load::Loading);
                }
                let of = match top.get_untracked() {
                    Some(Learn::MyGroup(_)) => Of::Group(id.clone()),
                    _ => Of::Team(id.clone()),
                };
                let key = format!("my-people.{id}");
                account.read_kept(pages.people, key, here, async move |supa, s| {
                    supa.my_people(&s, &of).await
                });
            }
            Learn::Person(id) => {
                if !pages
                    .person
                    .with_untracked(|p| matches!(p, Load::Ready(p) if p.id == id))
                {
                    pages.person.set(Load::Loading);
                }
                // The person's page asks for the workshop's own id.
                let Some(w) = workshop() else { return };
                let key = format!("person-work.{w}.{id}");
                account.read_kept(pages.person, key, here, async move |supa, s| {
                    supa.person_work(&s, &w, &id).await
                });
            }
            Learn::HandIns(t) => {
                if again || checks.task.with_untracked(|x| x.as_ref() != Some(&t)) {
                    checks.open_for.run(Some(t));
                } else {
                    checks.open_one.run(None);
                }
            }
            Learn::HandIn(t, who) => {
                if checks.task.with_untracked(|x| x.as_ref() != Some(&t)) {
                    checks.open_for.run(Some(t));
                }
                checks.open_one.run(Some(who));
            }
        }
    };
    let has_space = Memo::new(move |_| pages.space.with(|s| matches!(s, Load::Ready(_))));
    // Another page: what the last one said of it goes, and its note is kept.
    Effect::new(move |was: Option<(Option<Learn>, bool)>| {
        let now = (top.get(), has_space.get());
        if was.as_ref() == Some(&now) {
            return now;
        }
        let moved = was.as_ref().is_none_or(|w| w.0 != now.0);
        if moved {
            save_note();
            team_failed.set(None);
            if !matches!(&now.0, Some(Learn::Task(t)) if is_form(t)) {
                form_of.set_value(None);
            }
        }
        // A person waits for the space, which knows the workshop.
        if moved || matches!(now.0, Some(Learn::Person(_))) {
            load_top(false);
        }
        now
    });
    let reload = move || {
        load_space();
        load_top(true);
    };
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now && open.with_untracked(Option::is_some) {
            load_space();
            load_top(false);
        }
        now
    });
    // A hand-in checked or a task saved changes the numbers around it.
    Effect::new(move |was: Option<(u32, u32)>| {
        let now = (checks.changed.get(), editor.saved.get());
        if was.is_some_and(|w| w != now) && open.with_untracked(Option::is_some) {
            load_space();
            if !matches!(
                top.get_untracked(),
                Some(Learn::HandIns(_) | Learn::HandIn(..))
            ) {
                load_top(false);
            } else if was.is_some_and(|w| w.1 != now.1) {
                load_top(true);
            }
        }
        now
    });
    Effect::new(move |_| {
        let Some(gone) = editor.deleted.get() else {
            return;
        };
        // After the editor's own step in the history is gone.
        set_timeout(
            move || {
                let of = |l: &Learn| matches!(l, Learn::HandIns(t) | Learn::HandIn(t, _) | Learn::Task(t) if *t == gone);
                if path.with_untracked(|p| p.iter().any(of)) {
                    path.update(|p| p.retain(|l| !of(l)));
                }
            },
            std::time::Duration::from_millis(100),
        );
    });

    let job = JobForm::new();
    let job_sent = workshop_task_files::SentNow::new();
    let reset = move |w: Option<String>| {
        save_note();
        form_of.set_value(None);
        work.clear();
        job.open.set(false);
        if editor.on.get_untracked() == EditorOn::Learning {
            editor.shut.run(());
        }
        if mailing.get_untracked() {
            mailing.set(false);
            emails.open_for.run(None);
        }
        pages.space.set(Load::Loading);
        open.set(w);
        load_space();
    };
    let open_for = Callback::new(move |(w, called, at): (String, String, Learn)| {
        // The same one with something half written: as it was left.
        let writing = job.open.get_untracked()
            || editor.open.get_untracked() && editor.on.get_untracked() == EditorOn::Learning;
        if !(writing && is_open(&w)) {
            path.set(if at == Learn::Space {
                Vec::new()
            } else {
                vec![at]
            });
            name.set(called);
            reset(Some(w));
        }
        from_address.set_value(false);
        route.set(Route::Learning);
    });
    // Asked for on a workshop's page, or in Manage.
    Effect::new(move |_| {
        if let Some((id, name)) = workshops.learn.get() {
            workshops.learn.set(None);
            open_for.run((id, name, Learn::Space));
        }
    });
    Effect::new(move |_| {
        if let Some(of) = managed.learn.get() {
            managed.learn.set(None);
            open_for.run(of);
        }
    });
    let at = Callback::new(move |(w, at): (String, Learn)| {
        let same = is_open(&w)
            || pages.space.with_untracked(
                |s| matches!(s, Load::Ready(s) if s.id == w || s.slug.as_ref() == Some(&w)),
            );
        if !(same && open.with_untracked(Option::is_some)) {
            open_for.run((w, String::new(), at));
            from_address.set_value(true);
            return;
        }
        let has = path.with_untracked(|p| p.iter().position(|l| *l == at));
        match has {
            Some(i) => path.update(|p| p.truncate(i + 1)),
            None if at == Learn::Space => path.set(Vec::new()),
            None => path.set(vec![at]),
        }
        route.set(Route::Learning);
    });
    let leave = move || {
        let w = open.get_untracked();
        reset(None);
        path.set(Vec::new());
        route.set(Route::Tabs);
        if from_address.get_value()
            && let Some(w) = w
        {
            workshops.wpg_from_week.run(w);
        }
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) && open.with_untracked(Option::is_some) {
            path.set(Vec::new());
            reset(None);
            if route.get_untracked() == Route::Learning {
                route.set(Route::Tabs);
            }
        }
        who
    });
    let go = Callback::new(move |to: Learn| path.update(|p| p.push(to)));
    // On PC the arrow is over the trace, and leads out of it.
    let back = Callback::new(move |()| {
        if pc.get_untracked() || path.with_untracked(Vec::is_empty) {
            leave();
        } else {
            path.update(|p| {
                p.pop();
            });
        }
    });

    // Handing work in (P3.02).
    let refresh = move |p: TaskPage| {
        let taken = p.may;
        pages.task.set(Load::Ready(p));
        if !taken {
            work.clear();
        }
        load_space();
    };
    let change = move |add: Vec<Attached>, remove: Vec<String>, key: Option<u32>| {
        let Some(task) = form_of.get_value() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.change_work(&s, &task, &add, &remove, None).await,
                Err(code) => Err(code),
            };
            if !is_form(&task) {
                return;
            }
            match got {
                Ok(p) if !p.may => refresh(p),
                Ok(p) => {
                    // What the rest of the team added shows too.
                    let has = p.draft.map(|d| d.files).unwrap_or_default();
                    let known: Vec<_> = work.files.attached().iter().map(key_of).collect();
                    for f in has {
                        if !known.contains(&key_of(&f)) {
                            work.files.add(f, Going::There);
                        }
                    }
                }
                Err(code) => {
                    // It isn't in the work: the row goes as it came, or comes back.
                    if let Some(key) = key {
                        work.files.files.update(|v| v.retain(|r| r.key != key));
                    }
                    pages.task.with_untracked(|p| {
                        if let Load::Ready(p) = p {
                            let had = p.draft.iter().flat_map(|d| &d.files);
                            for f in had.filter(|f| key_of(f).is_some_and(|k| remove.contains(&k)))
                            {
                                work.files.add(f.clone(), Going::There);
                            }
                        }
                    });
                    work.failed.set(Some(failed("ls-not-changed", code)));
                }
            }
        });
    };
    let attach = Callback::new(move |(key, file): (u32, web_sys::File)| {
        let (Some(task), Some(w)) = (
            form_of.get_value(),
            pages.task.with_untracked(|p| match p {
                Load::Ready(p) => Some(p.workshop.clone()),
                _ => None,
            }),
        ) else {
            return;
        };
        leptos::task::spawn_local(async move {
            let progress = move |p| {
                work.files.say(key, |r| r.going = Going::Sending(p));
            };
            let got =
                workshop_task_files::send(account, w.clone(), Some(task.clone()), &file, progress)
                    .await;
            match got {
                Ok(of) => {
                    let row = of.clone();
                    let took = is_form(&task)
                        && work.files.say(key, |r| {
                            r.of = row;
                            r.going = Going::There;
                        });
                    if took {
                        change(vec![of], Vec::new(), Some(key));
                    } else {
                        workshop_task_files::tidy(account, w, of.file.into_iter().collect());
                    }
                }
                Err(code) => {
                    if is_form(&task) {
                        work.files.files.update(|v| v.retain(|r| r.key != key));
                        let said = stopped(ui.lang.get_untracked(), &file.name(), &code);
                        work.failed.set(Some(said));
                    }
                }
            }
        });
    });
    let link = Callback::new(move |f: Attached| {
        let key = work.files.add(f.clone(), Going::There);
        change(vec![f], Vec::new(), Some(key));
    });
    let remove = Callback::new(move |key: u32| {
        let of = work
            .files
            .files
            .with_untracked(|v| v.iter().find(|r| r.key == key).map(|r| r.of.clone()));
        work.failed.set(None);
        work.files.files.update(|v| v.retain(|r| r.key != key));
        if let Some(id) = of.as_ref().and_then(key_of) {
            change(Vec::new(), vec![id], None);
        }
    });
    let hand_in = Callback::new(move |()| {
        let Some(task) = form_of.get_value() else {
            return;
        };
        if work.handing.get_untracked() {
            return;
        }
        work.handing.set(true);
        work.failed.set(None);
        let note = note_to_save();
        leptos::task::spawn_local(async move {
            let ask = async {
                let (supa, s) = account.server()?;
                if let Some(n) = &note {
                    supa.change_work(&s, &task, &[], &[], Some(n)).await?;
                    if is_form(&task) {
                        saved_note.set_value(n.clone());
                    }
                }
                supa.hand_in(&s, &task).await
            };
            let got: Result<TaskPage, ErrorCode> = ask.await;
            if !is_form(&task) {
                load_space();
                return;
            }
            work.handing.set(false);
            match got {
                Ok(p) => refresh(p),
                Err(code) => work.failed.set(Some(failed("ls-hand-failed", code))),
            }
        });
    });
    let acts = Acts {
        go,
        pick: Callback::new(move |to: Learn| path.set(vec![to])),
        back,
        retry: Callback::new(move |()| reload()),
        open: workshop_task_files::opener(account, false, move |said| {
            if let Some(said) = said {
                work.failed.set(Some(said));
            }
        }),
        open_session: workshop_task_files::opener(account, true, move |said| {
            pages.failed.set(said)
        }),
        work: WorkActs {
            attach,
            link,
            remove,
            hand_in,
        },
        text: Some(session_files::reader(account)),
    };

    // The team someone mentors (P3.06).
    let signing = RwSignal::new(None::<Signing>);
    let send_sign = move |people: Vec<String>, signed: bool| {
        let Some(w) = workshop() else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.sign_off(&s, &w, &people, signed).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(()) => load_top(false),
                Err(code) => team_failed.set(Some(failed("mt-sign-failed", code))),
            }
            // It shows as signed until the page read again says so.
            set_timeout(
                move || {
                    signing.update(|s| {
                        if s.as_ref().is_some_and(|s| s.people == people) {
                            *s = None;
                        }
                    });
                },
                std::time::Duration::from_millis(if signed { 600 } else { 0 }),
            );
        });
    };
    let sign = Callback::new(move |s: Signing| {
        team_failed.set(None);
        // One still waiting for its Undo is done now.
        if let Some(before) = signing.get_untracked() {
            send_sign(before.people, true);
        }
        signing.set(Some(s.clone()));
        let people = s.people.clone();
        after_undo(
            move || signing.get_untracked().as_ref() == Some(&s),
            move || send_sign(people, true),
        );
    });
    let email = Callback::new(move |(people, filter): (Vec<(String, String)>, String)| {
        let Some(w) = workshop() else { return };
        emails.write.run(To {
            workshop: w,
            people,
            filter,
        });
        mailing.set(true);
    });
    let edit_task = move |task: Task| {
        if let Some(w) = workshop() {
            editor.edit.run((EditorOn::Learning, w, task));
        }
    };
    let new_task = Callback::new(move |()| {
        let (scope, to) = match top.get_untracked() {
            Some(Learn::MyTeam(t)) => (Scope::Teams, vec![t]),
            Some(Learn::MyGroup(g)) => (Scope::Groups, vec![g]),
            _ => return,
        };
        edit_task(Task {
            scope,
            to,
            counts: true,
            ..Task::default()
        });
    });
    let job_team = move || job.team.with_untracked(|m| m.id.clone());
    let edit_job = Callback::new(move |()| {
        let known = pages.people.with_untracked(|p| match p {
            Load::Ready(p) if p.team.is_some() => Some(p.clone()),
            _ => None,
        });
        if let Some(p) = known {
            job_sent.take();
            job.fill(&p);
            job.open.set(true);
        }
    });
    let ids = |f: &[Attached]| -> Vec<String> { f.iter().filter_map(|f| f.file.clone()).collect() };
    Effect::new(move |was: Option<bool>| {
        let now = job.open.get();
        if was == Some(true) && !now {
            let kept = job.was.with_untracked(|w| ids(&w.2));
            let unused = job_sent
                .take()
                .into_iter()
                .filter(|f| !kept.contains(f))
                .collect();
            if let Some(w) = workshop() {
                workshop_task_files::tidy(account, w, unused);
            }
        }
        now
    });
    let save_job = Callback::new(move |()| {
        if job.saving.get_untracked() {
            return;
        }
        job.tried.set(true);
        job.failed.set(None);
        let Some(now) = job.job() else { return };
        let team = job_team();
        job.saving.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_team_job(&s, &team, &now.0, &now.1, &now.2).await,
                Err(code) => Err(code),
            };
            if job_team() != team {
                return;
            }
            job.saving.set(false);
            match got {
                Ok(()) => {
                    let before = job.was.with_untracked(|w| ids(&w.2));
                    let has = ids(&now.2);
                    let gone = before.into_iter().filter(|f| !has.contains(f)).collect();
                    if let Some(w) = workshop() {
                        workshop_task_files::tidy(account, w, gone);
                    }
                    job.was.set(now);
                    job.open.set(false);
                    load_space();
                    load_top(false);
                }
                Err(code) => job.failed.set(Some(failed("mt-job-failed", code))),
            }
        });
    });
    let team = TeamActs {
        person: Callback::new(move |p: String| go.run(Learn::Person(p))),
        hand_ins: Callback::new(move |t: String| go.run(Learn::HandIns(t))),
        hand_in: Callback::new(move |(t, who): (String, String)| go.run(Learn::HandIn(t, who))),
        new_task,
        edit_job,
        sign,
        undo: Callback::new(move |()| signing.set(None)),
        unsign: Callback::new(move |p: String| {
            team_failed.set(None);
            send_sign(vec![p], false);
        }),
        email,
        open: workshop_task_files::opener(account, false, move |said| team_failed.set(said)),
        retry: Callback::new(move |()| reload()),
        back,
        attach: workshop_task_files::attach(
            account,
            job.content,
            move || workshop().filter(|_| job.open.get_untracked()),
            job_sent,
        ),
        save_job,
    };
    let hands = checks.acts.run(Host {
        open_one: Callback::new(move |who: String| {
            if let Some(t) = checks.task.get_untracked() {
                go.run(Learn::HandIn(t, who));
            }
        }),
        task: Callback::new(|_| ()),
        edit: Callback::new(move |id: String| {
            edit_task(Task {
                id,
                ..Task::default()
            });
        }),
        email,
        back,
    });
    let others = Callback::new(move |(at, phone): (Learn, bool)| {
        match at {
        Learn::MyTeam(_) | Learn::MyGroup(_) => view! {
            <MyTeamView state=pages.people signing=signing failed=team_failed acts=team offline=offline phone=phone />
        }
        .into_any(),
        Learn::Person(_) => view! {
            <PersonView state=pages.person signing=signing failed=team_failed acts=team offline=offline phone=phone />
        }
        .into_any(),
        Learn::HandIns(_) => view! {
            <HandList form=checks.form acts=hands tasks=Vec::new() team=true offline=offline phone=phone />
        }
        .into_any(),
        Learn::HandIn(..) => {
            view! { <HandInView form=checks.form acts=hands task=true offline=offline phone=phone /> }.into_any()
        }
        _ => ().into_any(),
    }
    });
    let job_changed = job.changed();
    let over = Callback::new(move |phone: bool| {
        if editor.open.get() && editor.on.get() == EditorOn::Learning {
            return Some(editor.screen.run(phone));
        }
        job.open.get().then(|| {
            let leaving = Leaving::page(job.open, job_changed, job.saving.into());
            view! { <JobEditor form=job acts=team leaving=leaving offline=offline phone=phone /> }
                .into_any()
        })
    });
    let mail_open = Memo::new(move |_| mailing.get() && emails.open.with(Option::is_some));
    let screen = Screen::new(move |phone| {
        (move || {
            if mail_open.get() {
                return emails.screen.run(phone);
            }
            view! {
                <LearningScreen name=name pages=pages acts=acts offline=offline others=others over=over phone=phone />
            }
            .into_any()
        })
        .into_any()
    });
    Section {
        open,
        path,
        open_for,
        at,
        screen,
    }
}
