//! Workshop management (P1.22) and the workshop editor (P1.11 to P1.23).

use super::finder::answer;
use super::people;
use super::{Nav, Screen};
use super::{groups, managed, team};
use crate::screens::shell::Tool;
use crate::screens::workshop_editor::{
    AudienceForm, BasicsForm, BasicsState, WeState, WorkshopEditor,
};
use crate::screens::workshop_management::{
    DeleteStep, DeletedDraft, NewState, NewWorkshopSheet, WmState, WorkshopManagement,
};
use crate::screens::workshop_options::{Change, Changed, OptionActions};
use crate::shared::drive::send_percent;
use crate::shared::undo::after_undo;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open_editor: Callback<(String, String)>,
    pub we_open: RwSignal<Option<(String, String)>>,
    pub we_part: RwSignal<Option<&'static str>>,
    /// The part the next draft opens on, in place of its first.
    pub we_first: StoredValue<Option<&'static str>>,
    /// The team is open from the Instructors part, over the editor.
    pub we_team: Memo<bool>,
    pub wm_archive: RwSignal<bool>,
    pub wm_screen: Screen,
}

/// What follows a save. Not a `Callback`: that one goes with the list whose button was
/// pressed, and the list is drawn again before the save is over.
type Done = Box<dyn FnOnce(Result<(), wameedh_core::ErrorCode>)>;

