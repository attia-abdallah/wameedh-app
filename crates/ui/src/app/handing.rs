//! Handing work in (P3.02, P6.19): what is put together for a task, a workshop's or a
//! project's, kept by the server as it changes, and handed in once.

use super::workshop_task_files;
use crate::app::Ui;
use crate::screens::session_files::Going;
use crate::screens::task_words::say;
use crate::screens::workshop_task_page::{WorkActs, WorkForm, stopped};
use crate::session::Account;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::learning::{TaskPage, Whose};
use wameedh_supa::session_content::Attached;

/// How long after the last word the note is saved.
const REST: std::time::Duration = std::time::Duration::from_millis(1500);

/// A file's id, or a link's address.
fn key_of(f: &Attached) -> Option<String> {
    f.file.clone().or_else(|| f.link.clone())
}

#[derive(Clone, Copy)]
pub struct Handing {
    pub acts: WorkActs,
    /// Saves the note now, if it changed.
    pub save: Callback<()>,
    /// The form is no task's any more.
    pub forget: Callback<()>,
    form_of: StoredValue<Option<String>>,
}

impl Handing {
    /// The form holds this task's work.
    pub fn is_for(&self, task: &str) -> bool {
        self.form_of.with_value(|f| f.as_deref() == Some(task))
    }
}

/// `after`: it was handed in, or something of it changed; what lists it is read again.
pub fn start(
    account: Account,
    ui: Ui,
    work: WorkForm,
    task_page: RwSignal<Load<TaskPage>>,
    after: Callback<()>,
) -> Handing {
    let failed = move |key: &'static str, code: ErrorCode| {
        let said = [("code", code.as_str().to_string())];
        say(ui.lang.get_untracked(), key, said)
    };
    let whose = move || {
        task_page.with_untracked(|p| match p {
            Load::Ready(p) => p.place().0,
            _ => Whose::default(),
        })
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
        task_page.with(|p| {
            if let Load::Ready(p) = p
                && !is_form(&p.line.id)
            {
                fill(p);
            }
        });
    });
    let note_to_save = move || {
        let now = work.note.get_untracked().trim().to_string();
        let may = task_page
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
                Ok((supa, s)) => {
                    supa.change_work(&s, whose(), &task, &[], &[], Some(&note))
                        .await
                }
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

    // Handing work in (P3.02).
    let refresh = move |p: TaskPage| {
        let taken = p.may;
        task_page.set(Load::Ready(p));
        if !taken {
            work.clear();
        }
        after.run(());
    };
    let change = move |add: Vec<Attached>, remove: Vec<String>, key: Option<u32>| {
        let Some(task) = form_of.get_value() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.change_work(&s, whose(), &task, &add, &remove, None)
                        .await
                }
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
                    task_page.with_untracked(|p| {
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
            task_page.with_untracked(|p| match p {
                Load::Ready(p) => Some(p.place()),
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
                    supa.change_work(&s, whose(), &task, &[], &[], Some(n))
                        .await?;
                    if is_form(&task) {
                        saved_note.set_value(n.clone());
                    }
                }
                supa.hand_in(&s, whose(), &task).await
            };
            let got: Result<TaskPage, ErrorCode> = ask.await;
            if !is_form(&task) {
                after.run(());
                return;
            }
            work.handing.set(false);
            match got {
                Ok(p) => refresh(p),
                Err(code) => work.failed.set(Some(failed("ls-hand-failed", code))),
            }
        });
    });
    Handing {
        acts: WorkActs {
            attach,
            link,
            remove,
            hand_in,
        },
        save: Callback::new(move |()| save_note()),
        forget: Callback::new(move |()| form_of.set_value(None)),
        form_of,
    }
}
