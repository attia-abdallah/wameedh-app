//! Inbox (P2.14): reading the notes, the bell's count, opening one, which marks it read,
//! and the copy the device keeps to show offline.

use super::push;
use super::{Nav, Route, Screen};
use crate::screens::inbox::{Acts, InboxScreen, InboxState, Older, Opens};
use crate::screens::shell::is_web;
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::load::Load;
use leptos::prelude::*;
use std::collections::HashSet;
use wameedh_core::date::Day;
use wameedh_supa::inbox::Inbox;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// What a note's button asked to open; the addresses open it.
    pub asked: RwSignal<Option<Opens>>,
    pub close: Callback<()>,
    pub open: RwSignal<Option<String>>,
    pub pick: Callback<String>,
    pub screen: Screen,
}

pub fn start(nav: Nav, today: Day, push: push::Section) -> Section {
    let Nav {
        account,
        inbox: unread,
        offline,
        pc,
        pc_section,
        route,
        to_tabs,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(InboxState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let open = RwSignal::new(None::<String>);
    let fresh = RwSignal::new(None::<String>);
    let asked = RwSignal::new(None::<Opens>);
    let older = Older {
        going: RwSignal::new(false),
        failed: RwSignal::new(None),
    };
    // Opened here: a list read a moment before doesn't bring their dots back.
    let opened = StoredValue::new(HashSet::<String>::new());
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let here = Memo::new(move |_| match route.get() {
        Route::Inbox => true,
        Route::Tabs => pc.get() && pc_section.get() == "inbox",
        _ => false,
    });

    let load = move || {
        let Some(me) = untrack(user) else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.my_inbox(&s, None).await,
                Err(code) => Err(code),
            };
            // Another account since.
            if untrack(user).as_ref() != Some(&me) {
                return;
            }
            let failed = got.is_err();
            let key = format!("wameedh.inbox.{me}");
            let mut new = shown_or_kept(got, &key);
            if failed
                && matches!(new, Load::Error(_))
                && state.with_untracked(|s| matches!(s, Load::Ready(_)))
            {
                return;
            }
            if let Load::Ready(i) = &mut new {
                opened.with_value(|o| {
                    for n in i.notes.iter_mut().filter(|n| !n.read && o.contains(&n.id)) {
                        n.read = true;
                        i.unread = i.unread.saturating_sub(1);
                    }
                });
                unread.set(i.unread);
            }
            loaded_at.set(failed.then(|| kept::<Inbox>(&key).map(|k| k.1)).flatten());
            older.failed.set(None);
            state.set(new);
        });
    };
    // The first count of an account isn't news.
    let counted = StoredValue::new(false);
    // The bell: how many are unread, asked again now and then while the app is looked at.
    let count = move || {
        let Some(me) = untrack(user) else { return };
        // The Windows and Linux apps say it themselves, also from behind another window.
        if offline.get_untracked() || (is_web() && document().hidden()) {
            return;
        }
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(n) = supa.inbox_unread(&s).await
                && untrack(user).as_ref() == Some(&me)
                && unread.get_untracked() != n
            {
                // A title, a power or a ticket may have come with it: what it opens, too.
                let more = n.saturating_sub(unread.get_untracked());
                if counted.get_value() && more > 0 {
                    account.load_profile();
                    if !is_web()
                        && let Ok(i) = supa.my_inbox(&s, None).await
                    {
                        let lang = ui.lang.get_untracked();
                        for n in i.notes.iter().filter(|n| !n.read).take(more as usize) {
                            let on = crate::shared::push::switch_of(&n.kind)
                                .is_none_or(crate::prefs::notify);
                            if on {
                                crate::shared::push::toast(lang, n);
                            }
                        }
                    }
                }
                counted.set_value(true);
                unread.set(n);
                // Something new came while the list is open.
                if here.get_untracked() {
                    load();
                }
            }
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        let shown = here.get();
        if was.as_ref() != Some(&who) {
            state.set(InboxState::Loading);
            open.set(None);
            fresh.set(None);
            unread.set(0);
            counted.set_value(false);
            older.going.set(false);
            older.failed.set(None);
            opened.update_value(HashSet::clear);
        }
        if who.is_some() {
            if shown {
                load();
            } else {
                count();
            }
        }
        who
    });
    if let Ok(every) = set_interval_with_handle(count, std::time::Duration::from_secs(60)) {
        on_cleanup(move || every.clear());
    }
    let back = window_event_listener(leptos::ev::visibilitychange, move |_| count());
    on_cleanup(move || back.remove());

    // The browser was told of a note while the app is open.
    Effect::new(move |was: Option<u32>| {
        let n = push.came.get();
        if was.is_some_and(|w| w != n) {
            if here.get_untracked() {
                load();
            } else {
                count();
            }
        }
        n
    });

    let pick = Callback::new(move |id: String| {
        let was_unread = state.with_untracked(|s| match s {
            Load::Ready(i) => i.notes.iter().any(|n| n.id == id && !n.read),
            _ => true,
        });
        if open.with_untracked(|o| o.as_deref() == Some(id.as_str())) {
            return;
        }
        open.set(Some(id.clone()));
        fresh.set(was_unread.then(|| id.clone()));
        if !was_unread {
            return;
        }
        state.update(|s| {
            if let Load::Ready(i) = s
                && let Some(n) = i.notes.iter_mut().find(|n| n.id == id)
            {
                n.read = true;
                i.unread = i.unread.saturating_sub(1);
                unread.set(i.unread);
            }
        });
        opened.update_value(|o| {
            o.insert(id.clone());
        });
        let Some(me) = untrack(user) else { return };
        leptos::task::spawn_local(async move {
            // Not marked: the next time the list is read, it is still unread.
            let Ok((supa, s)) = account.server() else {
                return;
            };
            let got = supa.read_note(&s, &id).await;
            if untrack(user).as_ref() != Some(&me) {
                return;
            }
            match got {
                Ok(n) => unread.set(n),
                Err(_) => {
                    opened.update_value(|o| {
                        o.remove(&id);
                    });
                }
            }
        });
    });
    // On PC the first note is open from the start.
    Effect::new(move |_| {
        if !here.get() || !pc.get() || open.with(Option::is_some) {
            return;
        }
        let first = state.with(|s| match s {
            Load::Ready(i) => i.notes.first().map(|n| n.id.clone()),
            _ => None,
        });
        if let Some(id) = first {
            pick.run(id);
        }
    });
    let close = Callback::new(move |_: ()| {
        open.set(None);
        fresh.set(None);
    });
    // Out of Inbox, the next visit starts from the list.
    Effect::new(move |was: Option<bool>| {
        let now = here.get();
        if was == Some(true) && !now {
            close.run(());
        }
        now
    });
    let on_older = Callback::new(move |_: ()| {
        let last = state.with_untracked(|s| match s {
            Load::Ready(i) => i.notes.last().map(|n| n.id.clone()),
            _ => None,
        });
        let (Some(last), Some(me)) = (last, untrack(user)) else {
            return;
        };
        if older.going.get_untracked() {
            return;
        }
        older.going.set(true);
        older.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.my_inbox(&s, Some(&last)).await,
                Err(code) => Err(code),
            };
            if untrack(user).as_ref() != Some(&me) {
                return;
            }
            older.going.set(false);
            match got {
                Ok(more) => state.update(|s| {
                    // The list was read again meanwhile: these no longer follow it.
                    if let Load::Ready(i) = s
                        && i.notes.last().is_some_and(|n| n.id == last)
                    {
                        i.notes.extend(more.notes);
                        i.older = more.older;
                    }
                }),
                Err(code) => older.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let acts = Acts {
        pick,
        close,
        leave: to_tabs,
        opens: Callback::new(move |o| asked.set(Some(o))),
        older: on_older,
        retry: Callback::new(move |_| {
            state.set(InboxState::Loading);
            load();
        }),
        log_in: Callback::new(move |_| route.set(Route::LogIn)),
    };
    let screen = move |phone: bool| {
        view! {
            <InboxScreen state=state phone=phone signed_in=Signal::derive(move || account.signed_in())
                offline=offline loaded_at=loaded_at open=open fresh=fresh older=older acts=acts today=today />
        }
    };
    Section {
        asked,
        close,
        open,
        pick,
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