pub fn start(
    nav: Nav,
    people: people::Section,
    managed: managed::Section,
    groups: groups::Section,
    team: team::Section,
) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        phone_tool,
        ui,
        ..
    } = nav;
    let people::Section { catalogue, .. } = people;
    let we_tickets = crate::screens::part_tickets::TicketsForm::new();
    answer(account, we_tickets.finder, || true);
    let wm_state = RwSignal::new(WmState::Loading);
    let wm_archive = RwSignal::new(false);
    let wm_changed = RwSignal::new(None::<Changed>);
    let nw_open = RwSignal::new(false);
    let nw_state = RwSignal::new(NewState::Typing);
    let nw_name = RwSignal::new(String::new());
    let load_wm = move || {
        wm_state.set(WmState::Loading);
        account.read(wm_state, async move |supa, s| {
            supa.workshop_management(&s).await
        });
    };
    let we_open = RwSignal::new(None::<(String, String)>);
    let we_state = RwSignal::new(WeState::Loading);
    let we_part = RwSignal::new(None::<&'static str>);
    let we_first = StoredValue::new(None::<&'static str>);
    let basics = BasicsForm::new();
    let audience = AudienceForm::new();
    let sessions = crate::screens::sessions::SessionsForm::new();
    let seats = crate::screens::seats::SeatsForm::new();
    let form = crate::screens::form_builder::FormBuilder::new();
    let feedback = crate::screens::feedback_setup::SetupForm::new();
    let feedback_form = crate::screens::form_builder::FormBuilder::for_feedback();
    super::form_pictures::start(nav, form, feedback_form, we_open);
    super::session_files::start(nav, sessions, we_open);
    let publish = crate::screens::publish::PublishForm::new();
    let deleted_draft = RwSignal::new(None::<DeletedDraft>);
    // Who can fill the missing parts and who was asked; a failure just shows no tickets.
    // The draft its tickets are sent from in Workshop management, without opening it.
    let tickets_of = RwSignal::new(None::<String>);
    let tickets_for = move |id: &str| {
        we_open
            .with_untracked(|o| o.as_ref().map(|o| o.0.clone()))
            .or_else(|| tickets_of.get_untracked())
            .as_deref()
            == Some(id)
    };
    let load_part_tickets = move |id: String| {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            let got = supa.workshop_tickets(&s, &id).await;
            if !tickets_for(&id) {
                return;
            }
            match got {
                Ok(list) => we_tickets.parts.set(list),
                Err(code) if we_tickets.open.get_untracked() => {
                    we_tickets.failed.set(Some(code.as_str().into()))
                }
                Err(_) => {}
            }
        });
    };
    let send_tickets = Callback::new(move |list: crate::screens::part_tickets::Tickets| {
        let Some(id) = we_open
            .get_untracked()
            .map(|o| o.0)
            .or_else(|| tickets_of.get_untracked())
        else {
            return;
        };
        we_tickets.busy.set(true);
        we_tickets.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.send_workshop_tickets(&s, &id, &list).await,
                Err(code) => Err(code),
            };
            we_tickets.busy.set(false);
            if !tickets_for(&id) {
                return;
            }
            match got {
                Ok(list) => {
                    we_tickets.parts.set(list);
                    we_tickets.sent();
                }
                Err(code) => we_tickets.failed.set(Some(code.as_str().into())),
            }
        });
    });
    // Read again whenever the draft is: a part just filled closes its ticket.
    Effect::new(move |_| {
        if let WeState::Ready(e) = we_state.get()
            && e.can_edit
        {
            load_part_tickets(e.id.clone());
        }
    });
    let load_we = move |id: String| {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                we_state.set(WeState::Error("D-503".into()));
                return;
            };
            let got = supa.workshop_editor(&s, &id).await;
            if we_open.with_untracked(|o| o.as_ref().map(|o| o.0.as_str()) == Some(id.as_str())) {
                match got {
                    Ok(e) => {
                        basics.fill(&e);
                        audience.fill(&e);
                        sessions.fill(&e);
                        sessions.editing.set(None);
                        seats.fill(&e);
                        form.fill(&e);
                        feedback.fill(&e.feedback);
                        feedback_form.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                    Err(code) => we_state.set(WeState::Error(code.as_str().into())),
                }
            }
            // P1.14: what conditions can be about (profile questions, titles).
            if let Ok(subs) = supa.audience_subjects(&s).await {
                audience.subjects.set(subs);
            }
            // P1.15: the rooms already used.
            if let Ok(rooms) = supa.known_rooms(&s).await {
                sessions.rooms.set(rooms);
            }
        });
    };
    // P1.14 "161 people can see it, 118 can apply": counted again as the rule changes,
    // once every condition has its answer; the last answer to arrive for the rule shown wins.
    Effect::new(move |_| {
        let rule = audience.rule.get();
        if we_part.get() != Some("audience")
            || crate::screens::audience::unfinished(&rule).is_some()
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(c) = supa.audience_count(&s, &rule).await
                && audience.rule.with_untracked(|r| *r == rule)
            {
                audience.count.set(Some(c));
            }
        });
    });
    // P1.15: the whole list is saved each time (the default room, the sessions in order);
    // the draft reloads so the parts list follows.
    let save_sessions_list = move |list: Vec<wameedh_supa::workshops::WorkshopSession>,
                                   done: Done| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let room = sessions.default_room.get_untracked().trim().to_string();
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                done(Err(wameedh_core::ErrorCode::D503));
                return;
            };
            let got = supa.save_workshop_sessions(&s, &id, &room, &list).await;
            if got.is_ok()
                && let Ok(e) = supa.workshop_editor(&s, &id).await
            {
                basics.fill(&e);
                sessions.fill(&e);
                we_state.set(WeState::Ready(Box::new(e)));
                if let Ok(rooms) = supa.known_rooms(&s).await {
                    sessions.rooms.set(rooms);
                }
            }
            done(got);
        });
    };
    let save_sessions = Callback::new(move |_| {
        use crate::screens::sessions::ListState;
        if sessions.state.get_untracked() == ListState::Saving {
            return;
        }
        sessions.state.set(ListState::Saving);
        save_sessions_list(
            sessions.bare(),
            Box::new(move |got: Result<(), wameedh_core::ErrorCode>| {
                sessions.state.set(match got {
                    Ok(()) => ListState::Idle,
                    Err(code) => ListState::Failed(code),
                })
            }),
        );
    });
    // The session editor: who has the room then, if anyone, before saving; saved, it goes
    // back to the list.
    let save_session = Callback::new(move |_| {
        use crate::screens::sessions::EditState;
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        sessions.edit_state.set(EditState::Saving);
        let edited = sessions.edited();
        // Asked for the session content alone: only that is saved.
        let whole =
            we_state.with_untracked(|s| matches!(s, WeState::Ready(e) if e.may_edit("sessions")));
        if !whole {
            leptos::task::spawn_local(async move {
                let got = async {
                    let (supa, s) = account.server()?;
                    supa.save_session_content(&s, &id, &edited.id, &edited.body, &edited.files)
                        .await?;
                    supa.workshop_editor(&s, &id).await
                };
                match got.await {
                    Ok(e) => {
                        sessions.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                        sessions.edit_state.set(EditState::Idle);
                        sessions.editing.set(None);
                    }
                    Err(code) => sessions.edit_state.set(EditState::Failed(code)),
                }
            });
            return;
        }
        let room = sessions.effective_room();
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                sessions
                    .edit_state
                    .set(EditState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            if let (false, Some(day), Some(a), Some(b)) = (
                room.is_empty(),
                edited.day.as_deref(),
                edited.starts.as_deref(),
                edited.ends.as_deref(),
            ) {
                match supa.room_taken(&s, &id, None, &room, day, a, b).await {
                    Ok(Some(clash)) => {
                        sessions
                            .edit_state
                            .set(EditState::Taken(room, day.to_string(), clash));
                        return;
                    }
                    Ok(None) => {}
                    Err(code) => {
                        sessions.edit_state.set(EditState::Failed(code));
                        return;
                    }
                }
            }
            save_sessions_list(
                sessions.with_edited(),
                Box::new(move |got: Result<(), wameedh_core::ErrorCode>| match got {
                    Ok(()) => {
                        sessions.edit_state.set(EditState::Idle);
                        sessions.editing.set(None);
                    }
                    Err(code) => sessions.edit_state.set(EditState::Failed(code)),
                }),
            );
        });
    });
    let delete_session = Callback::new(move |_| {
        use crate::screens::sessions::ListState;
        let Some(i) = sessions.deleting.get_untracked() else {
            return;
        };
        let mut list = sessions.bare();
        if i < list.len() {
            list.remove(i);
        }
        sessions.state.set(ListState::Saving);
        save_sessions_list(
            list,
            Box::new(move |got: Result<(), wameedh_core::ErrorCode>| {
                sessions.deleting.set(None);
                match got {
                    Ok(()) => {
                        sessions.state.set(ListState::Idle);
                        sessions.editing.set(None);
                    }
                    Err(code) => sessions.state.set(ListState::Failed(code)),
                }
            }),
        );
    });
    // P1.17: the groups are saved whole; the draft reloads so the list and parts follow.
    let save_groups_list = move |list: Vec<wameedh_supa::workshops::WorkshopGroup>, done: Done| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                done(Err(wameedh_core::ErrorCode::D503));
                return;
            };
            let got = supa.save_workshop_groups(&s, &id, &list).await;
            if got.is_ok()
                && let Ok(e) = supa.workshop_editor(&s, &id).await
            {
                basics.fill(&e);
                sessions.fill(&e);
                we_state.set(WeState::Ready(Box::new(e)));
                if let Ok(rooms) = supa.known_rooms(&s).await {
                    sessions.rooms.set(rooms);
                }
            }
            done(got);
        });
    };
    // A group (or one of its sessions): its rooms are checked against this workshop's other
    // groups, then against everything else, before it is saved. Saved from a group's
    // session, the group editor stays open on it.
    let save_group = Callback::new(move |_| {
        use crate::screens::sessions::EditState;
        let Some((id, name)) = we_open.get_untracked() else {
            return;
        };
        let lang = ui.lang.get_untracked();
        let list = sessions.groups_with_edited(lang);
        if let Some((room, day, clash)) = sessions.group_clash(&list, &name) {
            sessions.g_state.set(EditState::Taken(room, day, clash));
            return;
        }
        sessions.g_state.set(EditState::Saving);
        let g = sessions.edited_group();
        let at = sessions
            .group
            .get_untracked()
            .flatten()
            .unwrap_or(list.len() - 1);
        let slots: Vec<_> = sessions
            .sessions
            .get_untracked()
            .iter()
            .map(|s| sessions.slot(&g, s))
            .collect();
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                sessions
                    .g_state
                    .set(EditState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            let gid = (!g.id.is_empty()).then_some(g.id.as_str());
            for slot in &slots {
                let (Some(room), Some(day), Some(a), Some(b)) = (
                    slot.room.as_deref(),
                    slot.day.as_deref(),
                    slot.starts.as_deref(),
                    slot.ends.as_deref(),
                ) else {
                    continue;
                };
                match supa.room_taken(&s, &id, gid, room, day, a, b).await {
                    Ok(Some(clash)) => {
                        sessions
                            .g_state
                            .set(EditState::Taken(room.into(), day.into(), clash));
                        return;
                    }
                    Ok(None) => {}
                    Err(code) => {
                        sessions.g_state.set(EditState::Failed(code));
                        return;
                    }
                }
            }
            save_groups_list(
                list,
                Box::new(move |got: Result<(), wameedh_core::ErrorCode>| match got {
                    Ok(()) => {
                        sessions.g_state.set(EditState::Idle);
                        if sessions.g_session.get_untracked().is_some() {
                            sessions.g_session.set(None);
                            sessions.group.set(Some(Some(at)));
                        } else {
                            sessions.group.set(None);
                        }
                    }
                    Err(code) => sessions.g_state.set(EditState::Failed(code)),
                }),
            );
        });
    });
    let delete_group = Callback::new(move |_| {
        use crate::screens::sessions::EditState;
        let Some(i) = sessions.group.get_untracked().flatten() else {
            return;
        };
        let mut list = sessions.groups.get_untracked();
        if i < list.len() {
            list.remove(i);
        }
        sessions.g_state.set(EditState::Saving);
        save_groups_list(
            list,
            Box::new(move |got: Result<(), wameedh_core::ErrorCode>| {
                sessions.g_deleting.set(false);
                match got {
                    Ok(()) => {
                        sessions.g_state.set(EditState::Idle);
                        sessions.group.set(None);
                    }
                    Err(code) => sessions.g_state.set(EditState::Failed(code)),
                }
            }),
        );
    });
    // P1.18: saved, the draft reloads so the part's line follows.
    let save_seats = Callback::new(move |_| {
        use crate::screens::seats::SeatsState;
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let Some(n) = seats.seat_count() else {
            seats.state.set(SeatsState::NoSeats);
            return;
        };
        seats.state.set(SeatsState::Saving);
        let public = seats.public.get_untracked();
        let closes = seats.closes.get_untracked();
        let at = seats.closes_at();
        let hours = seats.hour_count();
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                seats
                    .state
                    .set(SeatsState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa
                .save_workshop_seats(&s, &id, n, public, &closes, at.as_deref(), hours)
                .await
            {
                Ok(()) => {
                    if let Ok(e) = supa.workshop_editor(&s, &id).await {
                        seats.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                    seats.state.set(SeatsState::Idle);
                }
                Err(code) => seats.state.set(SeatsState::Failed(code)),
            }
        });
    });
    // P1.19: every change saves the whole form; a change during a save saves again once
    // it's back. New questions take the ids given back, and the draft's line follows.
    // P1.23: publishes the draft as it is; the editor reloads behind the published page.
    let publish_workshop = Callback::new(move |_| {
        use crate::screens::publish::PublishState;
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        if publish.state.get_untracked() == PublishState::Publishing {
            return;
        }
        publish.state.set(PublishState::Publishing);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                publish
                    .state
                    .set(PublishState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.publish_workshop(&s, &id).await {
                Ok(p) => {
                    publish.open.set(false);
                    we_state.update(|w| {
                        if let WeState::Ready(e) = w {
                            e.published = true;
                        }
                    });
                    publish.state.set(PublishState::Published(p));
                }
                Err(code) => publish.state.set(PublishState::Failed(code)),
            }
        });
    });
    let save_form = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        if form.saving.get_untracked() {
            form.again.set(true);
            return;
        }
        form.saving.set(true);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                form.failed.set(Some(wameedh_core::ErrorCode::D503));
                form.saving.set(false);
                return;
            };
            loop {
                form.again.set(false);
                let none = form.no_questions.get_untracked();
                let qs = form.questions.get_untracked();
                match supa.save_workshop_form(&s, &id, none, &qs).await {
                    Ok(ids) => {
                        form.failed.set(None);
                        if !form.again.get_untracked() {
                            form.questions.update(|q| {
                                for (x, id) in q.iter_mut().zip(ids) {
                                    x.id = id;
                                }
                            });
                        }
                        we_state.update(|w| {
                            if let WeState::Ready(e) = w {
                                e.no_questions = none;
                                e.questions = qs.clone();
                                e.filled.insert("form".into(), none || !qs.is_empty());
                            }
                        });
                    }
                    Err(code) => form.failed.set(Some(code)),
                }
                if !form.again.get_untracked() {
                    break;
                }
            }
            form.saving.set(false);
        });
    });
    // P4.11: on, and whom; the last choice made while one was on its way goes after it.
    let update_feedback = move |f: &dyn Fn(&mut wameedh_supa::feedback::Setup)| {
        we_state.update(|w| {
            if let WeState::Ready(e) = w {
                f(&mut e.feedback);
            }
        });
    };
    let is_open = move |id: &str| we_open.with_untracked(|o| o.as_ref().is_some_and(|o| o.0 == id));
    let save_feedback = Callback::new(move |()| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        if feedback.saving.get_untracked() {
            feedback.again.set(true);
            return;
        }
        feedback.saving.set(true);
        leptos::task::spawn_local(async move {
            loop {
                feedback.again.set(false);
                let now = untrack(|| feedback.now());
                let people = now
                    .1
                    .as_ref()
                    .map(|p| p.iter().cloned().collect::<Vec<_>>());
                let got = match account.server() {
                    Ok((supa, s)) => supa.save_feedback(&s, &id, now.0, people.as_deref()).await,
                    Err(code) => Err(code),
                };
                if !is_open(&id) {
                    break;
                }
                match got {
                    Ok(()) => {
                        feedback.failed.set(None);
                        feedback.kept.set(now.clone());
                        update_feedback(&|f| {
                            f.on = now.0;
                            f.everyone = people.is_none();
                            if let Some(p) = &people {
                                f.people = p.clone();
                            }
                        });
                    }
                    Err(code) => feedback.failed.set(Some(code)),
                }
                if !feedback.again.get_untracked() {
                    break;
                }
            }
            feedback.saving.set(false);
        });
    });
    let save_feedback_form = Callback::new(move |()| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let form = feedback_form;
        if form.saving.get_untracked() {
            form.again.set(true);
            return;
        }
        form.saving.set(true);
        leptos::task::spawn_local(async move {
            loop {
                form.again.set(false);
                let qs = form.questions.get_untracked();
                let got = match account.server() {
                    Ok((supa, s)) => supa.save_feedback_questions(&s, &id, &qs).await,
                    Err(code) => Err(code),
                };
                if !is_open(&id) {
                    break;
                }
                match got {
                    Ok(ids) => {
                        form.failed.set(None);
                        if !form.again.get_untracked() {
                            form.questions.update(|q| {
                                for (x, id) in q.iter_mut().zip(ids) {
                                    x.id = id;
                                }
                            });
                        }
                        update_feedback(&|f| f.questions = qs.clone());
                    }
                    Err(code) => form.failed.set(Some(code)),
                }
                if !form.again.get_untracked() {
                    break;
                }
            }
            form.saving.set(false);
        });
    });
    // Who there is to choose from, read once the part asks for it.
    let read_people = move |id: String| {
        feedback.people.set(crate::shared::load::Load::Loading);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.feedback_candidates(&s, &id).await,
                Err(code) => Err(code),
            };
            if is_open(&id) {
                feedback.people.set(got.into());
            }
        });
    };
    let choosing = Memo::new(move |_| {
        let part = we_part.get() == Some("feedback");
        let chosen = feedback.on.get() && feedback.who.with(|w| w == "chosen");
        we_open
            .with(|o| o.as_ref().map(|o| o.0.clone()))
            .filter(|_| part && chosen)
    });
    Effect::new(move |_| {
        if let Some(id) = choosing.get() {
            read_people(id);
        }
    });
    let feedback_acts = crate::screens::feedback_setup::SetupActs {
        on_save: save_feedback,
        on_save_questions: save_feedback_form,
        on_people: Callback::new(move |()| {
            if let Some((id, _)) = we_open.get_untracked() {
                read_people(id);
            }
        }),
    };
    let save_audience = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        let rule = audience.rule.get_untracked();
        if audience.saving.get_untracked() || crate::screens::audience::unfinished(&rule).is_some()
        {
            return;
        }
        audience.saving.set(true);
        audience.failed.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                audience.saving.set(false);
                audience.failed.set(Some("D-503".into()));
                return;
            };
            match supa.save_workshop_audience(&s, &id, &rule).await {
                Ok(()) => {
                    // The list's Audience line and check follow; the rule stays as typed.
                    if let Ok(e) = supa.workshop_editor(&s, &id).await {
                        basics.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                }
                Err(code) => audience.failed.set(Some(code.as_str().into())),
            }
            audience.saving.set(false);
        });
    });
    let open_editor = move |id: String, name: String| {
        we_state.set(WeState::Loading);
        team.open_for.run(None);
        wm_changed.set(None);
        we_tickets.parts.set(Vec::new());
        we_tickets.open.set(false);
        we_tickets.draft.set(None);
        tickets_of.set(None);
        publish.open.set(false);
        publish
            .state
            .set(crate::screens::publish::PublishState::Ready);
        let first = we_first.try_update_value(Option::take).flatten();
        we_part.set(first.or(pc.get_untracked().then_some("basics")));
        we_open.set(Some((id.clone(), name)));
        load_we(id);
    };
    // P1.13 Artwork: the picture goes to the club's Drive and is the workshop's as soon as it
    // is there; removed, it is taken away once Undo is over.
    let artwork = crate::screens::artwork::ArtworkForm::new();
    let reload_we = move |id: String| async move {
        if let Ok((supa, s)) = account.server()
            && let Ok(e) = supa.workshop_editor(&s, &id).await
            && we_open.with_untracked(|o| o.as_ref().is_some_and(|o| o.0 == id))
        {
            we_state.set(WeState::Ready(Box::new(e)));
        }
    };
    let send_picture = Callback::new(move |id: String| {
        use crate::controls::UploadState;
        use crate::screens::artwork::refused;
        let Some(file) = artwork.file.get_value() else {
            return;
        };
        let of = id.clone();
        let say = move |st: UploadState| {
            artwork.sending.update(|s| {
                if let Some(s) = s.as_mut().filter(|s| s.workshop == of) {
                    s.state = st;
                }
            });
        };
        say(UploadState::Uploading(0));
        // A new one takes its place, so there is nothing left to remove.
        artwork.removed.update(|l| l.retain(|(w, _)| *w != id));
        leptos::task::spawn_local(async move {
            let got: Result<(), String> = async {
                let Ok((supa, s)) = account.server() else {
                    return Err("D-503".to_string());
                };
                let code = |c: wameedh_core::ErrorCode| c.as_str().to_string();
                let url = supa
                    .workshop_picture_link(&s, &id, &file.type_(), file.size() as u64)
                    .await
                    .map_err(code)?;
                let progress = say.clone();
                let sent =
                    send_percent(&url, &file, move |p| progress(UploadState::Uploading(p))).await?;
                supa.finish_workshop_picture(&s, &sent).await.map_err(code)
            }
            .await;
            match got {
                Ok(()) => {
                    reload_we(id.clone()).await;
                    artwork.file.set_value(None);
                    artwork.sending.update(|s| {
                        if s.as_ref().is_some_and(|s| s.workshop == id) {
                            *s = None;
                        }
                    });
                }
                Err(code) => say(refused(ui.lang.get_untracked(), &code)),
            }
        });
    });
    let undo_picture = Callback::new(move |id: String| {
        artwork.removed.update(|l| l.retain(|(w, _)| *w != id));
    });
    let picture_turn = StoredValue::new(0u32);
    let remove_picture = Callback::new(move |id: String| {
        picture_turn.update_value(|n| *n += 1);
        let mine = (id.clone(), picture_turn.get_value());
        artwork.removed.update(|l| l.push(mine.clone()));
        let waits = mine.clone();
        after_undo(
            move || artwork.removed.with_untracked(|l| l.contains(&waits)),
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.remove_workshop_picture(&s, &id).await,
                        Err(code) => Err(code),
                    };
                    match got {
                        Ok(()) => reload_we(id.clone()).await,
                        Err(code) => artwork
                            .failed
                            .set(Some((id.clone(), code.as_str().to_string()))),
                    }
                    artwork.removed.update(|l| l.retain(|x| *x != mine));
                });
            },
        );
    });
    let save_basics = Callback::new(move |_| {
        let Some((id, _)) = we_open.get_untracked() else {
            return;
        };
        basics.state.set(BasicsState::Saving);
        let (n, su, de) = (
            basics.name.get_untracked().trim().to_string(),
            basics.summary.get_untracked().trim().to_string(),
            basics.description.get_untracked().trim().to_string(),
        );
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                basics
                    .state
                    .set(BasicsState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.save_workshop_basics(&s, &id, &n, &su, &de).await {
                Ok(()) => {
                    // The draft reloads (its parts and their checks), then says Saved.
                    if let Ok(e) = supa.workshop_editor(&s, &id).await {
                        basics.fill(&e);
                        we_state.set(WeState::Ready(Box::new(e)));
                    }
                    basics.state.set(BasicsState::Saved);
                }
                Err(wameedh_core::ErrorCode::D409) => basics.state.set(BasicsState::Taken),
                Err(code) => basics.state.set(BasicsState::Failed(code)),
            }
        });
    });
    // Basics changed while offline save by themselves once the connection is back (140:11800).
    Effect::new(move |was: Option<bool>| {
        let now = offline.get();
        if was == Some(true)
            && !now
            && we_open.get_untracked().is_some()
            && basics.changed()
            && !basics.name.with_untracked(|n| n.trim().is_empty())
            && basics.summary_len() <= crate::screens::workshop_editor::SUMMARY_MAX
        {
            save_basics.run(());
        }
        now
    });
    // Archive, Bring back, Show in Past, or Undo of one: said at the top, of the list or of
    // the workshop's own page, once it's read again.
    let change_workshop = Callback::new(move |(id, name, change): (String, String, Change)| {
        wm_changed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    let got = match change {
                        Change::Archive(x) => supa.archive_workshop(&s, &id, x).await,
                        Change::Past(x) => supa.show_in_past(&s, &id, x).await,
                    };
                    if got.is_ok() {
                        we_state.update(|st| {
                            if let WeState::Ready(e) = st
                                && e.id == id
                            {
                                match change {
                                    Change::Archive(x) => e.archived = x,
                                    Change::Past(x) => e.hidden_from_past = !x,
                                }
                            }
                        });
                        if let Ok(m) = supa.workshop_management(&s).await {
                            wm_state.set(WmState::Ready(m));
                        }
                    }
                    got
                }
                Err(code) => Err(code),
            };
            wm_changed.set(Some(Changed {
                id,
                name,
                change,
                failed: got.err(),
            }));
        });
    });
    // Deleted: back to the list without it, with Undo for 6 seconds; then the database
    // deletes it.
    let delete_for_good = move |d: DeletedDraft| {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_workshop(&s, &d.id).await,
                Err(code) => Err(code),
            };
            if let Err(code) = got {
                deleted_draft.set(Some(DeletedDraft {
                    step: DeleteStep::Failed(code),
                    ..d
                }));
            }
        });
    };
    let delete_workshop = Callback::new(move |(id, name): (String, String)| {
        wm_changed.set(None);
        // One more before the last one's Undo is over: that one goes now.
        if let Some(before) = deleted_draft.get_untracked()
            && before.step == DeleteStep::Undo
        {
            delete_for_good(before);
        }
        let d = DeletedDraft {
            id,
            name,
            step: DeleteStep::Undo,
        };
        deleted_draft.set(Some(d.clone()));
        // From its own page, back to the list; there it only leaves the list.
        if we_open.with_untracked(Option::is_some) {
            we_open.set(None);
            load_wm();
        }
        let waits = d.clone();
        after_undo(
            move || deleted_draft.get_untracked().as_ref() == Some(&waits),
            move || {
                deleted_draft.set(Some(DeletedDraft {
                    step: DeleteStep::Gone,
                    ..d.clone()
                }));
                delete_for_good(d);
            },
        );
    });
    let open_new_workshop = Callback::new(move |_| {
        nw_name.set(String::new());
        nw_state.set(NewState::Typing);
        nw_open.set(true);
    });
    // Created: the dialog closes and the draft opens in the editor (P1.12).
    let create_workshop = Callback::new(move |name: String| {
        nw_state.set(NewState::Creating);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                nw_state.set(NewState::Failed(wameedh_core::ErrorCode::D503));
                return;
            };
            match supa.create_workshop(&s, &name).await {
                Ok(id) => {
                    nw_open.set(false);
                    nw_state.set(NewState::Typing);
                    open_editor(id, name.clone());
                }
                Err(wameedh_core::ErrorCode::D409) => nw_state.set(NewState::Taken),
                Err(code) => nw_state.set(NewState::Failed(code)),
            }
        });
    });
    let actions = OptionActions {
        on_send: Callback::new(move |(id, name): (String, String)| {
            tickets_of.set(Some(id.clone()));
            we_tickets.open_draft(name);
            load_part_tickets(id);
        }),
        on_change: change_workshop,
        on_delete: delete_workshop,
    };
    let wm_screen = move |phone: bool| {
        view! {
            <Show when=move || we_open.with(Option::is_none)
                fallback=move || view! {
                    <WorkshopEditor state=we_state phone=phone part=we_part basics=basics
                        name=Signal::derive(move || we_open.get().map(|o| o.1).unwrap_or_default())
                        on_save_basics=save_basics offline=offline
                        audience=audience on_save_audience=save_audience catalogue=catalogue
                        sessions=sessions on_save_sessions=save_sessions on_save_session=save_session
                        on_delete_session=delete_session on_save_group=save_group on_delete_group=delete_group
                        artwork=artwork on_send_picture=send_picture on_remove_picture=remove_picture on_undo_picture=undo_picture
                        seats=seats on_save_seats=save_seats form=form on_save_form=save_form
                        feedback=feedback feedback_form=feedback_form feedback_acts=feedback_acts publish=publish on_publish=publish_workshop
                        tickets=we_tickets on_send_tickets=send_tickets actions=actions changed=wm_changed
                        on_retry=Callback::new(move |_| if let Some((id, _)) = we_open.get_untracked() {
                            we_state.set(WeState::Loading);
                            load_we(id);
                        })
                        on_back=Callback::new(move |_| { wm_changed.set(None); we_open.set(None); load_wm(); }) />
                }>
                <WorkshopManagement state=wm_state phone=phone on_new=open_new_workshop
                    on_ticket=Callback::new(move |k: wameedh_supa::workshops::MyTicket| {
                        open_editor(k.workshop, k.name);
                        if let Some(p) = crate::screens::workshop_editor::opening(&k.part) {
                            we_part.set(Some(p));
                        }
                    })
                    actions=actions
                    archive_open=wm_archive changed=wm_changed
                    deleted=deleted_draft on_undo=Callback::new(move |_| deleted_draft.set(None))
                    on_open=Callback::new(move |id: String| {
                        let draft = wm_state.with_untracked(|s| matches!(s, WmState::Ready(m) if m.drafts.iter().any(|d| d.id == id)));
                        let name = match wm_state.get_untracked() {
                            WmState::Ready(m) => m
                                .drafts
                                .into_iter()
                                .map(|d| (d.id, d.name))
                                .chain(m.published.into_iter().chain(m.archive).map(|w| (w.id, w.name)))
                                .find(|d| d.0 == id)
                                .map(|d| d.1),
                            _ => None,
                        };
                        // Published, there is more to manage than its parts (P2.01).
                        if draft {
                            open_editor(id, name.unwrap_or_default());
                        } else {
                            managed.open_for.run(Some((id, name.unwrap_or_default())));
                        }
                    })
                    on_retry=Callback::new(move |_| load_wm())
                    on_back=Callback::new(move |_| phone_tool.set(None)) />
                <crate::screens::part_tickets::TicketsSheet form=we_tickets on_send=send_tickets />
            </Show>
            <NewWorkshopSheet open=nw_open state=nw_state name=nw_name on_create=create_workshop />
        }
    };
    // "Edit the workshop", on a published one's page.
    Effect::new(move |_| {
        if let Some((id, name)) = managed.edit.get() {
            managed.edit.set(None);
            open_editor(id, name);
        }
    });
    // "Add a group" (P2.05): its groups are made in the editor, then its page shows them.
    Effect::new(move |_| {
        if let Some(id) = groups.edit.get() {
            groups.edit.set(None);
            open_editor(id, String::new());
        }
    });
    Effect::new(move |was: Option<bool>| {
        let open = we_open.with(Option::is_some);
        if was == Some(true) && !open {
            groups.reload.run(());
        }
        open
    });
    // Instructors (P1.12) are the workshop's team, a page of its own (P2.13): it opens over the
    // editor, which keeps the part it showed. Back, the part may be filled, so it's read again.
    Effect::new(move |last: Option<Option<&'static str>>| {
        let part = we_part.get();
        if part != Some("instructors") {
            return part;
        }
        let last = pc
            .get_untracked()
            .then(|| last.flatten().unwrap_or("basics"));
        we_part.set(last);
        team.open_for
            .run(we_open.with_untracked(|o| o.as_ref().map(|o| o.0.clone())));
        last
    });
    let we_team = Memo::new(move |_| {
        we_open.with(|w| {
            w.as_ref()
                .is_some_and(|w| team.open.with(|t| t.as_ref() == Some(&w.0)))
        })
    });
    Effect::new(move |was: Option<bool>| {
        let now = we_team.get();
        if was == Some(true)
            && !now
            && let Some((id, _)) = we_open.get_untracked()
        {
            leptos::task::spawn_local(reload_we(id));
        }
        now
    });
    // Opening Workshop management, from the sidebar or the Manage tab, loads it.
    Effect::new(move |_| {
        if pc_section.get() == "workshop-management"
            || phone_tool.get() == Some(Tool::WorkshopManagement)
        {
            load_wm();
        }
    });
    Section {
        open_editor: Callback::new(move |(id, name)| open_editor(id, name)),
        we_open,
        we_part,
        we_first,
        we_team,
        wm_archive,
        wm_screen: Callback::new(move |phone| wm_screen(phone).into_any()),
    }
}
