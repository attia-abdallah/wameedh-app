//! The phone's Manage tab (P1.10).

use super::Nav;
use super::editor;
use super::workshops;
use crate::screens::manage::ManageState;
use crate::screens::shell::{TabId, Tool};
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub manage_screen: Callback<(), AnyView>,
}

pub fn start(nav: Nav, workshops: workshops::Section, editor: editor::Section) -> Section {
    let Nav {
        account,
        manage_tools,
        offline,
        pc,
        phone_tool,
        tab,
        ..
    } = nav;
    let workshops::Section { wpg_from_week, .. } = workshops;
    let editor::Section {
        open_editor,
        we_part,
        ..
    } = editor;
    let mg_state = RwSignal::new(ManageState::Loading);
    let mg_loaded_at = RwSignal::new(None::<String>);
    let load_mg = move || {
        leptos::task::spawn_local(async move {
            let Some(s) = account.session.get_untracked() else {
                return;
            };
            let key = format!("wameedh.manage.{}", s.user.id);
            let store = window().local_storage().ok().flatten();
            let got = match crate::session::supa() {
                Some(supa) => supa.manage_today(&s).await,
                None => Err(wameedh_core::ErrorCode::D503),
            };
            if !account
                .session
                .with_untracked(|n| n.as_ref().is_some_and(|n| n.user.id == s.user.id))
            {
                return;
            }
            match got {
                Ok(m) => {
                    if let (Some(st), Ok(j)) = (&store, serde_json::to_string(&m)) {
                        let d = js_sys::Date::new_0();
                        let _ = st.set_item(&key, &j);
                        let _ = st.set_item(
                            &format!("{key}.at"),
                            &format!("{:02}:{:02}", d.get_hours(), d.get_minutes()),
                        );
                    }
                    mg_state.set(ManageState::Ready(Box::new(m)));
                }
                Err(code) => {
                    let saved = store.as_ref().and_then(|st| {
                        let m = st.get_item(&key).ok().flatten()?;
                        let m = serde_json::from_str::<wameedh_supa::workshops::ManageToday>(&m)
                            .ok()?;
                        Some((m, st.get_item(&format!("{key}.at")).ok().flatten()))
                    });
                    match saved {
                        Some((m, at)) if code == wameedh_core::ErrorCode::D503 => {
                            mg_loaded_at.set(at);
                            mg_state.set(ManageState::Ready(Box::new(m)));
                        }
                        _ => mg_state.set(ManageState::Error(code.as_str().into())),
                    }
                }
            }
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()));
        if was.is_some_and(|w| w != who) {
            mg_state.set(ManageState::Loading);
        }
        if tab.get() == TabId::Manage && phone_tool.get().is_none() && !pc.get() && who.is_some() {
            load_mg();
        }
        who
    });
    let manage_screen = move || {
        view! {
        <crate::screens::manage::Manage tools=manage_tools state=mg_state offline=offline
                                                loaded_at=mg_loaded_at on_retry=Callback::new(move |_| load_mg())
                                                on_workshop=Callback::new(move |id: String| {
                                                    tab.set(TabId::Workshops);
                                                    wpg_from_week.run(id);
                                                })
                                                on_draft=Callback::new(move |d: wameedh_supa::workshops::Draft| {
                                                    phone_tool.set(Some(Tool::WorkshopManagement));
                                                    open_editor.run((d.id, d.name));
                                                })
                                                on_ticket=Callback::new(move |k: wameedh_supa::workshops::MyTicket| {
                                                    phone_tool.set(Some(Tool::WorkshopManagement));
                                                    open_editor.run((k.workshop, k.name));
                                                    if let Some(p) = crate::screens::workshop_editor::opening(&k.part) {
                                                        we_part.set(Some(p));
                                                    }
                                                })
                                                on_tool=Callback::new(move |t: Tool| {
                                                    // People, the Audit log, Workshop management and Media are built; the other tools open
                                                    // with their phases.
                                                    if matches!(t, Tool::People | Tool::AuditLog | Tool::WorkshopManagement | Tool::Media) {
                                                        phone_tool.set(Some(t));
                                                    }
                                                }) />
            }
    };
    Section {
        manage_screen: Callback::new(move |()| manage_screen().into_any()),
    }
}
