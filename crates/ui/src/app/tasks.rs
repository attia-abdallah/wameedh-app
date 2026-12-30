//! Tasks and tickets (P7.01 to P7.03, P7.12): the reader's lists and the club's, the one
//! open with its conversation, the form, their files in the club's Drive, and the copy the
//! device keeps to show offline.

use super::{Nav, Route, Screen, finder};
use crate::screens::contact_form::Sent;
use crate::screens::ticket::{Acts as TicketActs, Talk, Ticket, TicketState};
use crate::screens::ticket_files::{Files, One};
use crate::screens::ticket_form::{ATime, Form, Known, TicketForm};
use crate::screens::tickets_list::{Acts, ClubState, ListsState, Look, Tickets};
use crate::screens::video::save_original;
use crate::shared::drive::send_percent;
use crate::shared::kept::{kept, shown_or_kept, time_now};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::contacts::Reader;
use wameedh_supa::tasks::{Lists, Page, Status, TaskFile};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// Opens the list.
    pub open: Callback<()>,
    /// Opens one ticket, from a note or its address.
    pub open_one: Callback<String>,
    pub open_club: Callback<()>,
    pub picked: RwSignal<Option<String>>,
    pub club: RwSignal<bool>,
    /// What a ticket is about, and the draft parts: the addresses open them.
    pub about: RwSignal<Option<(String, String)>>,
    pub part: RwSignal<Option<(String, String)>>,
    /// A new one for a time found in Who's free; leaving the form goes back there.
    pub for_a_time: Callback<ATime>,
    pub screen: Screen,
}

