//! Inactive members and Active again (P8.02, P8.03), opened from People: reading them,
//! taking titles off, undoing it and giving them back.

use super::{Nav, Route, Screen, person};
use crate::screens::inactive::{Acts, InactiveLook, InactivePage, InactiveState, Said};
use crate::screens::shell::Tool;
use crate::shared::kept::kept;
use crate::shared::load::Load;
use leptos::prelude::*;
use std::collections::HashSet;
use wameedh_supa::inactive::InactiveMembers;

const KEY: &str = "inactive";

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: Callback<()>,
    /// Who is inactive, for People's filter.
    pub ids: Signal<HashSet<String>>,
    /// The reader may see them.
    pub sees: Signal<bool>,
    pub screen: Screen,
}

pub fn start(nav: Nav, person: person::Section) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        route,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(InactiveState::Loading);
    let look = InactiveLook::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let sees = Signal::derive(move || {
        account
            .powers
            .with(|p| p.get("people").view || p.get("titles").view || p.get("titles").edit)
    });
    let load = move || {
        account.read_kept(
            state,
            KEY.into(),
            || true,
            async |supa, s| supa.inactive_members(&s).await,
        );
    };
    // Another account signs in: nothing of the last one stays.
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            look.clear();
            state.set(Load::Loading);
        }
        who
    });
    let shown = Memo::new(move |_| {
        let people = pc_section.get() == "people" || phone_tool.get() == Some(Tool::People);
        (
            (people || route.get() == Route::Inactive) && sees.get() && user().is_some(),
            route.get() == Route::Inactive,
            offline.get(),
        )
    });
    Effect::new(move |_| {
        if shown.get().0 {
            untrack(load);
        }
    });
    Effect::new(move |_| {
        state.with(|s| {
            if let Load::Ready(l) = s {
                look.after.set(l.months.to_string());
                // Whoever isn't listed any more isn't ticked either.
                look.picked
                    .update(|p| p.retain(|id| l.inactive.iter().any(|x| x.id == *id)));
            }
        });
    });
    let loaded_at = Signal::derive(move || {
        state.track();
        let me = user()?;
        kept::<InactiveMembers>(&format!("wameedh.{KEY}.{me}")).map(|k| k.1)
    });
    let failed = move |code: wameedh_core::ErrorCode| {
        look.said.set(None);
        look.failed.set(Some(code.as_str().into()));
    };

    let remove = Callback::new(move |()| {
        let people = untrack(|| look.taken());
        if look.busy.get_untracked() || people.is_empty() {
            return;
        }
        let names: Vec<String> = look.leaving.with_untracked(|l| {
            l.iter()
                .filter(|p| people.iter().any(|x| x.person == p.id))
                .map(|p| p.name.clone())
                .collect()
        });
        look.busy.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.take_inactive_titles(&s, &people).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            look.removing.set(false);
            match got {
                Ok(batch) => {
                    look.picked.set(Vec::new());
                    look.said.set(Some(Said {
                        text: crate::screens::inactive::removed(ui.lang.get_untracked(), &names),
                        batch: Some(batch),
                    }));
                    load();
                }
                Err(code) => failed(code),
            }
        });
    });
    let undo = Callback::new(move |batch: String| {
        if look.busy.get_untracked() {
            return;
        }
        look.busy.set(true);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.undo_inactive_titles(&s, &batch).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            match got {
                Ok(()) => {
                    look.said.set(None);
                    look.failed.set(None);
                    load();
                }
                Err(code) => failed(code),
            }
        });
    });
    let give = Callback::new(move |()| {
        let titles = untrack(|| look.given());
        let Some((p, _)) = look.back_to.get_untracked() else {
            return;
        };
        if look.busy.get_untracked() || titles.is_empty() {
            return;
        }
        look.busy.set(true);
        look.failed.set(None);
        leptos::task::spawn_local(async move {
            let ids: Vec<String> = titles.iter().map(|x| x.id.clone()).collect();
            let got = match account.server() {
                Ok((supa, s)) => supa.give_titles_back(&s, &p.id, &ids).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            look.giving.set(false);
            match got {
                Ok(()) => {
                    look.said.set(Some(Said {
                        text: crate::screens::inactive::given_back(
                            ui.lang.get_untracked(),
                            &p.name,
                            &titles,
                        ),
                        batch: None,
                    }));
                    load();
                }
                Err(code) => failed(code),
            }
        });
    });
    let after = Callback::new(move |months: String| {
        let was = state.with_untracked(|s| match s {
            Load::Ready(l) => l.months,
            _ => 6,
        });
        let now = months.parse().unwrap_or(was);
        if now == was {
            return;
        }
        look.busy.set(true);
        look.failed.set(None);
        look.said.set(None);
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.set_inactive_after(&s, now).await,
                Err(code) => Err(code),
            };
            look.busy.set(false);
            match got {
                Ok(()) => load(),
                Err(code) => {
                    look.after.set(was.to_string());
                    failed(code);
                }
            }
        });
    });
    // Another tab: what was said of the last one goes.
    Effect::new(move |was: Option<String>| {
        let tab = look.tab.get();
        if was.is_some_and(|w| w != tab) {
            look.said.set(None);
            look.failed.set(None);
        }
        tab
    });

    let to_picked = Callback::new(move |()| {
        let on = look.picked.get_untracked();
        let names = state.with_untracked(|s| match s {
            Load::Ready(l) => l
                .inactive
                .iter()
                .filter(|p| on.contains(&p.id))
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
                .join(crate::screens::contacts::comma(ui.lang.get_untracked())),
            _ => String::new(),
        });
        person.write_to.run((on, names));
    });
    let acts = Acts {
        remove,
        undo,
        give,
        after,
        notify: Signal::derive(move || {
            account
                .powers
                .with(|p| p.get("notify").edit)
                .then_some(to_picked)
        }),
        retry: Callback::new(move |()| {
            state.set(Load::Loading);
            load();
        }),
        back: Callback::new(move |()| route.set(Route::Tabs)),
    };
    let screen = move |phone: bool| {
        view! {
            <Show when=move || person.notify_to.with(Option::is_none)
                fallback=move || person.notify_screen.run(phone)>
                <InactivePage state=state look=look offline=offline loaded_at=loaded_at
                    this_year=js_sys::Date::new_0().get_full_year() as i32 acts=acts phone=phone />
            </Show>
        }
    };
    Section {
        open: Callback::new(move |()| {
            look.clear();
            route.set(Route::Inactive);
        }),
        ids: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(l) => l.inactive.iter().map(|p| p.id.clone()).collect(),
                _ => HashSet::new(),
            })
        }),
        sees,
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
