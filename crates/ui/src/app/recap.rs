//! The reader's own year recaps (P8.05), from Me and Inbox: which years they have, one opened,
//! its pictures, and the last screen kept as a picture.

use std::collections::{HashMap, HashSet};

use super::{Nav, Route, Screen, my_pictures};
use crate::screens::media::Thumbs;
use crate::screens::public_profile::bytes_url;
use crate::screens::recap::{RecapPage, RecapState, me_row};
use crate::screens::recap_story::{StoryActs, StoryPictures};
use crate::screens::recap_trace::{Card, picture};
use crate::screens::recap_words::{say, your_year};
use crate::screens::shell::TabId;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_supa::recap::Had;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// "Your year, 2026–2027" and "Ready since Mon 28 Jun", the first row of Me; none before one
    /// is sent.
    pub line: Signal<Option<(String, String)>>,
    /// The latest one.
    pub open: Callback<()>,
    pub open_year: Callback<i32>,
    pub year: Signal<i32>,
    pub screen: Screen,
}

/// How a picture of a story is asked for.
#[derive(Clone, Copy, PartialEq)]
enum Copy {
    Small,
    Large,
    Back,
}

/// Pictures asked for once each, by their id.
fn copies(nav: Nav, which: Copy) -> Thumbs {
    let account = nav.account;
    let urls = RwSignal::new(HashMap::<String, String>::new());
    let asked = StoredValue::new(HashSet::<String>::new());
    let want = Callback::new(move |id: String| {
        if !asked
            .try_update_value(|a| a.insert(id.clone()))
            .unwrap_or(false)
        {
            return;
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => match which {
                    Copy::Small => supa.media_thumb(&s, &id).await,
                    Copy::Large => supa.media_large(&s, &id).await,
                    Copy::Back => supa.recap_back(&s, &id).await,
                }
                .ok(),
                Err(_) => None,
            };
            match got.and_then(|b| bytes_url(&b)) {
                Some(u) => urls.update(|m| {
                    m.insert(id, u);
                }),
                // Asked again the next time it is near.
                None => asked.update_value(|a| {
                    a.remove(&id);
                }),
            }
        });
    });
    Thumbs { urls, want }
}

/// The pictures of a story, for this section and the ones who make them.
pub fn pictures(nav: Nav) -> StoryPictures {
    StoryPictures {
        small: copies(nav, Copy::Small),
        large: copies(nav, Copy::Large),
        backs: copies(nav, Copy::Back),
    }
}

pub fn start(nav: Nav, mine: my_pictures::Section) -> Section {
    let Nav {
        account,
        pc_section,
        route,
        tab,
        ui,
        ..
    } = nav;
    let years = RwSignal::new(Load::<Vec<Had>>::Loading);
    let state = RwSignal::new(RecapState::Loading);
    let year = RwSignal::new(0);
    let step = RwSignal::new(0_usize);
    let saved = RwSignal::new(None::<Result<(), String>>);
    let saving = RwSignal::new(false);
    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let load_years = move || {
        account.read_kept(
            years,
            "recaps".into(),
            || true,
            async |supa, s| supa.my_recaps(&s).await,
        );
    };
    let load = move || {
        let y = year.get_untracked();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.my_recap(&s, y).await,
                Err(code) => Err(code),
            };
            // Another year was opened since.
            if year.try_get_untracked() == Some(y) {
                state.set(got.into());
            }
        });
    };
    // Read when someone signs in and each time Me opens.
    Effect::new(move |was: Option<Option<String>>| {
        let now = who();
        let on = tab.get() == TabId::Me || pc_section.get() == "me";
        let other = was.as_ref() != Some(&now);
        if other && was.is_some() {
            years.set(Load::Loading);
            state.set(Load::Loading);
        }
        if now.is_some() && (other || on) {
            untrack(load_years);
        }
        now
    });
    let open_year = Callback::new(move |y: i32| {
        year.set(y);
        step.set(0);
        saved.set(None);
        state.set(Load::Loading);
        route.set(Route::Recap);
        load();
    });
    // The recap of an address waits for the session.
    Effect::new(move |was: Option<bool>| {
        let on = route.get() == Route::Recap && who().is_some();
        if on && was == Some(false) && state.with_untracked(|s| !matches!(s, Load::Ready(_))) {
            state.set(Load::Loading);
            untrack(load);
        }
        on
    });
    let latest = move || {
        years.with(|y| match y {
            Load::Ready(all) => all.iter().max_by_key(|h| h.year).cloned(),
            _ => None,
        })
    };
    let save = Callback::new(move |()| {
        if saving.get_untracked() {
            return;
        }
        let lang = ui.lang.get_untracked();
        let card = state.with_untracked(|s| match s {
            Load::Ready(r) => Some(Card {
                lang,
                year: your_year(lang, r.year),
                thanks: say(lang, "thanks", r).unwrap_or_default(),
                line: say(lang, "thanks-line", r).unwrap_or_default(),
            }),
            _ => None,
        });
        let Some(card) = card else { return };
        let name = format!("{}.png", card.year);
        let night = document()
            .document_element()
            .is_none_or(|r| r.get_attribute("data-theme").as_deref() != Some("day"));
        saving.set(true);
        saved.set(None);
        leptos::task::spawn_local(async move {
            let made = picture(card, night).await;
            saving.set(false);
            saved.set(Some(match made {
                Some(b) => {
                    crate::screens::people::save_blob(&b, &name);
                    Ok(())
                }
                None => Err("F-500".into()),
            }));
            set_timeout(
                move || {
                    let _ = saved.try_set(None);
                },
                std::time::Duration::from_secs(6),
            );
        });
    });
    let story = pictures(nav);
    let acts = StoryActs {
        close: Callback::new(move |()| route.set(Route::Tabs)),
        all: mine.open,
        open: mine.open_one,
        save,
    };
    let screen = move |phone: bool| {
        view! {
            <RecapPage state=state year=year step=step pictures=story acts=acts saved=saved saving=saving phone=phone
                on_retry=Callback::new(move |()| {
                    state.set(Load::Loading);
                    load();
                }) />
        }
    };
    Section {
        line: Signal::derive(move || {
            let h = latest()?;
            Some(me_row(ui.lang.get(), h.year, &h.since))
        }),
        open: Callback::new(move |()| {
            if let Some(h) = untrack(latest) {
                open_year.run(h.year);
            }
        }),
        open_year,
        year: year.into(),
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
