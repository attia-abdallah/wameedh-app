//! Your pictures and videos (P8.10), from Me: what someone is tagged in, and each one opened.

use super::media;
use super::workshops;
use super::{Nav, Route, Screen};
use crate::screens::my_pictures::{MyPictures, MyPicturesState, my_count};
use crate::screens::shell::TabId;
use crate::shared::kept::shown_or_kept;
use crate::shared::load::Load;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// "38 pictures and 3 videos", for Me's row; none and it has no row.
    pub line: Signal<Option<String>>,
    pub open: Callback<()>,
    /// One of them, by its address.
    pub open_one: Callback<String>,
    pub screen: Screen,
}

pub fn start(nav: Nav, workshops: workshops::Section, media: media::Section) -> Section {
    let Nav {
        account,
        pc_section,
        route,
        tab,
        to_tabs,
        ui,
        ..
    } = nav;
    let media::Section {
        md_thumbs,
        pi,
        pi_from,
        show_pi,
        ..
    } = media;
    let state = RwSignal::new(MyPicturesState::Loading);
    let shows = RwSignal::new("");
    let last = RwSignal::new(None::<String>);
    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    // What shows stays while it is read again.
    let load = move || {
        let Some(me) = untrack(who) else { return };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.my_pictures(&s).await,
                Err(code) => Err(code),
            };
            // Another account since.
            if untrack(who).as_ref() != Some(&me) {
                return;
            }
            let new = shown_or_kept(got, &format!("wameedh.mine.{me}"));
            let ready = |s: &MyPicturesState| matches!(s, Load::Ready(_));
            if ready(&new) || !state.with_untracked(ready) {
                state.set(new);
            }
        });
    };
    // Read when someone signs in and each time Me opens: its row says how many.
    Effect::new(move |was: Option<Option<String>>| {
        let now = who();
        let on_me = tab.get() == TabId::Me || pc_section.get() == "me";
        if was.as_ref() != Some(&now) {
            if was.is_some() {
                state.set(MyPicturesState::Loading);
                shows.set("");
                last.set(None);
            }
            load();
        } else if on_me {
            load();
        }
        now
    });
    #[cfg(debug_assertions)]
    if window()
        .location()
        .hash()
        .is_ok_and(|h| h.starts_with("#me-full"))
    {
        state.set(Load::Ready(crate::screens::my_pictures::debug_mine()));
    }
    // A picture open here isn't one open in Media.
    Effect::new(move |was: Option<bool>| {
        let here = route.with(|r| *r == Route::MyPictures);
        if was == Some(true) && !here {
            pi.open.set(None);
        }
        here
    });
    let open = Callback::new(move |_: ()| {
        pi.open.set(None);
        last.set(None);
        load();
        route.set(Route::MyPictures);
    });
    let open_one = Callback::new(move |id: String| {
        load();
        pi.around.set(Vec::new());
        route.set(Route::MyPictures);
        show_pi.run(id);
    });
    let close = Callback::new(move |_: ()| {
        last.set(pi.open.get_untracked());
        pi.open.set(None);
        load();
    });
    let screen = move |phone: bool| {
        view! {
            <Show when=move || pi.open.with(Option::is_some) fallback=move || view! {
                <MyPictures state=state phone=phone shows=shows today=workshops.wh_today.iso() thumbs=md_thumbs
                    last=last.try_update_untracked(Option::take).flatten()
                    on_open=Callback::new(move |(id, all)| {
                        pi.around.set(all);
                        show_pi.run(id);
                    })
                    on_retry=Callback::new(move |_| { state.set(MyPicturesState::Loading); load() })
                    on_back=to_tabs />
            }>{pi_from.run((phone, close))}</Show>
        }
        .into_any()
    };
    Section {
        line: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(v) => my_count(ui.lang.get(), v),
                _ => None,
            })
        }),
        open,
        open_one,
        screen: Callback::new(screen),
    }
}
