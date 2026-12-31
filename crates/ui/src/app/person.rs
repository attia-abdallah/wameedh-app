//! The Person page (P0.31) and what is done from it: suspend, close, unlock, notify, stars,
//! the log, posts, a field filled by an admin.

use super::people;
use super::{Nav, Screen};
use crate::screens::notify::{NotifyState, SendNotification};
use crate::screens::person::{PageState, Person as PersonPage, PersonTab};
use crate::screens::person_attendance::{AttendanceState, Fix, FixForm, PersonAttendance};
use crate::screens::person_log::{LogNoteSheet, LogState, PersonLog, PostsReasonSheet};
use crate::screens::stars::{GiveStarSheet, PointsAndStars, StarsState, TakeBackSheet};
use crate::screens::ticket_files::Files;
use crate::shared::task_files;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub notify_dialog: RwSignal<bool>,
    pub notify_screen: Screen,
    pub notify_to: RwSignal<Option<(Vec<String>, String)>>,
    pub person_screen: Screen,
    /// Writes to several people: who, and their names.
    pub write_to: Callback<(Vec<String>, String)>,
}

pub fn start(nav: Nav, people: people::Section) -> Section {
    let Nav {
        account,
        offline,
        ui,
        ..
    } = nav;
    let people::Section {
        catalogue,
        gives_titles,
        load_person,
        open_give,
        people_card,
        person_closing,
        person_done,
        person_known,
        person_open,
        person_standing,
        person_state,
        person_tab,
        unlock_done,
        ..
    } = people;
    let suspend_open = RwSignal::new(false);
    // P0.42 Unlock an answer: which answer, the dialog, and the line after unlocking.
    let unlock_key = RwSignal::new(None::<String>);
    let unlock_open = RwSignal::new(false);
    let unlock_state = RwSignal::new(crate::screens::unlock::UnlockState::Idle);
    let suspend_state = RwSignal::new(crate::screens::suspend::SuspendState::Idle);
    let suspend_ending = RwSignal::new(false);
    let close_open = RwSignal::new(false);
    let close_state = RwSignal::new(crate::screens::close_account::CloseState::Confirm);
    let person_name = Signal::derive(move || match person_state.get() {
        PageState::Ready(p) => p.full_name.clone(),
        _ => person_known.get().0,
    });
    let person_gender = Signal::derive(move || match person_state.get() {
        PageState::Ready(p) => p.admin_value("gender"),
        _ => None,
    });
    let suspend_now = Callback::new(move |req: crate::screens::suspend::SuspendRequest| {
        use crate::screens::suspend::SuspendState;
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        suspend_state.set(SuspendState::Sending);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                suspend_state.set(SuspendState::Failed("D-503".into()));
                return;
            };
            match supa
                .suspend_person(&s, &id, req.until.as_deref(), &req.reason)
                .await
            {
                Ok(()) => {
                    person_standing.update(|st| {
                        st.banned = req.until.is_none();
                        st.until = req.until.clone();
                    });
                    suspend_state.set(SuspendState::Idle);
                    suspend_open.set(false);
                }
                Err(code) => suspend_state.set(SuspendState::Failed(code.as_str().into())),
            }
        });
    });
    let end_suspension = Callback::new(move |_| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        suspend_ending.set(true);
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && supa.end_suspension(&s, &id).await.is_ok()
            {
                person_standing.update(|st| {
                    st.banned = false;
                    st.until = None;
                });
            }
            suspend_ending.set(false);
        });
    });
    let person_username = Signal::derive(move || match person_state.get() {
        PageState::Ready(p) => p.username.clone(),
        _ => None,
    });
    let close_now = Callback::new(move |reason: String| {
        use crate::screens::close_account::CloseState;
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        close_state.set(CloseState::Closing);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                close_state.set(CloseState::Failed("D-503".into()));
                return;
            };
            match supa.close_account(&s, &id, &reason).await {
                Ok(()) => {
                    let c = supa.account_closing(&s, &id).await.unwrap_or_default();
                    close_state.set(CloseState::Closed {
                        on: c.closed_on.clone().unwrap_or_default(),
                        by: c.closed_by.clone(),
                        reason: c.reason.clone(),
                    });
                    person_closing.set(c);
                    load_person.run(id);
                }
                Err(code) => close_state.set(CloseState::Failed(code.as_str().into())),
            }
        });
    });
    let reopen_now = Callback::new(move |_| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && supa.reopen_account(&s, &id).await.is_ok()
            {
                close_open.set(false);
                load_person.run(id);
            }
        });
    });
    let unlocks = Signal::derive(move || account.powers.with(|p| p.get("people").edit));
    let unlock_question = Signal::derive(move || {
        let lang = ui.lang.get();
        match (person_state.get(), unlock_key.get()) {
            (PageState::Ready(p), Some(k)) => p
                .answers
                .iter()
                .find(|a| a.key == k)
                .map(|a| a.label.get(lang.tag()).to_string())
                .unwrap_or_default(),
            _ => String::new(),
        }
    });
    let unlock_first =
        Signal::derive(move || crate::screens::unlock::first_name(&person_name.get()));
    let unlock_now = Callback::new(move |reason: String| {
        use crate::screens::unlock::UnlockState;
        let (Some(id), Some(key)) = (person_open.get_untracked(), unlock_key.get_untracked())
        else {
            return;
        };
        unlock_state.set(UnlockState::Unlocking);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                unlock_state.set(UnlockState::Failed("D-503".into()));
                return;
            };
            match supa.unlock_answer(&s, &id, &key, &reason).await {
                Ok(()) => {
                    unlock_open.set(false);
                    unlock_done.set(true);
                    load_person.run(id);
                }
                Err(code) => unlock_state.set(UnlockState::Failed(code.as_str().into())),
            }
        });
    });
    let notify_to = RwSignal::new(None::<(Vec<String>, String)>);
    let notify_state = RwSignal::new(NotifyState::Editing);
    let notify_without = RwSignal::new(None::<u32>);
    let notifies = Signal::derive(move || account.powers.with(|p| p.get("notify").edit));
    // From the Person page on PC it's a dialog (242:112870), closing onto a line under the
    // tabs once sent (242:113261).
    let notify_pc = crate::screens::shell::use_pc();
    let notify_dialog = RwSignal::new(false);
    let notify_dialog_open = RwSignal::new(false);
    Effect::new(move |_| {
        if !notify_dialog_open.get() && notify_dialog.get_untracked() {
            notify_dialog.set(false);
            notify_to.set(None);
        }
    });
    Effect::new(move |_| {
        if let NotifyState::Sent { .. } = notify_state.get()
            && notify_dialog.get_untracked()
        {
            let first = notify_to.with_untracked(|t| {
                t.as_ref()
                    .map(|t| crate::shared::names::first_name(&t.1).to_string())
                    .unwrap_or_default()
            });
            let mut a = fluent_bundle::FluentArgs::new();
            a.set("first", first);
            person_done.set(Some(crate::i18n::t(
                ui.lang.get_untracked(),
                // A push too, when a device of theirs takes it (242:113261).
                if notify_without.get_untracked() == Some(0) {
                    "notify-sent-to-push"
                } else {
                    "notify-sent-to"
                },
                Some(&a),
            )));
            notify_dialog_open.set(false);
        }
    });
    // Several people at once, a page of its own (P8.02).
    let write_to = Callback::new(move |(ids, names): (Vec<String>, String)| {
        if ids.is_empty() {
            return;
        }
        notify_dialog.set(false);
        notify_dialog_open.set(false);
        notify_state.set(NotifyState::Editing);
        notify_without.set(None);
        notify_to.set(Some((ids.clone(), names)));
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && let Ok(n) = supa.without_push(&s, &ids).await
                && notify_to.with_untracked(|t| t.as_ref().is_some_and(|t| t.0 == ids))
            {
                notify_without.set(Some(n));
            }
        });
    });
    let open_notify = Callback::new(move |_| {
        if let (Some(id), PageState::Ready(p)) =
            (person_open.get_untracked(), person_state.get_untracked())
        {
            let dialog = notify_pc.get_untracked();
            notify_dialog.set(dialog);
            notify_dialog_open.set(dialog);
            person_done.set(None);
            notify_state.set(NotifyState::Editing);
            notify_to.set(Some((vec![id.clone()], p.full_name.clone())));
            notify_without.set(None);
            leptos::task::spawn_local(async move {
                if let Ok((supa, s)) = account.server()
                    && let Ok(n) = supa.without_push(&s, std::slice::from_ref(&id)).await
                    && notify_to.with_untracked(|t| t.as_ref().is_some_and(|t| t.0[0] == id))
                {
                    notify_without.set(Some(n));
                }
            });
        }
    });
    let send_notify = Callback::new(move |draft: wameedh_supa::notify::Draft| {
        let Some((people, _)) = notify_to.get_untracked() else {
            return;
        };
        notify_state.set(NotifyState::Sending);
        let lang = ui.lang.get_untracked();
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                notify_state.set(NotifyState::NotSent("D-503".into()));
                return;
            };
            let st = match supa.send_notification(&s, &people, &draft).await {
                Ok(sent) if draft.by_email => {
                    match supa.notify_email(&s, &sent.batch, lang.tag()).await {
                        Ok(()) => NotifyState::Sent {
                            n: sent.sent,
                            emailed: true,
                        },
                        Err(code) => NotifyState::EmailNotSent {
                            n: sent.sent,
                            code: code.as_str().into(),
                        },
                    }
                }
                Ok(sent) => NotifyState::Sent {
                    n: sent.sent,
                    emailed: false,
                },
                Err(code) => NotifyState::NotSent(code.as_str().into()),
            };
            notify_state.set(st);
        });
    });
    let notify_screen = move |phone: bool| {
        view! {
            <SendNotification
                to=Signal::derive(move || notify_to.with(|t| t.as_ref().map(|t| t.1.clone()).unwrap_or_default()))
                count=Signal::derive(move || notify_to.with(|t| t.as_ref().map_or(0, |t| t.0.len() as u32)))
                without=notify_without state=notify_state phone=phone on_send=send_notify
                on_back=Callback::new(move |_| notify_to.set(None)) />
        }
    };
    let stars_state = RwSignal::new(StarsState::Loading);
    let stars_msg = RwSignal::new(None::<crate::screens::past_years::YearMessage>);
    let star_give_open = RwSignal::new(false);
    let star_take_open = RwSignal::new(false);
    let star_take = RwSignal::new(None::<(String, u32)>);
    let star_busy = RwSignal::new(false);
    let gives_stars = Signal::derive(move || account.powers.with(|p| p.get("badges").edit));
    let shows_points = Signal::derive(move || {
        account.powers.with(|p| {
            let (b, q) = (p.get("badges"), p.get("points"));
            b.view || b.edit || q.view || q.edit
        })
    });
    let load_stars = move |id: String| {
        stars_state.set(StarsState::Loading);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                stars_state.set(StarsState::Error("D-503".into()));
                return;
            };
            let got = supa.person_stars(&s, &id).await;
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                stars_state.set(match got {
                    Ok(st) => StarsState::Ready(st),
                    Err(code) => StarsState::Error(code.as_str().into()),
                });
            }
        });
    };
    // The tab loads when it's chosen, and again for each person.
    Effect::new(move |_| {
        let on = person_tab.get() == PersonTab::Points;
        if let (true, Some(id)) = (on, person_open.get()) {
            stars_msg.set(None);
            load_stars(id);
        }
    });
    let star_first =
        move || person_name.with_untracked(|n| crate::shared::names::first_name(n).to_string());
    let star_failed = move |code: wameedh_core::ErrorCode| {
        let mut a = fluent_bundle::FluentArgs::new();
        a.set("code", code.as_str());
        stars_msg.set(Some(crate::screens::past_years::YearMessage {
            ok: false,
            text: crate::i18n::t(ui.lang.get_untracked(), "stars-not-saved", Some(&a)),
        }));
    };
    let give_star = Callback::new(move |(reason, count): (String, u32)| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        star_busy.set(true);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                star_busy.set(false);
                star_failed(wameedh_core::ErrorCode::D503);
                return;
            };
            let got = supa.give_star(&s, &id, &reason, count).await;
            star_busy.set(false);
            star_give_open.set(false);
            match got {
                Ok(()) => {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("first", star_first());
                    a.set("n", count);
                    stars_msg.set(Some(crate::screens::past_years::YearMessage {
                        ok: true,
                        text: crate::i18n::t(ui.lang.get_untracked(), "stars-given", Some(&a)),
                    }));
                    load_stars(id);
                }
                Err(code) => star_failed(code),
            }
        });
    });
    let take_back_star = Callback::new(move |_| {
        let (Some(id), Some((star, n))) = (person_open.get_untracked(), star_take.get_untracked())
        else {
            return;
        };
        star_busy.set(true);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                star_busy.set(false);
                star_failed(wameedh_core::ErrorCode::D503);
                return;
            };
            let got = supa.take_back_star(&s, &star).await;
            star_busy.set(false);
            star_take_open.set(false);
            match got {
                Ok(()) => {
                    let mut a = fluent_bundle::FluentArgs::new();
                    a.set("n", n);
                    stars_msg.set(Some(crate::screens::past_years::YearMessage {
                        ok: true,
                        text: crate::i18n::t(ui.lang.get_untracked(), "stars-taken-back", Some(&a)),
                    }));
                    load_stars(id);
                }
                Err(code) => star_failed(code),
            }
        });
    });
    let points_tab = ViewFn::from(move || {
        view! {
            <PointsAndStars state=stars_state message=stars_msg name=person_name
                on_give=Callback::new(move |_| star_give_open.set(true))
                on_take_back=Callback::new(move |(id, n): (String, u32)| {
                    star_take.set(Some((id, n)));
                    star_take_open.set(true);
                })
                on_retry=Callback::new(move |_| {
                    if let Some(id) = person_open.get_untracked() {
                        load_stars(id);
                    }
                }) />
        }
    });
    let points_tab = StoredValue::new(points_tab);
    let log_state = RwSignal::new(LogState::Loading);
    let shows_log = Signal::derive(move || account.powers.with(|p| p.get("audit_log").view));
    let log_notes = Signal::derive(move || account.powers.with(|p| p.app_admin));
    let note_open = RwSignal::new(false);
    let note_entry = RwSignal::new(0i64);
    let note_start = RwSignal::new(String::new());
    let note_busy = RwSignal::new(false);
    let load_log = move |id: String| {
        log_state.set(LogState::Loading);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                log_state.set(LogState::Error("D-503".into()));
                return;
            };
            let got = supa.person_log(&s, &id).await;
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                log_state.set(match got {
                    Ok(list) => LogState::Ready(list),
                    Err(code) => LogState::Error(code.as_str().into()),
                });
            }
        });
    };
    Effect::new(move |_| {
        let on = person_tab.get() == PersonTab::Log;
        if let (true, Some(id)) = (on, person_open.get()) {
            load_log(id);
        }
    });
    let save_note = Callback::new(move |note: String| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        let entry = note_entry.get_untracked();
        note_busy.set(true);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                note_busy.set(false);
                return;
            };
            let got = supa.set_log_note(&s, entry, &note).await;
            note_busy.set(false);
            if got.is_ok() {
                note_open.set(false);
                load_log(id);
            }
        });
    });
    let log_tab = StoredValue::new(ViewFn::from(move || {
        view! {
            <PersonLog state=log_state catalogue=catalogue notes=log_notes
                phone=!crate::screens::shell::use_pc().get_untracked()
                on_note=Callback::new(move |(entry, note): (i64, String)| {
                    note_entry.set(entry);
                    note_start.set(note);
                    note_open.set(true);
                })
                on_retry=Callback::new(move |_| {
                    if let Some(id) = person_open.get_untracked() {
                        load_log(id);
                    }
                }) />
        }
    }));
    // P8.04 Attendance: read when its tab is chosen, and again after a correction.
    let came_state = RwSignal::new(AttendanceState::Loading);
    let fix_form = FixForm::new();
    let load_came = move |id: String| {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.person_attendance(&s, &id).await,
                Err(code) => Err(code),
            };
            if person_open.get_untracked().as_deref() == Some(id.as_str()) {
                came_state.set(got.into());
            }
        });
    };
    Effect::new(move |_| {
        let on = person_tab.get() == PersonTab::Attendance;
        if let (true, Some(id)) = (on, person_open.get()) {
            came_state.set(AttendanceState::Loading);
            load_came(id);
        }
    });
    let fix = Callback::new(move |f: Fix| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        if fix_form.busy.get_untracked() {
            return;
        }
        fix_form.busy.set(true);
        fix_form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.mark_attendance(
                        &s,
                        &f.session,
                        std::slice::from_ref(&id),
                        Some(&f.status),
                        f.reason.as_deref(),
                    )
                    .await
                }
                Err(code) => Err(code),
            };
            fix_form.busy.set(false);
            match got {
                Ok(()) => {
                    fix_form.open.set(false);
                    load_came(id);
                }
                Err(code) => fix_form.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let came_tab = StoredValue::new(ViewFn::from(move || {
        view! {
            <PersonAttendance state=came_state form=fix_form first=unlock_first gender=person_gender
                offline=offline this_year=js_sys::Date::new_0().get_full_year() as i32
                on_fix=fix
                on_retry=Callback::new(move |()| {
                    if let Some(id) = person_open.get_untracked() {
                        came_state.set(AttendanceState::Loading);
                        load_came(id);
                    }
                })
                phone=!crate::screens::shell::use_pc().get_untracked() />
        }
    }));
    let shows_came = Signal::derive(move || {
        account
            .powers
            .with(|p| p.get("people").view || p.get("attendance").view)
    });
    // "Doesn't want to appear in posts" (174:79936): on asks why; off saves at once.
    let posts_on = RwSignal::new(false);
    let posts_saved = RwSignal::new(false);
    let posts_open = RwSignal::new(false);
    let posts_busy = RwSignal::new(false);
    let posts_error = RwSignal::new(None::<String>);
    let switches_posts = Signal::derive(move || {
        account
            .powers
            .with(|p| p.get("people").edit || p.get("pictures").edit)
    });
    Effect::new(move |_| {
        let saved = person_state.with(|st| match st {
            PageState::Ready(p) => p.admin_value("no_posts").as_deref() == Some("true"),
            _ => false,
        });
        posts_saved.set(saved);
        posts_on.set(saved);
        posts_error.set(None);
    });
    let save_posts = move |on: bool, why: String| {
        let Some(id) = person_open.get_untracked() else {
            return;
        };
        posts_busy.set(true);
        posts_error.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                posts_busy.set(false);
                posts_error.set(Some("D-503".into()));
                posts_on.set(posts_saved.get_untracked());
                return;
            };
            let got = supa.set_no_posts(&s, &id, on, &why).await;
            let page = match got {
                Ok(()) => supa.person_page(&s, &id).await.ok(),
                Err(_) => None,
            };
            // Saved first, so closing the sheet doesn't put the switch back.
            if got.is_ok() {
                posts_saved.set(on);
            }
            posts_busy.set(false);
            posts_open.set(false);
            match got {
                Ok(()) => {
                    if let Some(p) =
                        page.filter(|_| person_open.get_untracked().as_deref() == Some(id.as_str()))
                    {
                        person_state.set(PageState::Ready(Box::new(p)));
                    }
                }
                Err(code) => {
                    posts_error.set(Some(code.as_str().into()));
                    posts_on.set(posts_saved.get_untracked());
                }
            }
        });
    };
    Effect::new(move |_| {
        let on = posts_on.get();
        if on == posts_saved.get_untracked() || posts_busy.get_untracked() {
            return;
        }
        if on {
            posts_open.set(true);
        } else {
            save_posts(false, String::new());
        }
    });
    // P0.31 fill a field (747:487): the people power (edit), or the pictures power where
    // the field lets the media team change it.
    let fill_open = RwSignal::new(false);
    let fill_key = RwSignal::new(None::<String>);
    let fill_busy = RwSignal::new(false);
    let fill_files = Files::new();
    task_files::sweep(account, fill_files.loose);
    let send_file = task_files::sender(account);
    let open_file = Callback::new(move |id: String| {
        task_files::open(account, id, move |code| posts_error.set(Some(code)));
    });
    let fill_field = Signal::derive(move || {
        let k = fill_key.get()?;
        person_state.with(|st| match st {
            PageState::Ready(p) => p.admin.iter().find(|f| f.key == k).cloned(),
            _ => None,
        })
    });
    let fills_fields = Signal::derive(move || {
        account
            .powers
            .with(|p| p.get("people").edit || p.get("pictures").edit)
    });
    let save_fill = Callback::new(move |(answer, why): (serde_json::Value, String)| {
        let (Some(id), Some(key)) = (person_open.get_untracked(), fill_key.get_untracked()) else {
            return;
        };
        fill_busy.set(true);
        posts_error.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                fill_busy.set(false);
                fill_open.set(false);
                posts_error.set(Some("D-503".into()));
                return;
            };
            let got = supa.set_admin_answer(&s, &id, &key, &answer, &why).await;
            let page = match got {
                Ok(()) => supa.person_page(&s, &id).await.ok(),
                Err(_) => None,
            };
            fill_busy.set(false);
            fill_open.set(false);
            match got {
                Ok(()) => {
                    if let Some(p) =
                        page.filter(|_| person_open.get_untracked().as_deref() == Some(id.as_str()))
                    {
                        person_state.set(PageState::Ready(Box::new(p)));
                    }
                }
                Err(code) => posts_error.set(Some(code.as_str().into())),
            }
        });
    });
    let posts_first = Signal::derive(move || {
        person_name.with(|n| crate::shared::names::first_name(n).to_string())
    });
    let person_screen = move |phone: bool| {
        let d = js_sys::Date::new_0();
        let today = (d.get_full_year() as i32, d.get_month() + 1, d.get_date());
        let notice = ViewFn::from(move || {
            let st = person_standing.get();
            view! {
                {unlock_done.get().then(|| view! {
                    <crate::screens::unlock::UnlockedNotice first=unlock_first gender=person_gender />
                })}
                {(st.may && st.active()).then(|| view! {
                <crate::screens::suspend::StandingNotice name=person_name gender=person_gender
                    until=Signal::derive(move || person_standing.get().until)
                    ending=suspend_ending on_end=end_suspension />
                })}
            }
        });
        view! {
            <crate::screens::close_account::CloseAccountSheet open=close_open name=person_name
                username=person_username other=Signal::derive(move || person_closing.get().other)
                state=close_state on_close=close_now on_reopen=reopen_now />
            <crate::screens::suspend::SuspendSheet open=suspend_open name=person_name gender=person_gender
                today=today state=suspend_state on_send=suspend_now />
            <crate::screens::unlock::UnlockSheet open=unlock_open question=unlock_question
                first=unlock_first state=unlock_state on_unlock=unlock_now />
            <GiveStarSheet open=star_give_open name=person_name busy=star_busy on_give=give_star />
            <TakeBackSheet open=star_take_open name=person_name
                count=Signal::derive(move || star_take.with(|t| t.as_ref().map_or(1, |t| t.1)))
                busy=star_busy on_take_back=take_back_star />
            <LogNoteSheet open=note_open start=note_start busy=note_busy on_save=save_note />
            <crate::screens::fill_field::FillFieldSheet open=fill_open field=fill_field name=person_name
                busy=fill_busy files=fill_files on_send=send_file on_open=open_file on_save=save_fill />
            <PostsReasonSheet open=posts_open first=posts_first busy=posts_busy
                on_save=Callback::new(move |why: String| save_posts(true, why))
                on_cancel=Callback::new(move |_| posts_on.set(posts_saved.get_untracked())) />
            {move || (!phone && notify_dialog.get()).then(|| view! {
                <SendNotification
                    to=Signal::derive(move || notify_to.with(|t| t.as_ref().map(|t| t.1.clone()).unwrap_or_default()))
                    count=Signal::stored(1u32) state=notify_state phone=false on_send=send_notify
                    dialog=notify_dialog_open
                    on_back=Callback::new(move |_| notify_dialog_open.set(false)) />
            })}
            <PersonPage state=person_state card=people_card catalogue=catalogue tab=person_tab
                done=person_done
                unlocks=unlocks points_tab=points_tab.get_value() gives_stars=gives_stars
                shows_points=shows_points
                log_tab=log_tab.get_value() shows_log=shows_log
                attendance_tab=came_tab.get_value() shows_attendance=shows_came
                posts=posts_on switches_posts=switches_posts admin_error=posts_error
                on_star=Callback::new(move |_| {
                    person_tab.set(PersonTab::Points);
                    star_give_open.set(true);
                })
                on_unlock=Callback::new(move |k: String| {
                    unlock_key.set(Some(k));
                    unlock_done.set(false);
                    unlock_open.set(true);
                })
                known=person_known photo=Signal::stored(None::<String>) phone=phone
                gives_titles=gives_titles notice=notice
                closes=Signal::derive(move || {
                    person_closing.get().may && matches!(person_state.get(), PageState::Ready(_))
                })
                on_close_account=Callback::new(move |_| {
                    use crate::screens::close_account::CloseState;
                    let c = person_closing.get_untracked();
                    // A closed account opens on what happened, with Open it again.
                    close_state.set(match c.closed_on {
                        Some(on) => CloseState::Closed { on, by: c.closed_by, reason: c.reason },
                        None => CloseState::Confirm,
                    });
                    close_open.set(true);
                })
                suspends=Signal::derive(move || { let st = person_standing.get(); st.may && !st.active() })
                on_suspend=Callback::new(move |_| {
                    let st = person_standing.get_untracked();
                    if st.may && !st.active() {
                        suspend_state.set(crate::screens::suspend::SuspendState::Idle);
                        suspend_open.set(true);
                    }
                })
                on_give_title=Callback::new(move |_| open_give.run(person_open.get_untracked()))
                on_answer_file=open_file
                on_fill=Callback::new(move |k: String| {
                    if fills_fields.get_untracked() {
                        fill_key.set(Some(k));
                        fill_open.set(true);
                        return;
                    }
                    // Who only reads the page still opens a file.
                    let file = person_state.with_untracked(|st| match st {
                        PageState::Ready(p) => p
                            .admin
                            .iter()
                            .find(|f| f.key == k)
                            .and_then(crate::screens::fill_field::file_of),
                        _ => None,
                    });
                    if let Some(f) = file {
                        open_file.run(f.id);
                    }
                })
                on_notify=open_notify notifies=notifies
                on_back=Callback::new(move |_| person_open.set(None))
                on_retry=Callback::new(move |_| {
                    if let Some(id) = person_open.get_untracked() {
                        load_person.run(id);
                    }
                }) />
        }
    };
    Section {
        notify_dialog,
        notify_screen: Callback::new(move |phone| notify_screen(phone).into_any()),
        notify_to,
        write_to,
        person_screen: Callback::new(move |phone| person_screen(phone).into_any()),
    }
}
