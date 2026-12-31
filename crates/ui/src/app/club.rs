//! Club: past boards (P0.38) and public profiles (P0.45).

use super::over::Over;
use super::people;
use super::{Nav, Screen};
use crate::screens::past_boards::{BoardsState, PastBoards};
use crate::screens::public_profile::{ProfileState, PublicProfileScreen};
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub boards_open: RwSignal<bool>,
    pub boards_screen: Screen,
    pub load_boards: Callback<()>,
    pub open_public: Callback<String>,
    pub profile_open: RwSignal<Option<String>>,
    /// The open profile has the page to itself; else it stands over another (`over.rs`).
    pub profile_paged: Signal<bool>,
    pub profile_screen: Screen,
}

pub fn start(nav: Nav, people: people::Section) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        ..
    } = nav;
    let people::Section {
        open_person, over, ..
    } = people;
    let boards_open = RwSignal::new(false);
    let boards_state = RwSignal::new(BoardsState::Loading);
    let load_boards = move || {
        boards_state.set(BoardsState::Loading);
        account.read(boards_state, async move |supa, s| {
            supa.past_boards(&s).await
        });
    };
    Effect::new(move |_| {
        if pc_section.get() != "club" {
            boards_open.set(false);
        }
    });
    let profile_open = RwSignal::new(None::<String>);
    let profile_paged =
        Signal::derive(move || profile_open.with(Option::is_some) && over.get() != Over::Public);
    let profile_state = RwSignal::new(ProfileState::Loading);
    let profile_photo = RwSignal::new(None::<String>);
    let file_failed = RwSignal::new(None::<String>);
    let load_profile = move |id: String| {
        file_failed.set(None);
        profile_state.set(ProfileState::Loading);
        if let Some(old) = profile_photo.get_untracked() {
            let _ = web_sys::Url::revoke_object_url(&old);
        }
        profile_photo.set(None);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                profile_state.set(ProfileState::Error("D-503".into()));
                return;
            };
            match supa.public_profile(&s, &id).await {
                Ok(p) => {
                    let photo = p.photo;
                    profile_state.set(ProfileState::Ready(Box::new(p)));
                    if photo && let Ok(Some(bytes)) = supa.photo(&s, &id).await {
                        profile_photo.set(crate::screens::public_profile::bytes_url(&bytes));
                    }
                }
                Err(wameedh_core::ErrorCode::W404) => profile_state.set(ProfileState::NotFound),
                Err(code) => profile_state.set(ProfileState::Error(code.as_str().into())),
            }
        });
    };
    let open_public = Callback::new(move |id: String| {
        profile_open.set(Some(id.clone()));
        load_profile(id);
    });
    Effect::new(move |_| {
        if pc_section.get() != "club" {
            profile_open.set(None);
        }
    });
    // Admin view (the people power) opens the Person page in People.
    let profile_screen = move |phone: bool| {
        view! {
            <PublicProfileScreen state=profile_state photo=profile_photo phone=phone
                on_retry=Callback::new(move |_| {
                    if let Some(id) = profile_open.get_untracked() {
                        load_profile(id)
                    }
                })
                on_back=Callback::new(move |_| profile_open.set(None))
                on_admin_view=Callback::new(move |id: String| {
                    profile_open.set(None);
                    if pc.get_untracked() {
                        pc_section.set("people");
                    }
                    open_person.run(id);
                })
                on_file=Callback::new(move |id: String| {
                    file_failed.set(None);
                    crate::shared::task_files::open(account, id, move |code| file_failed.set(Some(code)));
                })
                file_failed=file_failed
                on_share=Callback::new(move |_| {
                    if let Some(id) = profile_open.get_untracked() {
                        crate::screens::public_profile::share(&id);
                    }
                }) />
        }
    };
    let boards_screen = move |phone: bool| {
        view! {
            <PastBoards state=boards_state phone=phone
                                        today={ let d = js_sys::Date::new_0(); (d.get_full_year() as i32, d.get_month() + 1) }
                                        on_retry=Callback::new(move |_| load_boards()) on_open=open_public
                                        on_back=Callback::new(move |_| boards_open.set(false)) />
        }
    };
    Section {
        boards_open,
        boards_screen: Callback::new(move |phone| boards_screen(phone).into_any()),
        load_boards: Callback::new(move |()| load_boards()),
        open_public,
        profile_open,
        profile_paged,
        profile_screen: Callback::new(move |phone| profile_screen(phone).into_any()),
    }
}
