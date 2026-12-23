//! Profile questions (P0.40) and their editor (P0.41).

use super::people;
use super::powers;
use super::settings;
use super::{Nav, Screen};
use crate::screens::profile_questions::{
    ListsState, MEMBERS, ProfileQuestions, reordered, without,
};
use crate::screens::question_editor::{Editing, EditorState, QuestionEditor};
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open_pq: Callback<()>,
    pub pq_editing: RwSignal<Option<crate::screens::question_editor::Editing>>,
    pub pq_open: RwSignal<bool>,
    pub pq_screen: Screen,
    pub qe_screen: Screen,
}

pub fn start(
    nav: Nav,
    people: people::Section,
    settings: settings::Section,
    powers: powers::Section,
) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        ..
    } = nav;
    let people::Section {
        giving,
        person_open,
        ..
    } = people;
    let settings::Section { fonts_open, .. } = settings;
    let powers::Section {
        grant_open,
        powers_open,
        titles_open,
        ..
    } = powers;
    let pq_open = RwSignal::new(false);
    let pq_state = RwSignal::new(ListsState::Loading);
    let pq_list = RwSignal::new(MEMBERS);
    let pq_failed = RwSignal::new(None::<(String, String)>);
    let load_pq = move || {
        pq_state.set(ListsState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                pq_state.set(ListsState::Error("D-503".into()));
                return;
            };
            match supa.profile_lists(&s).await {
                Ok(l) => pq_state.set(ListsState::Ready(l)),
                Err(code) => pq_state.set(ListsState::Error(code.as_str().into())),
            }
        });
    };
    let pq_reorder = Callback::new(move |(list, keys): (String, Vec<String>)| {
        let ListsState::Ready(before) = pq_state.get_untracked() else {
            return;
        };
        pq_state.set(ListsState::Ready(reordered(&before, &list, &keys)));
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                pq_state.set(ListsState::Ready(before));
                pq_failed.set(Some(("order".into(), "D-503".into())));
                return;
            };
            if let Err(code) = supa.reorder_profile(&s, &list, &keys).await {
                pq_state.set(ListsState::Ready(before));
                pq_failed.set(Some(("order".into(), code.as_str().into())));
            }
        });
    });
    let pq_delete = Callback::new(move |(list, key): (String, String)| {
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                pq_failed.set(Some(("delete".into(), "D-503".into())));
                return;
            };
            match supa.delete_profile_item(&s, &list, &key).await {
                Ok(()) => pq_state.update(|st| {
                    if let ListsState::Ready(l) = st {
                        *l = without(l, &list, &key);
                    }
                }),
                Err(code) => pq_failed.set(Some(("delete".into(), code.as_str().into()))),
            }
        });
    });
    let pq_editing = RwSignal::new(None::<Editing>);
    let qe_state = RwSignal::new(EditorState::Idle);
    let editing_of = move |list: &str, key: &str, l: &wameedh_supa::people::ProfileLists| {
        if list == crate::screens::profile_questions::ADMINS {
            l.fields
                .iter()
                .find(|f| f.key == key)
                .cloned()
                .map(|f| Editing::Field(Some(f)))
        } else {
            l.questions
                .iter()
                .find(|q| q.key == key)
                .cloned()
                .map(|q| Editing::Question(Some(q)))
        }
    };
    let pq_add = Callback::new(move |_| {
        qe_state.set(EditorState::Idle);
        pq_editing.set(Some(
            if pq_list.get_untracked() == crate::screens::profile_questions::ADMINS {
                Editing::Field(None)
            } else {
                Editing::Question(None)
            },
        ));
    });
    let pq_edit = Callback::new(move |key: String| {
        let ListsState::Ready(l) = pq_state.get_untracked() else {
            return;
        };
        qe_state.set(EditorState::Idle);
        pq_editing.set(editing_of(pq_list.get_untracked(), &key, &l));
    });
    let qe_save = Callback::new(move |(list, item): (String, serde_json::Value)| {
        qe_state.set(EditorState::Saving);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                qe_state.set(EditorState::Failed("D-503".into()));
                return;
            };
            match supa.save_profile_item(&s, &list, item).await {
                Ok(key) => {
                    if let Ok(l) = supa.profile_lists(&s).await {
                        if let Some(e) = editing_of(&list, &key, &l) {
                            pq_editing.set(Some(e));
                        }
                        pq_state.set(ListsState::Ready(l));
                    }
                    qe_state.set(EditorState::Saved);
                }
                Err(code) => qe_state.set(EditorState::Failed(code.as_str().into())),
            }
        });
    });
    let qe_remove = Callback::new(move |(list, key): (String, String)| {
        pq_editing.set(None);
        pq_delete.run((list, key));
    });
    // Leaving Settings closes Fonts; leaving People closes Profile questions. (Opening one
    // from elsewhere, by Ctrl K, comes into its section and keeps it open.)
    Effect::new(move |prev: Option<&'static str>| {
        let now = pc_section.get();
        if prev.is_some_and(|p| p == "settings" && now != "settings") {
            fonts_open.set(false);
        }
        if prev.is_some_and(|p| p == "people" && now != "people") {
            pq_open.set(false);
            pq_editing.set(None);
        }
        now
    });
    // Profile questions live in People (abdallah, 16 Dec: "not in settings but in people").
    let open_pq = Callback::new(move |_: ()| {
        giving.set(None);
        person_open.set(None);
        powers_open.set(false);
        titles_open.set(false);
        grant_open.set(false);
        if pc.get_untracked() {
            pc_section.set("people");
        }
        pq_failed.set(None);
        pq_list.set(MEMBERS);
        pq_editing.set(None);
        fonts_open.set(false);
        pq_open.set(true);
        load_pq();
    });
    let pq_screen = move |phone: bool| {
        view! {
            <ProfileQuestions state=pq_state list=pq_list phone=phone failed=pq_failed
                                            on_reorder=pq_reorder on_delete=pq_delete on_add=pq_add on_edit=pq_edit
                                            on_retry=Callback::new(move |_| load_pq())
                                            on_back=Callback::new(move |_| pq_open.set(false)) />
        }
    };
    let qe_screen =
        move |phone: bool| {
            pq_editing.get().map(|e| view! {
            <QuestionEditor editing=e state=qe_state phone=phone
                                        on_save=qe_save on_remove=qe_remove
                                        on_back=Callback::new(move |_| pq_editing.set(None)) />
        })
        };
    Section {
        open_pq,
        pq_editing,
        pq_open,
        pq_screen: Callback::new(move |phone| pq_screen(phone).into_any()),
        qe_screen: Callback::new(move |phone| qe_screen(phone).into_any()),
    }
}
