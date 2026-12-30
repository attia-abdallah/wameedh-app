//! Meetings (P7.14, R136): the reader's lists, the one open with what was added and its
//! report, calling one, and the copy the device keeps to show offline.

use super::{Nav, Route, Screen, finder};
use crate::screens::meeting::{Acts as MeetingActs, Desk, Meeting, MeetingState};
use crate::screens::meeting_form::{MeetingForm, MeetingFormPage};
use crate::screens::meetings::{Acts, ListsState, Look, Meetings};
use crate::screens::shell::TabId;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use crate::shared::task_files;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::meetings::{Lists, Page, SeenBy};
use wameedh_supa::tasks::TaskFile;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: Callback<()>,
    /// One meeting, from a note or its address.
    pub open_one: Callback<String>,
    pub picked: RwSignal<Option<String>>,
    /// Me's row: there is a meeting to see, or the reader may call one.
    pub any: Signal<bool>,
    pub screen: Screen,
}

pub fn start(nav: Nav, today: Day) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        route,
        tab,
        to_tabs,
        ..
    } = nav;
    let state = RwSignal::new(ListsState::Loading);
    let one = RwSignal::new(MeetingState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let desk = Desk::new();
    let form = MeetingForm::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };

    let load = move || {
        let Some(id) = untrack(user) else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.meetings_list(&s).await,
                Err(code) => Err(code),
            };
            // Another account since.
            if untrack(user).as_ref() != Some(&id) {
                return;
            }
            let failed = got.is_err();
            let key = format!("wameedh.meetings.{id}");
            let new = shown_or_kept(got, &key);
            if failed
                && matches!(new, Load::Error(_))
                && state.with_untracked(|s| matches!(s, Load::Ready(_)))
            {
                return;
            }
            loaded_at.set(failed.then(|| kept::<Lists>(&key).map(|k| k.1)).flatten());
            state.set(new);
        });
    };
    let reads = StoredValue::new(0_u32);
    let load_one = move || {
        let (Some(who), Some(id)) = (untrack(user), look.picked.get_untracked()) else {
            return;
        };
        reads.update_value(|n| *n += 1);
        let mine = reads.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.meeting_page(&s, &id).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() == Some(&who)
                && reads.get_value() == mine
                && look.picked.get_untracked().as_ref() == Some(&id)
            {
                // Each one read is kept: it opens again without a connection.
                one.set(shown_or_kept(got, &format!("wameedh.meeting.{who}.{id}")));
            }
        });
    };
    // Read when someone signs in, each time Me opens (its row) and each time it is opened.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        let on_me = tab.get() == TabId::Me || pc_section.get() == "me";
        let here = route.with(|r| *r == Route::Meetings);
        let other = was.as_ref() != Some(&who);
        if other && was.is_some() {
            state.set(ListsState::Loading);
            one.set(MeetingState::Loading);
            look.clear();
            desk.clear();
            form.end();
            form.titles.set(Vec::new());
        }
        if other || on_me || here {
            load();
        }
        who
    });
    Effect::new(move |_| {
        let id = look.picked.get();
        desk.clear();
        one.set(MeetingState::Loading);
        if id.is_some() {
            // The form makes way for it, half written.
            form.open.set(false);
            load_one();
        }
    });

    // Files, sent like a ticket's --------------------------------------------
    task_files::sweep(account, desk.files.loose);
    let send_file = task_files::sender(account);
    let open_file = Callback::new(move |f: TaskFile| {
        task_files::open(account, f.id, move |code| desk.failed.set(Some(code)));
    });

    // What is done in the one open --------------------------------------------
    macro_rules! act {
        ($what:expr, |$supa:ident, $s:ident, $id:ident| $call:expr, $then:expr) => {{
            let Some($id) = look.picked.get_untracked() else {
                return;
            };
            if desk.busy.get_untracked().is_some() {
                return;
            }
            desk.busy.set(Some($what));
            desk.failed.set(None);
            leptos::task::spawn_local(async move {
                let got: Result<Page, ErrorCode> = match account.server() {
                    Ok(($supa, $s)) => $call.await,
                    Err(code) => Err(code),
                };
                if got.is_ok() {
                    load();
                }
                // Another is open by now: only the lists change.
                if look.picked.get_untracked().as_ref() != Some(&$id) {
                    return;
                }
                desk.busy.set(None);
                match got {
                    Ok(p) => {
                        one.set(Load::Ready(p));
                        $then();
                    }
                    Err(code) => desk.failed.set(Some(code.as_str().into())),
                }
            });
        }};
    }
    let add = Callback::new(move |()| {
        let words = desk.adding.get_untracked() == "text";
        let body = if words {
            desk.text.get_untracked()
        } else {
            Vec::new()
        };
        let files = if words { Vec::new() } else { desk.files.ids() };
        act!(
            "add",
            |supa, s, id| supa.meeting_add(&s, &id, body, &files),
            move || {
                if words {
                    desk.text.set(Vec::new());
                } else {
                    desk.files.empty(true);
                }
                desk.add_open.set(false);
            }
        )
    });
    let take_off = Callback::new(move |added: String| {
        act!(
            "off",
            |supa, s, id| async {
                let _ = &id;
                supa.meeting_take_off(&s, &added).await
            },
            // Its files go to the trash with it.
            move || task_files::tidy(account, Vec::new())
        )
    });
    let ask = Callback::new(move |()| {
        let made = desk.question.questions;
        let Some(q) = made.with_untracked(|l| l.first().cloned()) else {
            return;
        };
        let (saving, failed) = (desk.question.saving, desk.question.failed);
        let Some(id) = look.picked.get_untracked() else {
            return;
        };
        saving.set(true);
        failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.meeting_ask(&s, &id, &q).await,
                Err(code) => Err(code),
            };
            if look.picked.get_untracked().as_ref() != Some(&id) {
                return;
            }
            match got {
                Ok(p) => {
                    one.set(Load::Ready(p));
                    desk.asking.set(false);
                }
                // What was written stays, to try again.
                Err(code) => failed.set(Some(code)),
            }
            saving.set(false);
        });
    });
    let answer = Callback::new(move |added: String| {
        let said = desk
            .answers
            .values
            .with_untracked(|m| m.get(&added).cloned())
            .unwrap_or_default();
        act!(
            "answer",
            |supa, s, id| async {
                let _ = &id;
                supa.meeting_answer(&s, &added, &said).await
            },
            || ()
        )
    });
    let report = Callback::new(move |()| {
        let body = desk.report.get_untracked();
        let came: Vec<String> = desk.came.get_untracked().into_iter().collect();
        act!(
            "report",
            |supa, s, id| supa.meeting_report(&s, &id, body, &came),
            move || {
                desk.writing.set(false);
                desk.saved.set(true);
            }
        )
    });
    let shown_to = Callback::new(move |who: SeenBy| {
        act!(
            "shown",
            |supa, s, id| supa.meeting_shown_to(&s, &id, who),
            move || desk.see_open.set(false)
        )
    });
    let cancel = Callback::new(move |()| {
        let Some(id) = look.picked.get_untracked() else {
            return;
        };
        desk.busy.set(Some("cancel"));
        desk.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_meeting(&s, &id).await,
                Err(code) => Err(code),
            };
            let still = look.picked.get_untracked().as_ref() == Some(&id);
            match got {
                Err(code) if code != ErrorCode::W404 => {
                    if still {
                        desk.busy.set(None);
                        desk.failed.set(Some(code.as_str().into()));
                    }
                }
                // Already gone is what was wanted.
                _ => {
                    task_files::tidy(account, Vec::new());
                    load();
                    if still {
                        look.picked.set(None);
                    }
                }
            }
        });
    });

    // Calling one -----------------------------------------------------------------
    Effect::new(move |_| {
        if !form.open.get() {
            return;
        }
        let Some(who) = untrack(user) else { return };
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(t) = supa.meeting_titles(&s).await
                && untrack(user).as_ref() == Some(&who)
            {
                form.titles.set(t);
            }
        });
    });
    finder::answer(account, form.finder, || true);
    let save = Callback::new(move |()| {
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let draft = form.written();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_meeting(&s, &draft).await,
                Err(code) => Err(code),
            };
            form.saving.set(false);
            match got {
                Err(code) => form.failed.set(Some(code.as_str().into())),
                Ok(id) => {
                    let was_open = form.open.get_untracked();
                    form.end();
                    load();
                    // Gone elsewhere meanwhile, it stays there.
                    if was_open {
                        if look.picked.get_untracked().as_ref() == Some(&id) {
                            load_one();
                        } else {
                            look.picked.set(Some(id));
                        }
                    }
                }
            }
        });
    });

    let acts = Acts {
        retry: Callback::new(move |()| {
            state.set(ListsState::Loading);
            load();
        }),
        add: Callback::new(move |()| form.add()),
        leave: to_tabs,
    };
    let meeting_acts = MeetingActs {
        back: Callback::new(move |()| look.picked.set(None)),
        retry: Callback::new(move |()| {
            one.set(MeetingState::Loading);
            load_one();
        }),
        add,
        take_off,
        ask,
        answer,
        report,
        shown_to,
        edit: Callback::new(move |p: Page| form.edit(&p)),
        cancel,
        send_file,
        open_file,
    };
    let screen = move |phone: bool| {
        let the_form = ViewFn::from(move || {
            view! { <MeetingFormPage form=form phone=phone today=today offline=offline on_save=save /> }
        });
        let the_one = ViewFn::from(move || {
            view! { <Meeting state=one desk=desk acts=meeting_acts today=today phone=phone offline=offline /> }
        });
        view! {
            <Meetings state=state look=look acts=acts today=today phone=phone offline=offline
                loaded_at=loaded_at writing=form.open reporting=Signal::derive(move || desk.writing.get() || desk.asking.get()) form=the_form one=the_one />
        }
    };
    let go = move |id: Option<String>| {
        form.open.set(false);
        if look.picked.get_untracked() != id {
            look.picked.set(id);
        }
        route.set(Route::Meetings);
    };
    Section {
        open: Callback::new(move |()| go(None)),
        open_one: Callback::new(move |id| go(Some(id))),
        picked: look.picked,
        any: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(l) => l.call || !(l.upcoming.is_empty() && l.history.is_empty()),
                _ => false,
            })
        }),
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
