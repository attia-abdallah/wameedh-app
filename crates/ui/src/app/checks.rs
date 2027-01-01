//! Checking hand-ins (P3.05): the list of a task, one opened, Done, closing and reopening.
//! Workshop management and the learning space show the same one; each says where Back, Edit
//! and a person opened lead (`Host`).

use super::{Nav, Screen, workshop_task_files};
use crate::screens::hand_ins::{Ask, Email, HandActs, HandsForm, ReopenForm, ReopenSheet};
use crate::screens::task_words::say;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;

/// What the page it shows on does.
#[derive(Clone, Copy)]
pub struct Host {
    pub open_one: Callback<String>,
    pub task: Callback<String>,
    pub edit: Callback<String>,
    pub email: Email,
    pub back: Callback<()>,
}

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub form: HandsForm,
    /// The task whose hand-ins are open.
    pub task: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    pub open_one: Callback<Option<String>>,
    pub ask: Callback<Ask>,
    /// Counts what changed, for the pages that count hand-ins.
    pub changed: RwSignal<u32>,
    pub acts: Callback<Host, HandActs>,
    pub reload: Callback<()>,
    /// The window that asks until when, over any page.
    pub sheet: Screen,
}

/// Two days from now, "2026-12-14".
fn in_two_days() -> String {
    Day::parse(&crate::screens::tickets::today()).map_or(String::new(), |d| d.add_days(2).iso())
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        ui,
        offline,
        ..
    } = nav;
    let form = HandsForm::new();
    let reopen: ReopenForm = form.reopen;
    let task = RwSignal::new(None::<String>);
    let changed = RwSignal::new(0u32);
    let is_task = move |id: &str| task.with_untracked(|t| t.as_deref() == Some(id));
    let is_one = move |id: &str| form.one.with_untracked(|o| o.as_deref() == Some(id));
    let load = move || {
        let Some(id) = task.get_untracked() else {
            return;
        };
        let key = format!("hand-ins.{id}");
        let of = id.clone();
        account.read_kept(
            form.list,
            key,
            move || is_task(&id),
            async move |supa, s| supa.task_hand_ins(&s, &of).await,
        );
    };
    let load_one = move || {
        let (Some(id), Some(who)) = (task.get_untracked(), form.one.get_untracked()) else {
            return;
        };
        let key = format!("hand-in.{id}.{who}");
        let (of, one) = (id.clone(), who.clone());
        account.read_kept(
            form.page,
            key,
            move || is_task(&id) && is_one(&who),
            async move |supa, s| supa.hand_in_page(&s, &of, &one).await,
        );
    };
    let open_for = Callback::new(move |t: Option<String>| {
        form.clear();
        task.set(t);
        load();
    });
    let open_one = Callback::new(move |who: Option<String>| {
        form.clear_one();
        form.one.set(who);
        load_one();
    });
    let again = move || {
        load();
        load_one();
    };
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true) && !now {
            again();
        }
        now
    });
    let moved = move || {
        again();
        changed.update(|n| *n += 1);
    };
    let failed = move |key: &'static str, code: ErrorCode| {
        let said = [("code", code.as_str().to_string())];
        say(ui.lang.get_untracked(), key, said)
    };

    let done = Callback::new(move |()| {
        let (Some(id), Some(who)) = (task.get_untracked(), form.one.get_untracked()) else {
            return;
        };
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let comment = form.comment.get_untracked();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.check_work(&s, &id, &who, comment.trim()).await,
                Err(code) => Err(code),
            };
            let here = is_task(&id) && is_one(&who);
            if here {
                form.saving.set(false);
            }
            match got {
                Ok(()) => moved(),
                Err(code) if here => form.failed.set(Some(failed("hi-done-failed", code))),
                Err(_) => {}
            }
        });
    });
    let close = Callback::new(move |()| {
        let Some(id) = task.get_untracked() else {
            return;
        };
        form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.close_task(&s, &id).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(()) => moved(),
                Err(code) if is_task(&id) => {
                    form.failed.set(Some(failed("hi-close-failed", code)));
                }
                Err(_) => {}
            }
        });
    });

    let ask = Callback::new(move |a: Ask| {
        reopen.list.set(Load::Loading);
        reopen.picked.set(Vec::new());
        reopen.busy.set(false);
        reopen.failed.set(None);
        reopen.may_all.set(a.may_all);
        let some = a.some || !a.may_all;
        reopen
            .how
            .set(if some { "some" } else { "everyone" }.into());
        reopen.day.set(in_two_days());
        reopen.time.set("23:59".into());
        let choose = a.only.is_none();
        reopen.only.set(a.only);
        reopen.task.set(a.task.clone());
        reopen.open.set(true);
        if !choose {
            return;
        }
        account.read(reopen.list, async move |supa, s| {
            supa.task_hand_ins(&s, &a.task).await.map(|l| l.list)
        });
    });
    let do_reopen = Callback::new(move |()| {
        if reopen.busy.get_untracked() {
            return;
        }
        reopen.busy.set(true);
        reopen.failed.set(None);
        let id = reopen.task.get_untracked();
        let (until, who) = (reopen.until(), reopen.who());
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.reopen_task(&s, &id, &until, who.as_deref()).await,
                Err(code) => Err(code),
            };
            reopen.busy.set(false);
            match got {
                Ok(()) => {
                    reopen.open.set(false);
                    form.picking.set(false);
                    moved();
                }
                Err(code) => reopen.failed.set(Some(failed("hi-reopen-failed", code))),
            }
        });
    });
    let open = workshop_task_files::opener(
        account,
        Some(wameedh_supa::learning::Whose::Workshop),
        move |said| form.failed.set(said),
    );
    let retry = Callback::new(move |()| again());
    let acts = Callback::new(move |h: Host| HandActs {
        open_one: h.open_one,
        done,
        ask,
        close,
        edit: h.edit,
        email: h.email,
        task: h.task,
        open,
        retry,
        back: h.back,
    });
    let sheet =
        Screen::new(move |_| view! { <ReopenSheet form=reopen on_reopen=do_reopen /> }.into_any());
    Section {
        form,
        task,
        open_for,
        open_one,
        ask,
        changed,
        acts,
        reload: retry,
        sheet,
    }
}
