//! Achievements (P6.03 to P6.05): the list, one result, its editor, and the results on a
//! projector. Club shows them; what was read is kept on the device, to show offline.

use super::workshop_task_files::{SentNow, attach, opener, send, tidy};
use super::{Nav, club_home, finder};
use crate::screens::achievement::{Achievement, Acts, Look, OpensResult, PageState};
use crate::screens::achievement_form::{
    AchievementForm, AchievementFormPage, FormActs, Note, Sent,
};
use crate::screens::achievements::{Achievements, HomeState, ListActs, Present, Shots};
use crate::screens::club::ClubPage;
use crate::screens::media::Thumbs;
use crate::screens::session_files::{Going, not_sent};
use crate::screens::shell::TabId;
use crate::screens::task_words::say;
use crate::screens::video::Originals;
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;
use crate::shared::names::OpensPerson;
use crate::shared::undo::after_undo;
use leptos::portal::Portal;
use leptos::prelude::*;
use std::collections::{HashMap, HashSet};
use wameedh_core::ErrorCode;
use wameedh_core::date::Day;
use wameedh_supa::achievements::{Asked, Home, Page, Poster, Row, Shot, file_key};
use wameedh_supa::learning::Whose;
use wameedh_supa::people::Catalogue;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The result that is open, over the list.
    pub one: RwSignal<Option<String>>,
    /// Its editor is open: it takes the whole page.
    pub writing: Signal<bool>,
    /// The latest one everyone sees, and how many there are.
    pub latest: Signal<Option<Row>>,
    pub count: Signal<usize>,
    pub shots: Shots,
    /// Reads the list, and the one that is open.
    pub load: Callback<()>,
    /// The list, the result or the editor.
    pub screen: super::Screen,
}

/// Small copies, or large ones, each asked for once.
fn pictures(account: crate::session::Account, large: bool) -> Thumbs {
    let urls = RwSignal::new(HashMap::<String, String>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let want = Callback::new(move |key: String| {
        let there = urls.with_untracked(|u| u.contains_key(&key));
        if there
            || !asked
                .try_update_value(|a| a.insert(key.clone()))
                .unwrap_or(false)
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let session = account.session.get_untracked();
            let got = match crate::session::supa() {
                Some(supa) => supa
                    .achievement_picture(session.as_ref(), &key, large)
                    .await
                    .ok(),
                None => None,
            };
            match got.and_then(|b| crate::screens::public_profile::bytes_url(&b)) {
                Some(u) => urls.update(|m| {
                    m.insert(key, u);
                }),
                // Asked again the next time it shows.
                None => asked.update_value(|a| {
                    a.remove(&key);
                }),
            }
        });
    });
    Thumbs { urls, want }
}

