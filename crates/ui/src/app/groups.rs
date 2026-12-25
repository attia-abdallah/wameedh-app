//! Groups and teams of a workshop (P2.05): reading who is where, moving people (it shows at
//! once, and goes back if it isn't saved), Undo, Shuffle, and the teams themselves.

use super::{Nav, Screen, applications};
use crate::screens::groups::{Acts, GroupsPage, GroupsState, Level, Look};
use crate::shared::kept::{kept, shown_or_kept};
use crate::shared::undo::UNDO_FOR;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::places::{Place, Places, Team};

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The workshop whose groups are open.
    pub open: RwSignal<Option<String>>,
    pub open_for: Callback<Option<String>>,
    /// The workshop whose editor is asked for, to add a group.
    pub edit: RwSignal<Option<String>>,
    /// Back from the editor: its groups may have changed.
    pub reload: Callback<()>,
    pub screen: Screen,
}

/// The places as they were, for the people in `new`.
fn before(all: &Places, new: &[Place]) -> Vec<Place> {
    all.people
        .iter()
        .filter(|p| new.iter().any(|n| n.id == p.place.id))
        .map(|p| p.place.clone())
        .collect()
}

/// Each person where `places` says.
fn put(all: &mut Places, places: &[Place]) {
    for p in &mut all.people {
        if let Some(new) = places.iter().find(|n| n.id == p.place.id) {
            p.place = new.clone();
        }
    }
}