pub fn start(nav: Nav, today: Day) -> Section {
    let Nav {
        account,
        offline,
        route,
        to_tabs,
        ..
    } = nav;
    let state = RwSignal::new(ListsState::Loading);
    let club = RwSignal::new(ClubState::Loading);
    let one = RwSignal::new(TicketState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let talk = Talk::new();
    let form = Form::new();
    let about = RwSignal::new(None::<(String, String)>);
    let part = RwSignal::new(None::<(String, String)>);
    let clock = RwSignal::new(time_now());
    if let Ok(every) = set_interval_with_handle(
        move || clock.set(time_now()),
        std::time::Duration::from_secs(60),
    ) {
        on_cleanup(move || every.clear());
    }
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let me = Signal::derive(move || user().unwrap_or_default());
    let here = Memo::new(move |_| route.with(|r| *r == Route::Tasks));

    let load = move || {
        let Some(id) = untrack(user) else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.tasks_list(&s).await,
                Err(code) => Err(code),
            };
            // Another account since.
            if untrack(user).as_ref() != Some(&id) {
                return;
            }
            let failed = got.is_err();
            let key = format!("wameedh.tasks.{id}");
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
    let turn = StoredValue::new(0_u32);
    let load_club = move || {
        let Some(id) = untrack(user) else { return };
        let done = look.done.get_untracked();
        turn.update_value(|n| *n += 1);
        let mine = turn.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.club_tickets(&s, done).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() == Some(&id) && turn.get_value() == mine {
                club.set(got.into());
            }
        });
    };
    // The one open is read again after everything done in it.
    let reads = StoredValue::new(0_u32);
    let load_one = move || {
        let (Some(who), Some(id)) = (untrack(user), look.picked.get_untracked()) else {
            return;
        };
        reads.update_value(|n| *n += 1);
        let mine = reads.get_value();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.task_page(&s, &id).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&who)
                || reads.get_value() != mine
                || look.picked.get_untracked().as_ref() != Some(&id)
            {
                return;
            }
            let read = got.is_ok();
            // Each one read is kept: it opens again without a connection.
            let key = format!("wameedh.task.{who}.{id}");
            one.set(shown_or_kept(got, &key));
            if !read {
                return;
            }
            if let Ok((supa, s)) = account.server()
                && supa.task_seen(&s, &id).await.is_ok()
                && untrack(user).as_ref() == Some(&who)
            {
                state.update(|l| {
                    if let Load::Ready(l) = l {
                        for r in l
                            .mine
                            .iter_mut()
                            .chain(&mut l.opened)
                            .filter(|r| r.id == id)
                        {
                            r.new = 0;
                            r.unseen = false;
                        }
                    }
                });
            }
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        let shown = here.get();
        if was.as_ref().is_some_and(|w| *w != who) {
            state.set(ListsState::Loading);
            club.set(ClubState::Loading);
            one.set(TicketState::Loading);
            look.clear();
            talk.clear();
            form.end(false);
            form.known.set(Known::default());
        }
        if shown && who.is_some() {
            load();
        }
        who
    });
    Effect::new(move |was: Option<bool>| {
        let done = look.done.get();
        if look.club.get() && here.get() {
            if was != Some(done) {
                club.set(ClubState::Loading);
            }
            load_club();
        }
        done
    });
    Effect::new(move |_| {
        let id = look.picked.get();
        talk.clear();
        one.set(TicketState::Loading);
        if id.is_some() {
            // The form makes way for it, half written.
            form.open.set(false);
            load_one();
        }
    });

    // Files -----------------------------------------------------------------
    let tidy = move |ids: Vec<String>| {
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server() {
                // What stays behind goes with the next that is sent.
                let _ = supa.tidy_task_files(&s, &ids).await;
            }
        });
    };
    let sweep = move |loose: RwSignal<Vec<String>>| {
        Effect::new(move |_| {
            let ids = loose.get();
            if !ids.is_empty() {
                loose.set(Vec::new());
                tidy(ids);
            }
        });
    };
    sweep(talk.files.loose);
    sweep(form.loose);
    let send_file = Callback::new(move |(files, o, file): (Files, One, web_sys::File)| {
        leptos::task::spawn_local(async move {
            let on_way = async {
                let (supa, s) = account.server().map_err(|c| c.as_str().to_string())?;
                let say = |c: ErrorCode| c.as_str().to_string();
                let kind = match file.type_() {
                    k if k.is_empty() => "application/octet-stream".to_string(),
                    k => k,
                };
                let url = supa
                    .task_file_link(&s, &file.name(), &kind, file.size() as u64)
                    .await
                    .map_err(say)?;
                let progress = move |p| {
                    if files.has(o) {
                        o.sent.update(|s| s.going = Some(p));
                    }
                };
                let id = send_percent(&url, &file, progress).await?;
                supa.finish_task_file(&s, &id).await.map_err(say)
            };
            let got: Result<String, String> = on_way.await;
            if !files.has(o) {
                if let Ok(id) = got {
                    tidy(vec![id]);
                }
                return;
            }
            o.sent.update(|s: &mut Sent| {
                s.going = None;
                match got {
                    Ok(id) => s.id = Some(id),
                    Err(code) => s.failed = Some(code),
                }
            });
        });
    });
    let open_file = Callback::new(move |f: TaskFile| {
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.task_file(&s, &f.id).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(url) => save_original(&url),
                Err(code) => talk.act_failed.set(Some(code.as_str().into())),
            }
        });
    });

    // What is done in the ticket open -----------------------------------------
    let landed = move |id: &str, got: Result<Page, ErrorCode>| -> bool {
        // Another is open by now: only the lists change.
        let still = look.picked.get_untracked().as_deref() == Some(id);
        let ok = got.is_ok();
        if still {
            talk.busy.set(None);
            match got {
                Ok(p) => one.set(Load::Ready(p)),
                Err(code) => {
                    talk.act_failed.set(Some(code.as_str().into()));
                    // A switch or a tick goes back to what is true.
                    one.update(|_| {});
                }
            }
        }
        if ok {
            load();
            if look.club.get_untracked() {
                load_club();
            }
        }
        ok
    };
    macro_rules! act {
        ($what:expr, |$supa:ident, $s:ident, $id:ident| $call:expr) => {{
            let Some($id) = look.picked.get_untracked() else {
                return;
            };
            talk.busy.set(Some($what));
            talk.act_failed.set(None);
            leptos::task::spawn_local(async move {
                let got = match account.server() {
                    Ok(($supa, $s)) => $call.await,
                    Err(code) => Err(code),
                };
                landed(&$id, got);
            });
        }};
    }
    let does = Callback::new(move |what: &'static str| {
        act!(what, |supa, s, id| supa.task_do(&s, &id, what))
    });
    let status = Callback::new(move |to: Status| {
        act!("status", |supa, s, id| supa.task_status(&s, &id, to))
    });
    let tick = Callback::new(move |(p, i, on): (String, usize, bool)| {
        act!("tick", |supa, s, id| supa.task_tick(&s, &id, &p, i, on))
    });
    let add_people = Callback::new(move |who: Vec<Reader>| {
        talk.picker.open.set(false);
        let ids: Vec<_> = who.into_iter().map(|r| r.id).collect();
        if ids.is_empty() {
            return;
        }
        act!("people", |supa, s, id| supa.task_add_people(&s, &id, &ids))
    });
    let delete = Callback::new(move |_: ()| {
        let Some(id) = look.picked.get_untracked() else {
            return;
        };
        talk.busy.set(Some("delete"));
        talk.act_failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.delete_task(&s, &id).await,
                Err(code) => Err(code),
            };
            talk.busy.set(None);
            match got {
                Err(code) if code != ErrorCode::W404 => {
                    talk.act_failed.set(Some(code.as_str().into()))
                }
                // Already gone is what was wanted.
                _ => {
                    // Its files go to the trash with it.
                    tidy(Vec::new());
                    talk.delete_open.set(false);
                    look.picked.set(None);
                    load();
                    if look.club.get_untracked() {
                        load_club();
                    }
                }
            }
        });
    });
    let reply = move || {
        let Some(id) = look.picked.get_untracked() else {
            return;
        };
        let body = talk.body.get_untracked().trim().to_string();
        let files = talk.files.ids();
        let album = Some(talk.album.get_untracked()).filter(|a| !a.is_empty());
        talk.sending.set(true);
        talk.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.task_reply(&s, &id, &body, &files, album.as_deref())
                        .await
                }
                Err(code) => Err(code),
            };
            if look.picked.get_untracked().as_ref() != Some(&id) {
                return;
            }
            talk.sending.set(false);
            match got {
                Err(code) => talk.failed.set(Some(code.as_str().into())),
                Ok(p) => {
                    talk.body.set(String::new());
                    talk.album.set(String::new());
                    talk.files.empty(true);
                    landed(&id, Ok(p));
                }
            }
        });
    };
    // With no connection, or a file on its way, the reply waits its turn.
    Effect::new(move |_| {
        if talk.waits.get() && !offline.get() && !talk.files.going() {
            talk.waits.set(false);
            if !talk.files.failed() {
                reply();
            }
        }
    });

    // The form ----------------------------------------------------------------
    let know = move || {
        let Some(who) = untrack(user) else { return };
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            let targets = supa.ticket_targets(&s).await;
            let workshops = supa.workshops_all(Some(&s)).await.unwrap_or_default();
            // Media is a power's: without it there are no albums to point at.
            let home = supa.media_home(&s).await.ok();
            let contacts = supa.contacts_book(&s).await.unwrap_or_default();
            if untrack(user).as_ref() != Some(&who) {
                return;
            }
            form.known.update(|k| {
                if let Ok(t) = targets {
                    k.targets = t;
                }
                k.contacts = contacts
                    .entries
                    .into_iter()
                    .map(|e| (e.id, e.name))
                    .collect();
                k.workshops = workshops.into_iter().map(|w| (w.id, w.name)).collect();
                k.albums = home
                    .map(|h| h.albums.into_iter().map(|a| (a.id, a.name)).collect())
                    .unwrap_or_default();
            });
        });
    };
    Effect::new(move |_| {
        if form.open.get() {
            know();
        }
    });
    // A reply can carry an album: read once, with the first ticket opened.
    let asked = StoredValue::new(None::<String>);
    Effect::new(move |_| {
        let Some(who) = user() else { return };
        if look.picked.with(Option::is_none)
            || offline.get()
            || asked.with_value(|a| a.as_ref() == Some(&who))
        {
            return;
        }
        asked.set_value(Some(who.clone()));
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(home) = supa.media_home(&s).await
                && untrack(user).as_ref() == Some(&who)
            {
                form.known.update(|k| {
                    k.albums = home.albums.into_iter().map(|a| (a.id, a.name)).collect();
                });
            }
        });
    });
    let albums = Signal::derive(move || form.known.with(|k| k.albums.clone()));
    finder::answer(account, form.finder, || true);
    finder::answer(account, talk.picker.finder, || true);
    let save = Callback::new(move |_: ()| {
        if form.saving.get_untracked() {
            return;
        }
        form.saving.set(true);
        form.failed.set(None);
        let draft = form.written();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_task(&s, &draft).await,
                Err(code) => Err(code),
            };
            form.saving.set(false);
            match got {
                Err(code) => form.failed.set(Some(code.as_str().into())),
                Ok(id) => {
                    let was_open = form.open.get_untracked();
                    form.end(true);
                    load();
                    if look.club.get_untracked() {
                        load_club();
                    }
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
        retry: Callback::new(move |_| {
            state.set(ListsState::Loading);
            load();
        }),
        retry_club: Callback::new(move |_| {
            club.set(ClubState::Loading);
            load_club();
        }),
        add: Callback::new(move |_| form.add()),
        leave: to_tabs,
        part: Callback::new(move |p| part.set(Some(p))),
    };
    let ticket_acts = TicketActs {
        back: Callback::new(move |_| look.picked.set(None)),
        retry: Callback::new(move |_| {
            one.set(TicketState::Loading);
            load_one();
        }),
        does,
        status,
        reply: Callback::new(move |_| {
            talk.failed.set(None);
            talk.waits.set(true);
        }),
        send_file,
        open_file,
        tick,
        add_people,
        edit: Callback::new(move |p: Page| form.edit(&p)),
        delete,
        about: Callback::new(move |a| about.set(Some(a))),
    };
    let now = Signal::derive(move || (today, clock.get()));
    let screen = move |phone: bool| {
        let the_form = ViewFn::from(move || {
            let inside = move || {
                view! {
                    <TicketForm form=form phone=phone today=today me=me offline=offline on_save=save on_send_file=send_file />
                }
            };
            if phone {
                view! {
                    <crate::screens::tickets_list::FormPage on_back=Callback::new(move |_| form.open.set(false))>{inside()}</crate::screens::tickets_list::FormPage>
                }
                .into_any()
            } else {
                inside().into_any()
            }
        });
        let the_one = ViewFn::from(move || {
            view! { <Ticket state=one talk=talk acts=ticket_acts today=today phone=phone me=me offline=offline albums=albums /> }
        });
        view! {
            <Tickets state=state club=club look=look acts=acts now=now phone=phone me=me offline=offline
                loaded_at=loaded_at writing=form.open form=the_form one=the_one />
        }
    };
    // Left without being sent, a ticket for a time goes back to where the time was found.
    let came = StoredValue::new(None::<Route>);
    Effect::new(move |was: Option<bool>| {
        let open = form.open.get();
        if was == Some(true)
            && !open
            && let Some(back) = came.try_update_value(Option::take).flatten()
            && look.picked.get_untracked().is_none()
            && route.get_untracked() == Route::Tasks
        {
            route.set(back);
        }
        open
    });
    let go = move |id: Option<String>, club: bool| {
        came.set_value(None);
        form.open.set(false);
        look.club.set(club);
        if look.picked.get_untracked() != id {
            look.picked.set(id);
        }
        route.set(Route::Tasks);
    };
    Section {
        open: Callback::new(move |_| go(None, false)),
        open_one: Callback::new(move |id| go(Some(id), look.club.get_untracked())),
        open_club: Callback::new(move |_| go(None, true)),
        picked: look.picked,
        club: look.club,
        about,
        part,
        for_a_time: Callback::new(move |time| {
            let from = route.get_untracked();
            go(None, false);
            form.for_a_time(time);
            came.set_value(Some(from));
        }),
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