pub fn start(
    nav: Nav,
    today: Day,
    catalogue: RwSignal<Catalogue>,
    // Opens a ticket.
    task: Callback<String>,
    // What Club shows.
    club: RwSignal<ClubPage>,
    profile_open: RwSignal<Option<String>>,
) -> Section {
    let Nav {
        account,
        offline,
        pc,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(HomeState::Loading);
    let state_at = RwSignal::new(None::<String>);
    let one = RwSignal::new(None::<String>);
    let page = RwSignal::new(PageState::Loading);
    let page_at = RwSignal::new(None::<String>);
    let look = Look::new();
    let form = AchievementForm::new();
    let sent = SentNow::new();
    let presenting = RwSignal::new(false);
    let at = RwSignal::new(0usize);
    // Deleted here, and really once the time to undo is over.
    let gone = RwSignal::new(None::<(String, String)>);
    let not_gone = RwSignal::new(None::<String>);
    let shots = Shots {
        small: pictures(account, false),
        large: pictures(account, true),
    };
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let whose = move || untrack(user).unwrap_or_else(|| "visitor".into());

    // Reading ----------------------------------------------------------------------
    let load_list = move || {
        club_home::read(
            account,
            state,
            state_at,
            "achievements",
            whose(),
            whose,
            async |supa, s| supa.achievements_home(s.as_ref()).await,
        );
    };
    let load_one = move || {
        let Some(id) = one.get_untracked() else {
            return;
        };
        let (who, asked) = (whose(), id.clone());
        leptos::task::spawn_local(async move {
            let got = match crate::session::supa() {
                Some(supa) => {
                    let session = account.session.get_untracked();
                    supa.achievement_page(session.as_ref(), &asked).await
                }
                None => Err(ErrorCode::D503),
            };
            if whose() != who || one.get_untracked().as_ref() != Some(&id) {
                return;
            }
            let failed = got.is_err();
            let key = format!("wameedh.achievement.{who}.{id}");
            let new = crate::shared::kept::shown_or_kept(got, &key);
            let ready = |l: &PageState| matches!(l, Load::Ready(_));
            // Gone meanwhile, it says so; another failure leaves what shows.
            let lost = matches!(&new, Load::Error(c) if c == "W-404");
            if ready(&new) || lost || !page.with_untracked(ready) {
                page_at.set(
                    (failed && !lost)
                        .then(|| crate::shared::kept::kept::<Page>(&key).map(|k| k.1))
                        .flatten(),
                );
                page.set(new);
            }
        });
    };
    let load = Callback::new(move |()| {
        load_list();
        load_one();
    });
    Effect::new(move |was: Option<Option<String>>| {
        let now = one.get();
        if was.as_ref() != Some(&now) {
            look.clear();
            if now.is_some() {
                page.set(PageState::Loading);
                page_at.set(None);
                load_one();
            }
        }
        now
    });
    // Somebody else's list isn't shown while theirs is read.
    Effect::new(move |was: Option<Option<String>>| {
        let now = user();
        if was.is_some_and(|w| w != now) {
            state.set(Load::Loading);
            page.set(Load::Loading);
            form.open.set(false);
            load.run(());
        }
        now
    });

    let list = Signal::derive(move || {
        let hidden = gone.get().map(|g| g.0);
        match state.get() {
            Load::Ready(mut h) => {
                h.results.retain(|r| Some(&r.id) != hidden.as_ref());
                Load::Ready(h)
            }
            other => other,
        }
    });
    let public = Signal::derive(move || {
        list.with(|s| match s {
            Load::Ready(Home { results, .. }) => {
                results.iter().filter(|r| !r.draft).cloned().collect()
            }
            _ => Vec::<Row>::new(),
        })
    });

    // Writing -----------------------------------------------------------------------
    let edits =
        move || account.signed_in() && state.with(|s| matches!(s, Load::Ready(h) if h.edits));
    finder::answer(account, form.finder, edits);
    let of = move || {
        form.open
            .get_untracked()
            .then(|| (Whose::Achievement, form.id.get_untracked()))
    };
    let attached = attach(account, form.files, of, sent);
    // Who sees it, and how big a picture can be, are asked for when it opens; what was sent
    // and isn't in it goes to the trash once it closes.
    Effect::new(move |was: Option<bool>| {
        let open = form.open.get();
        if open && was != Some(true) {
            state.with_untracked(|s| {
                if let Load::Ready(h) = s {
                    form.files.limits.set(h.limits);
                }
            });
            leptos::task::spawn_local(async move {
                let Ok((supa, s)) = account.server() else {
                    return;
                };
                if form
                    .audience
                    .subjects
                    .with_untracked(|x| x.questions.is_empty())
                    && let Ok(subs) = supa.audience_subjects(&s).await
                {
                    form.audience.subjects.set(subs);
                }
            });
        }
        if was == Some(true) && !open {
            tidy(
                account,
                (Whose::Achievement, form.id.get_untracked()),
                sent.take(),
            );
        }
        open
    });
    // Counted as the rule changes; the last answer for the rule shown wins.
    Effect::new(move |_| {
        let rule = form.audience.rule.get();
        if !form.who_open.get() || crate::screens::audience::unfinished(&rule).is_some() {
            return;
        }
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && let Ok(c) = supa.audience_count(&s, &rule).await
                && form.audience.rule.with_untracked(|r| *r == rule)
            {
                form.audience.count.set(Some(c));
            }
        });
    });
    // What was just sent shows from the file itself, before the Drive has a copy to give.
    let show_own = move |id: &str, f: &web_sys::File| {
        if f.type_().starts_with("image/")
            && let Ok(u) = web_sys::Url::create_object_url_with_blob(f)
        {
            for t in [shots.small, shots.large] {
                t.urls.update(|m| {
                    m.insert(file_key(id), u.clone());
                });
            }
        }
    };
    let send_shot = Callback::new(move |(spot, file): (_, web_sys::File)| {
        let Some(w) = of() else { return };
        let video = file.type_().starts_with("video/");
        let shot = Shot {
            kind: if video { "video" } else { "picture" }.into(),
            ..Shot::default()
        };
        let key = form.put(spot, shot, Going::Sending(0));
        leptos::task::spawn_local(async move {
            let progress = move |p| {
                form.say(key, |r| r.going = Going::Sending(p));
            };
            match send(account, w.clone(), None, &file, progress).await {
                Ok(f) => {
                    let id = f.file.unwrap_or_default();
                    show_own(&id, &file);
                    let took = form.say(key, |r| {
                        r.of.file = Some(id.clone());
                        r.going = Going::There;
                    });
                    if took && form.open.get_untracked() {
                        sent.add(id);
                    } else {
                        tidy(account, w, vec![id]);
                    }
                }
                Err(code) => {
                    form.take_out(key);
                    let words = not_sent(ui.lang.get_untracked(), &file.name(), &code);
                    form.note.set(Some(Note::Wrong(words)));
                }
            }
        });
    });
    let send_poster = Callback::new(move |file: web_sys::File| {
        let Some(w) = of() else { return };
        let (name, size) = (file.name(), file.size() as u64);
        let going = {
            let name = name.clone();
            move |p: u8| {
                form.poster_going.set(Some(Sent {
                    name: name.clone(),
                    sent: size * u64::from(p) / 100,
                    of: size,
                }));
            }
        };
        going(0);
        leptos::task::spawn_local(async move {
            let got = send(account, w.clone(), None, &file, going).await;
            form.poster_going.set(None);
            match got {
                Ok(f) => {
                    let id = f.file.unwrap_or_default();
                    if form.open.get_untracked() && form.id.get_untracked() == w.1 {
                        show_own(&id, &file);
                        sent.add(id.clone());
                        form.poster.set(Some(Poster {
                            file: id,
                            name,
                            mime: file.type_(),
                            size,
                        }));
                    } else {
                        tidy(account, w, vec![id]);
                    }
                }
                Err(code) => {
                    let words = [("code", code)];
                    let words = say(ui.lang.get_untracked(), "ach-poster-stopped", words);
                    form.note.set(Some(Note::Wrong(words)));
                }
            }
        });
    });
    let choices = Callback::new(move |()| {
        if !form.choices.with_untracked(|c| matches!(c, Load::Ready(_))) {
            form.choices.set(Load::Loading);
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.achievement_media_choices(&s).await,
                Err(code) => Err(code),
            };
            match got {
                Ok(c) => form.choices.set(Load::Ready(c)),
                Err(code) => {
                    if !form.choices.with_untracked(|c| matches!(c, Load::Ready(_))) {
                        form.choices.set(Load::Error(code.as_str().into()));
                    }
                }
            }
        });
    });
    let ask = Callback::new(move |()| {
        if form.ask_busy.get_untracked() {
            return;
        }
        form.ask_busy.set(true);
        form.ask_failed.set(None);
        let id = form.id.get_untracked();
        let event = form.event.with_untracked(|e| e.trim().to_string());
        let (what, due) = (form.ask_what.get_untracked(), form.ask_day.get_untracked());
        let name = [("name", event.clone())];
        let title = say(ui.lang.get_untracked(), "ach-ask-title", name);
        leptos::task::spawn_local(async move {
            let due = Some(due.as_str()).filter(|d| !d.is_empty());
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.ask_achievement_pictures(&s, (&id, &event), &title, what.trim(), due)
                        .await
                }
                Err(code) => Err(code),
            };
            form.ask_busy.set(false);
            match got {
                Ok(()) => {
                    form.ask_open.set(false);
                    form.asked.set(Some(Asked {
                        on: today.iso(),
                        mine: true,
                        ..Asked::default()
                    }));
                    load_one();
                }
                Err(code) => form.ask_failed.set(Some(code.as_str().into())),
            }
        });
    });
    let save = Callback::new(move |publish: bool| {
        if form.saving.with_untracked(Option::is_some) {
            return;
        }
        form.saving.set(Some(publish));
        form.note.set(None);
        let draft = untrack(|| form.written());
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_achievement(&s, &draft, publish).await,
                Err(code) => Err(code),
            };
            form.saving.set(None);
            match got {
                Ok(()) => {
                    form.keep();
                    form.there.set(true);
                    let first = publish && !form.public.get_untracked();
                    if publish {
                        form.public.set(true);
                    }
                    let note = if first { Note::Published } else { Note::Saved };
                    form.note.set(Some(note));
                    // Leaving the editor of a new one opens its page.
                    if one.get_untracked().as_ref() != Some(&draft.id) {
                        one.set(Some(draft.id));
                        load_list();
                    } else {
                        load.run(());
                    }
                }
                Err(code) => {
                    let code = code.as_str().to_string();
                    form.note
                        .set(Some(if publish && !form.public.get_untracked() {
                            Note::NotPublished(code)
                        } else {
                            Note::NotSaved(code)
                        }));
                }
            }
        });
    });
    let delete = Callback::new(move |()| {
        let id = form.id.get_untracked();
        let name = form.event.with_untracked(|e| e.trim().to_string());
        // What it shows is the result's own now: the delete takes its files too.
        sent.take();
        form.open.set(false);
        one.set(None);
        not_gone.set(None);
        gone.set(Some((id.clone(), name)));
        let still = id.clone();
        after_undo(
            move || gone.with_untracked(|g| g.as_ref().is_some_and(|g| g.0 == still)),
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.delete_achievement(&s, &id).await,
                        Err(code) => Err(code),
                    };
                    match got {
                        // Already gone is what was wanted.
                        Ok(()) | Err(ErrorCode::W404) => state.update(|s| {
                            if let Load::Ready(h) = s {
                                h.results.retain(|r| r.id != id);
                            }
                        }),
                        Err(code) => not_gone.set(Some(code.as_str().into())),
                    }
                    gone.set(None);
                    load_list();
                });
            },
        );
    });

    // Showing -----------------------------------------------------------------------
    let opens = use_context::<OpensPerson>();
    let person = Signal::derive(move || account.signed_in().then(|| opens.map(|o| o.0)).flatten());
    let present = move |from: Option<String>| {
        let n = public.with_untracked(|r| r.iter().position(|r| Some(&r.id) == from.as_ref()));
        at.set(n.unwrap_or(0));
        presenting.set(true);
    };
    let list_acts = ListActs {
        back: Callback::new(move |()| club.set(ClubPage::List)),
        open: Callback::new(move |id| one.set(Some(id))),
        present: Callback::new(move |()| present(None)),
        add: Callback::new(move |()| form.add()),
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load_list();
        }),
    };
    let originals = Originals {
        url: Callback::new(
            move |(key, then): (String, Callback<Result<String, ErrorCode>>)| {
                leptos::task::spawn_local(async move {
                    let session = account.session.get_untracked();
                    then.try_run(match crate::session::supa() {
                        Some(supa) => match key.strip_prefix("file:") {
                            Some(f) => {
                                supa.workshop_task_file(session.as_ref(), Whose::Achievement, f)
                                    .await
                            }
                            None => supa.media_original(session.as_ref(), &key).await,
                        },
                        None => Err(ErrorCode::D503),
                    });
                });
            },
        ),
    };
    let acts = Acts {
        back: Callback::new(move |()| one.set(None)),
        retry: Callback::new(move |()| {
            page.set(PageState::Loading);
            load_one();
        }),
        edit: Callback::new(move |()| {
            page.with_untracked(|p| {
                if let Load::Ready(p) = p {
                    form.edit(p);
                }
            })
        }),
        share: Callback::new(move |()| {
            if let Some(id) = one.get_untracked() {
                let copied =
                    crate::screens::public_profile::share_path(&format!("/club/achievements/{id}"));
                look.copied.set(copied);
            }
        }),
        present: Callback::new(move |()| present(one.get_untracked())),
        person,
        file: opener(account, Some(Whose::Achievement), move |m| {
            look.failed.set(m)
        }),
        task,
    };
    let note = ViewFn::from(move || {
        use crate::icons::{Icon, IconView};
        let lang = ui.lang.get();
        if let Some(code) = not_gone.get() {
            return crate::screens::ticket::failure(lang, "ach-not-deleted", Some(code))
                .map(IntoAny::into_any);
        }
        gone.get().map(|(_, name)| {
            view! {
                <p class="form-message form-message-success t-label-regular" role="status">
                    <IconView icon=Icon::Check size=18 />
                    <span>{say(lang, "ach-deleted", [("name", name)])} " "
                        <button type="button" class="link-button t-label" on:click=move |_| gone.set(None)>{crate::i18n::t(lang, "settings-undo", None)}</button>
                    </span>
                </p>
            }
            .into_any()
        })
    });
    let form_acts = FormActs {
        save,
        back: Callback::new(|()| ()),
        send: send_shot,
        send_poster,
        attach: attached,
        choices,
        ask,
        delete,
    };
    provide_context(OpensResult(Callback::new(move |id: String| {
        nav.route.set(super::Route::Tabs);
        nav.pc_section.set("club");
        nav.phone_tool.set(None);
        nav.tab.set(TabId::Club);
        profile_open.set(None);
        club.set(ClubPage::Achievements);
        one.set(Some(id));
    })));
    let what = Memo::new(move |_| {
        if form.open.get() {
            2
        } else {
            one.with(|o| u8::from(o.is_some()))
        }
    });
    let screen = move |phone: bool| {
        let note = note.clone();
        let drawn = move || {
            match what.get() {
            2 => {
                let changed = Signal::derive(move || form.changed() || form.is_sending());
                let busy = Signal::derive(move || form.saving.with(Option::is_some));
                let leaving = Leaving::page(form.open, changed, busy);
                let words = move |k: &'static str| {
                    Signal::derive(move || crate::i18n::t(ui.lang.get(), k, None))
                };
                let acts = FormActs { back: leaving.close(), ..form_acts };
                view! {
                    <AchievementFormPage form=form phone=phone shots=shots today=today catalogue=catalogue offline=offline acts=acts />
                    <LeaveQuestion leaving=leaving title=words("rce-leave") stay=words("rce-stay") />
                }
                .into_any()
            }
            1 => view! {
                <Achievement state=page look=look shots=shots originals=originals acts=acts phone=phone offline=offline loaded_at=page_at />
            }
            .into_any(),
            _ => view! {
                <Achievements state=list shots=shots acts=list_acts phone=phone offline=offline loaded_at=state_at note=note.clone() />
            }
            .into_any(),
        }
        };
        view! {
            {drawn}
            <Show when=move || presenting.get() && pc.get() != phone>
                <Portal><Present rows=public at=at shots=shots open=presenting /></Portal>
            </Show>
        }
        .into_any()
    };
    Section {
        one,
        writing: form.open.into(),
        latest: Signal::derive(move || public.with(|r| r.first().cloned())),
        count: Signal::derive(move || public.with(Vec::len)),
        shots,
        load,
        screen: Callback::new(screen),
    }
}