pub fn start(nav: Nav, applications: applications::Section) -> Section {
    let Nav {
        account, offline, ..
    } = nav;
    let open = RwSignal::new(None::<String>);
    let edit = RwSignal::new(None::<String>);
    let state = RwSignal::new(GroupsState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new();
    crate::app::finder::answer(account, look.form.finder, move || {
        look.form.open.get_untracked()
    });
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let is_open = move |w: &str| open.with_untracked(|o| o.as_deref() == Some(w));
    // Moves are saved one after the other: what is read in between would show people where
    // they were.
    let saving = StoredValue::new(0_u32);

    let read = move |workshop: String| async move {
        let Some(me) = untrack(user) else { return };
        let got = match account.server() {
            Ok((supa, s)) => supa.workshop_people(&s, &workshop).await,
            Err(code) => Err(code),
        };
        if untrack(user).as_ref() != Some(&me) || !is_open(&workshop) || saving.get_value() > 0 {
            return;
        }
        let key = format!("wameedh.groups.{me}.{workshop}");
        let from_device = got == Err(ErrorCode::D503);
        let shown = shown_or_kept(got, &key);
        loaded_at.set(
            from_device
                .then(|| kept::<Places>(&key).map(|k| k.1))
                .flatten(),
        );
        state.set(shown);
    };
    let load = move || {
        if let Some(w) = open.get_untracked() {
            leptos::task::spawn_local(read(w));
        }
    };
    let open_for = Callback::new(move |w: Option<String>| {
        look.go(None);
        look.busy.set(false);
        state.set(GroupsState::Loading);
        loaded_at.set(None);
        open.set(w);
        load();
    });
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            open_for.run(None);
        }
        who
    });
    // Online again, or back from its applications: read again.
    Effect::new(move |was: Option<(bool, bool)>| {
        let now = (applications.open.with(Option::is_some), offline.get());
        if was.is_some_and(|w| (w.0 && !now.0) || (w.1 && !now.1)) {
            load();
        }
        now
    });
    let ready = move || match state.get_untracked() {
        GroupsState::Ready(p) => Some(p),
        _ => None,
    };
    let level = move || {
        look.level
            .get_untracked()
            .or_else(|| ready().map(|p| Level::first(&p)))
            .unwrap_or(Level::Groups)
    };
    let failed = move |key: &'static str, code: ErrorCode| {
        look.failed.set(Some((key, code.as_str().to_string())));
    };
    // Which Undo shows, so an older one's time running out leaves the newer.
    let undo_turn = StoredValue::new(0_u32);
    let offer_undo = move |was: Vec<Place>, left_out: u32| {
        undo_turn.update_value(|t| *t += 1);
        let turn = undo_turn.get_value();
        look.left_out.set(left_out);
        look.undo.set(Some(was));
        set_timeout(
            move || {
                if undo_turn.get_value() == turn {
                    look.undo.set(None);
                    look.left_out.set(0);
                }
            },
            UNDO_FOR,
        );
    };

    let place = move |places: Vec<Place>, undo: bool| {
        let (Some(w), Some(all)) = (open.get_untracked(), ready()) else {
            return;
        };
        let was = before(&all, &places);
        look.failed.set(None);
        look.undo.set(None);
        look.left_out.set(0);
        state.update(|s| {
            if let GroupsState::Ready(all) = s {
                put(all, &places);
            }
        });
        saving.update_value(|n| *n += 1);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.place_people(&s, &w, &places).await,
                Err(code) => Err(code),
            };
            saving.update_value(|n| *n -= 1);
            if !is_open(&w) {
                return;
            }
            match got {
                Ok(()) if undo => offer_undo(was, 0),
                Ok(()) => {}
                Err(code) => {
                    state.update(|s| {
                        if let GroupsState::Ready(all) = s {
                            put(all, &was);
                        }
                    });
                    failed("gr-not-saved", code);
                    // Someone withdrew, or a group is gone: show what is there now.
                    if code == ErrorCode::W404 {
                        read(w).await;
                    }
                }
            }
        });
    };
    let on_shuffle = Callback::new(move |()| {
        let (Some(w), Some(all)) = (open.get_untracked(), ready()) else {
            return;
        };
        if look.busy.get_untracked() {
            return;
        }
        look.busy.set(true);
        look.failed.set(None);
        let was: Vec<Place> = all.people.iter().map(|p| p.place.clone()).collect();
        let (teams, grp) = match level() {
            Level::Groups => (false, None),
            Level::Teams(g) => (true, g),
        };
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.shuffle_people(&s, &w, teams, grp.as_deref()).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            if !is_open(&w) {
                return;
            }
            match got {
                Ok(left_out) => {
                    read(w).await;
                    offer_undo(was, left_out);
                }
                Err(code) => failed("gr-not-saved", code),
            }
        });
    });
    let on_save_team = Callback::new(move |team: Team| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        look.form.busy.set(true);
        look.form.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_workshop_team(&s, &w, &team).await,
                Err(code) => Err(code),
            };
            look.form.busy.set(false);
            if !is_open(&w) {
                return;
            }
            match got {
                Ok(id) => {
                    look.form.open.set(false);
                    read(w).await;
                    // Names go into the team just made.
                    if team.id.is_empty() {
                        look.target.set(Some(id));
                    }
                }
                Err(code) => look.form.failed.set(Some(code.as_str().to_string())),
            }
        });
    });
    let on_make_teams = Callback::new(move |people: u32| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let Level::Teams(grp) = level() else { return };
        look.busy.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.make_workshop_teams(&s, &w, grp.as_deref(), people)
                        .await
                }
                Err(code) => Err(code),
            };
            look.busy.set(false);
            if !is_open(&w) {
                return;
            }
            look.splitting.set(false);
            match got {
                // Someone else made them meanwhile: they show.
                Ok(_) | Err(ErrorCode::D409) => read(w).await,
                Err(code) => failed("gr-not-saved", code),
            }
        });
    });
    let remove = move |team: Option<String>| {
        let Some(w) = open.get_untracked() else {
            return;
        };
        let Level::Teams(grp) = level() else { return };
        look.failed.set(None);
        look.undo.set(None);
        look.form.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.remove_workshop_teams(&s, &w, team.as_deref(), grp.as_deref())
                        .await
                }
                Err(code) => Err(code),
            };
            look.form.busy.set(false);
            if !is_open(&w) {
                return;
            }
            look.form.open.set(false);
            match got {
                Ok(()) => {
                    look.target.set(None);
                    read(w).await;
                }
                Err(code) => failed("gr-not-saved", code),
            }
        });
    };

    let acts = Acts {
        on_place: Callback::new(move |p| place(p, true)),
        on_undo: Callback::new(move |()| {
            if let Some(was) = look.undo.get_untracked() {
                place(was, false);
            }
        }),
        on_shuffle,
        on_add_group: Callback::new(move |()| edit.set(open.get_untracked())),
        on_save_team,
        on_make_teams,
        on_remove_teams: Callback::new(move |()| remove(None)),
        on_remove_team: Callback::new(move |id: String| remove(Some(id))),
        on_applications: Callback::new(move |()| {
            applications.open_for.run(open.get_untracked());
        }),
        on_retry: Callback::new(move |()| {
            state.set(GroupsState::Loading);
            load();
        }),
        // From a group's teams back to the groups, then to the workshop.
        on_back: Callback::new(move |()| match level() {
            Level::Teams(Some(_)) => look.go(Some(Level::Groups)),
            _ => open_for.run(None),
        }),
    };
    let screen = Screen::new(move |phone| {
        view! { <GroupsPage state=state look=look acts=acts offline=offline loaded_at=loaded_at phone=phone /> }
            .into_any()
    });
    Section {
        open,
        open_for,
        edit,
        reload: Callback::new(move |()| load()),
        screen,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::places::Placed;

    #[test]
    fn undo_puts_back_only_who_moved() {
        let person = |id: &str, grp: Option<&str>| Placed {
            place: Place {
                id: id.into(),
                grp: grp.map(Into::into),
                ..Place::default()
            },
            ..Placed::default()
        };
        let mut all = Places {
            people: vec![person("1", Some("a")), person("2", None)],
            ..Places::default()
        };
        let new = [person("2", Some("b")).place];
        let was = before(&all, &new);
        put(&mut all, &new);
        assert_eq!(all.people[1].place.grp.as_deref(), Some("b"));
        put(&mut all, &was);
        assert_eq!(all.people[1].place.grp, None);
        assert_eq!(all.people[0].place.grp.as_deref(), Some("a"));
    }
}
