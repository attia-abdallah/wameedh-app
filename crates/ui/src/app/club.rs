//! Public profiles (P0.45), in Club or over another page. Club itself is `club_home.rs`.

use super::over::Over;
use super::people;
use super::{Nav, Screen};
use crate::screens::public_profile::{ProfileState, PublicProfileScreen};
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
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
    Section {
        open_public,
        profile_open,
        profile_paged,
        profile_screen: Callback::new(move |phone| profile_screen(phone).into_any()),
    }
}
