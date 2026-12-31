//! Linking GitHub (P2.20 from Settings, P0.19 from Edit profile): GitHub's page and back,
//! which account is linked, and unlinking it.

use super::{LINKING_KEY, Nav, Route, Screen};
use crate::screens::link_github::{GithubNote, LinkGithub};
use crate::screens::shell::TabId;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_supa::auth::LinkedGithub;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: RwSignal<bool>,
    pub open_github: Callback<()>,
    pub screen: Screen,
    /// The linked account's name, for its row in Settings.
    pub login: Signal<Option<String>>,
    /// GitHub's page, for the page named here ("edit" or "settings"), and why it didn't open.
    pub link: Callback<(&'static str, Callback<String>)>,
    /// Back from GitHub for Edit profile: linked, or the code of why not.
    pub back_to_edit: StoredValue<Option<Result<(), String>>>,
}

/// What GitHub answered, from the address it sent the person back to; cleared at once.
fn answer() -> Option<(String, Result<(), GithubNote>)> {
    let st = window().local_storage().ok().flatten()?;
    let from = st.get_item(LINKING_KEY).ok().flatten()?;
    let _ = st.remove_item(LINKING_KEY);
    let loc = window().location();
    let said = format!(
        "{}{}",
        loc.search().unwrap_or_default(),
        loc.hash().unwrap_or_default()
    );
    if let Ok(h) = window().history() {
        let _ = h.replace_state_with_url(
            &wasm_bindgen::JsValue::NULL,
            "",
            Some(&loc.pathname().unwrap_or_default()),
        );
    }
    Some((from, read_answer(&said)))
}

fn read_answer(said: &str) -> Result<(), GithubNote> {
    if !said.contains("error") {
        Ok(())
    } else if said.contains("identity_already_exists") {
        Err(GithubNote::Used)
    } else if said.contains("access_denied") {
        Err(GithubNote::Cancelled)
    } else {
        Err(GithubNote::Failed("G-502".into()))
    }
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        route,
        tab,
        ..
    } = nav;
    let open = RwSignal::new(false);
    let state = RwSignal::new(Load::<Option<LinkedGithub>>::Loading);
    let note = RwSignal::new(None::<GithubNote>);
    let asking = RwSignal::new(false);
    let busy = RwSignal::new(false);
    let read = async move || {
        state.set(match account.server() {
            Ok((supa, s)) => match supa.auth().linked_github(&s).await {
                Ok(g) => Load::Ready(g),
                Err(e) => Load::Error(e.code()),
            },
            Err(code) => Load::Error(code.as_str().into()),
        });
    };
    let load = move || {
        state.set(Load::Loading);
        leptos::task::spawn_local(async move { read().await });
    };
    let link = Callback::new(move |(from, failed): (&'static str, Callback<String>)| {
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                failed.run("D-503".into());
                return;
            };
            let loc = window().location();
            let back = format!(
                "{}{}",
                loc.origin().unwrap_or_default(),
                loc.pathname().unwrap_or_default()
            );
            match supa.auth().link_identity_url(&s, "github", &back).await {
                Ok(url) => {
                    if let Ok(Some(st)) = window().local_storage() {
                        let _ = st.set_item(LINKING_KEY, from);
                    }
                    let _ = loc.assign(&url);
                }
                Err(_) => failed.run("G-502".into()),
            }
        });
    });
    let unlink = Callback::new(move |_: ()| {
        let Load::Ready(Some(g)) = state.get_untracked() else {
            return;
        };
        busy.set(true);
        leptos::task::spawn_local(async move {
            let done = match account.server() {
                Ok((supa, s)) => match supa.auth().unlink_identity(&s, &g.identity).await {
                    // The name leaves their contacts too.
                    Ok(()) => supa.sync_github(&s).await.map(|_| ()).map_err(|e| e.code()),
                    Err(e) => Err(e.code()),
                },
                Err(code) => Err(code.as_str().into()),
            };
            busy.set(false);
            asking.set(false);
            if let Err(code) = done {
                note.set(Some(GithubNote::NotUnlinked(code)));
            }
            read().await;
        });
    });
    let open_github = Callback::new(move |_: ()| {
        note.set(None);
        open.set(true);
        load();
    });
    let screen = move |phone: bool| {
        view! {
            <LinkGithub state=state note=note asking=asking busy=busy offline=offline phone=phone
                on_link=Callback::new(move |_| {
                    note.set(Some(GithubNote::Waiting));
                    link.run(("settings", Callback::new(move |code| note.set(Some(GithubNote::Failed(code))))));
                })
                on_unlink=unlink on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| open.set(false)) />
        }
    };
    // Settings' row says which account; read when Settings opens.
    let settings_shows = Memo::new(move |_| {
        route.with(|r| *r == Route::Settings)
            || (pc.get() && route.with(|r| *r == Route::Tabs) && pc_section.get() == "settings")
    });
    Effect::new(move |_| {
        if !settings_shows.get() {
            open.set(false);
        } else if account.signed_in() && !open.get_untracked() {
            load();
        }
    });
    let back_to_edit = StoredValue::new(None);
    match answer() {
        Some((from, said)) if from == "settings" => {
            if pc.get_untracked() {
                pc_section.set("settings");
            } else {
                tab.set(TabId::Me);
                route.set(Route::Settings);
            }
            open.set(true);
            note.set(said.err());
            leptos::task::spawn_local(async move {
                if note.with_untracked(Option::is_none)
                    && let Ok((supa, s)) = account.server()
                {
                    let _ = supa.sync_github(&s).await;
                }
                read().await;
            });
        }
        Some((_, said)) => back_to_edit.set_value(Some(said.map_err(|n| match n {
            GithubNote::Used => "G-409".into(),
            _ => "G-502".into(),
        }))),
        None => (),
    }
    Section {
        open,
        open_github,
        screen: Callback::new(move |phone| screen(phone).into_any()),
        login: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(Some(g)) => Some(g.login.clone()),
                _ => None,
            })
        }),
        link,
        back_to_edit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_github_answered() {
        assert_eq!(read_answer(""), Ok(()));
        assert_eq!(read_answer("?code=abc"), Ok(()));
        assert_eq!(
            read_answer("?error=server_error&error_code=identity_already_exists"),
            Err(GithubNote::Used)
        );
        assert_eq!(
            read_answer("#error=access_denied&error_description=The+user+has+denied"),
            Err(GithubNote::Cancelled)
        );
        assert_eq!(
            read_answer("?error=server_error"),
            Err(GithubNote::Failed("G-502".into()))
        );
    }
}
