//! The public components (P9.11): the list members see in Club, and the page where it is
//! changed, opened from there or from Logistics. The list is the inventory as it stands.

use super::super::{Nav, Screen};
use super::Page;
use crate::prefs;
use crate::screens::components::{
    ComponentForm, ComponentWindow, ComponentsActions, ComponentsScreen, ComponentsState, Look,
    Pick,
};
use crate::screens::logistics_notice::{Notice, Said};
use crate::screens::logistics_words::new_id;
use crate::screens::media::Thumbs;
use crate::screens::shell::TabId;
use crate::shared::drive::send_percent;
use crate::shared::kept::{keep, kept, time_now};
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::components::{Component, Components};

#[derive(Clone, Copy)]
pub struct PublicList {
    /// The page in Club: `Some(true)` is where it is changed.
    pub open: RwSignal<Option<bool>>,
    pub screen: Screen,
    /// Where it is changed, in Logistics.
    pub managing: Screen,
    /// Another account is here.
    pub forget: Callback<()>,
}

/// The list members see, or the one with what is hidden: read apart, each keeps showing.
#[derive(Clone, Copy)]
struct List {
    state: RwSignal<ComponentsState>,
    read_at: RwSignal<String>,
    /// What shows is the copy kept on the device.
    old: RwSignal<bool>,
}

impl List {
    fn new() -> Self {
        Self {
            state: RwSignal::new(Load::Loading),
            read_at: RwSignal::new(String::new()),
            old: RwSignal::new(false),
        }
    }
    fn forget(self) {
        self.state.set(Load::Loading);
        self.old.set(false);
    }
}

pub fn start(nav: Nav, page: RwSignal<Page>, thumbs: Thumbs) -> PublicList {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        tab,
        ..
    } = nav;
    let open = RwSignal::new(None::<bool>);
    let (members, all) = (List::new(), List::new());
    let look = Look::new(prefs::components_grid());
    let grid = look.grid;
    Effect::new(move |was: Option<bool>| {
        let now = grid.get();
        if was.is_some_and(|w| w != now) {
            prefs::store_components_grid(now);
        }
        now
    });
    let form = ComponentForm::new();
    let said = RwSignal::new(None::<(Notice, Option<u32>)>);
    // Removed ones, while Undo shows and until the database knows; each with its turn.
    let removed = RwSignal::new(Vec::<(String, u32)>::new());
    let turn = StoredValue::new(0u32);

    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let still = move |id: &str| untrack(who).as_deref() == Some(id);
    let read = move |managing: bool| async move {
        let list = if managing { all } else { members };
        let (supa, s) = match account.server() {
            Ok(x) => x,
            Err(code) => return list.state.set(Err(code).into()),
        };
        let part = if managing { "all" } else { "public" };
        let key = format!("wameedh.components.{part}.{}", s.user.id);
        let got = supa.public_components(&s, managing).await;
        if !still(&s.user.id) {
            return;
        }
        match got {
            Ok(l) => {
                keep(&key, &l);
                list.read_at.set(time_now());
                list.old.set(false);
                list.state.set(Load::Ready(l));
            }
            Err(ErrorCode::D503) => {
                // The page already open is as recent as the copy.
                if list.state.with_untracked(|s| matches!(s, Load::Ready(_))) {
                    list.old.set(true);
                } else if let Some((l, at)) = kept::<Components>(&key) {
                    list.read_at.set(at);
                    list.old.set(true);
                    list.state.set(Load::Ready(l));
                } else {
                    list.state.set(Err(ErrorCode::D503).into());
                }
            }
            Err(code) => list.state.set(Err(code).into()),
        }
    };
    let load = move |managing: bool| leptos::task::spawn_local(read(managing));

    // Which of the two shows, in Club or in Logistics.
    let shows = Memo::new(move |_| {
        let in_club = if pc.get() {
            pc_section.get() == "club"
        } else {
            tab.get() == TabId::Club
        };
        match open.get().filter(|_| in_club) {
            Some(managing) => Some(managing),
            None => page.with(|p| *p == Page::Components).then_some(true),
        }
    });
    // Read each time it opens, and when the connection is back; what was read stays meanwhile.
    Effect::new(move |was: Option<Option<bool>>| {
        let now = shows.get();
        if was.is_some_and(|w| w != now) {
            look.clear();
            said.update(|s| {
                if s.as_ref().is_some_and(|(_, turn)| turn.is_none()) {
                    *s = None;
                }
            });
        }
        let is_offline = offline.get();
        if let Some(managing) = now.filter(|_| who().is_some()) {
            let list = if managing { all } else { members };
            if !is_offline || list.state.with_untracked(|s| !matches!(s, Load::Ready(_))) {
                load(managing);
            }
        }
        now
    });
    // Another section closes it.
    Effect::new(move |_| {
        if pc.get() && pc_section.get() != "club" {
            open.set(None);
        }
    });

    let send_photo = move |id: String| async move {
        let code = |c: ErrorCode| c.as_str().to_string();
        let (supa, s) = account.server().map_err(code)?;
        match form.photo.get_untracked() {
            Pick::New(..) => {
                let Some(file) = form.file.get_value() else {
                    return Ok(());
                };
                let small = crate::screens::upload_media::small_jpeg(&file).await;
                let url = supa
                    .item_photo_link(&s, Some(&id), &file.name(), file.size() as u64)
                    .await
                    .map_err(code)?;
                let sent = send_percent(&url, &file, |_| ())
                    .await
                    .map_err(str::to_string)?;
                supa.finish_item_photo(&s, &sent, small.as_deref(), None)
                    .await
                    .map_err(code)
            }
            Pick::None => {
                let had = form
                    .of
                    .with_untracked(|o| o.as_ref().is_some_and(|c| c.photo.is_some()));
                if had {
                    supa.remove_item_photo(&s, &id).await.map_err(code)?;
                }
                Ok(())
            }
            Pick::Old(_) => Ok(()),
        }
    };
    // Made once per opening: asked again after an answer that was lost, it is added once.
    let new = StoredValue::new(String::new());
    let save = Callback::new(move |_: ()| {
        if form.busy.get_untracked() {
            return;
        }
        let Some(says) = form.says() else { return };
        form.failed.set(None);
        form.busy.set(true);
        said.set(None);
        let of = form.of.get_untracked();
        leptos::task::spawn_local(async move {
            let id = of
                .as_ref()
                .map_or_else(|| new.get_value(), |c| c.id.clone());
            let got = match account.server() {
                Ok((supa, s)) => match &of {
                    Some(_) => supa.component_save(&s, &id, &says).await,
                    None => supa.component_add(&s, &id, &says).await,
                },
                Err(code) => Err(code),
            };
            if let Err(code) = got {
                form.failed.set(Some(code.as_str().into()));
                form.busy.set(false);
                return;
            }
            if of.as_ref().is_none_or(Component::added) {
                let sent: Result<(), String> = send_photo(id).await;
                if let Err(code) = sent {
                    let name = says.name;
                    said.set(Some((Notice::WithoutPhoto { name, code }, None)));
                }
            }
            read(true).await;
            form.busy.set(false);
            form.open.set(false);
        });
    });
    let undo = Callback::new(move |n: u32| {
        removed.update(|l| l.retain(|(_, t)| *t != n));
        said.update(|s| {
            if s.as_ref().is_some_and(|(_, t)| *t == Some(n)) {
                *s = None;
            }
        });
    });
    let remove = Callback::new(move |c: Component| {
        form.open.set(false);
        turn.update_value(|n| *n += 1);
        let n = turn.get_value();
        removed.update(|l| l.push((c.id.clone(), n)));
        said.set(Some((
            Notice::Removed {
                name: c.name.clone(),
            },
            Some(n),
        )));
        after_undo(
            move || removed.with_untracked(|l| l.iter().any(|(_, t)| *t == n)),
            move || {
                leptos::task::spawn_local(async move {
                    let got = match account.server() {
                        Ok((supa, s)) => supa.component_remove(&s, &c.id).await,
                        Err(code) => Err(code),
                    };
                    let mine =
                        said.with_untracked(|s| s.as_ref().is_some_and(|(_, t)| *t == Some(n)));
                    match got {
                        Ok(()) => {
                            if mine {
                                said.set(None);
                            }
                            read(true).await;
                        }
                        Err(code) => said.set(Some((
                            Notice::NotRemoved {
                                name: c.name,
                                code: code.as_str().into(),
                            },
                            None,
                        ))),
                    }
                    removed.update(|l| l.retain(|(_, t)| *t != n));
                });
            },
        );
    });

    // Without the ones just removed.
    let all_shown = Signal::derive(move || {
        let mut s = all.state.get();
        if let Load::Ready(l) = &mut s {
            removed.with(|r| {
                l.components
                    .retain(|c| !r.iter().any(|(id, _)| *id == c.id))
            });
        }
        s
    });
    let actions = move |managing: bool, on_back: Callback<()>| ComponentsActions {
        manage: Callback::new(move |_| open.set(Some(true))),
        edit: Callback::new(move |c| form.start(Some(c))),
        add: Callback::new(move |_| {
            new.set_value(new_id());
            form.start(None);
        }),
        undo,
        on_retry: Callback::new(move |_| {
            let list = if managing { all } else { members };
            list.state.set(Load::Loading);
            load(managing);
        }),
        on_back,
    };
    let quiet: Signal<Said> = Signal::stored(None);
    let public = move |phone: bool| {
        view! {
            <ComponentsScreen state=members.state managing=false phone=phone
                offline=Signal::derive(move || offline.get() || members.old.get()) read_at=members.read_at look=look
                thumbs=thumbs said=quiet actions=actions(false, Callback::new(move |_| open.set(None))) />
        }
        .into_any()
    };
    let managing = move |phone: bool, tabs: bool, on_back: Callback<()>| {
        let waits = Signal::derive(move || offline.get() || all.old.get());
        view! {
            <ComponentsScreen state=all_shown managing=true phone=phone tabs=tabs offline=waits read_at=all.read_at
                look=look thumbs=thumbs said=Signal::from(said) actions=actions(true, on_back) />
            <ComponentWindow form=form state=all_shown offline=waits thumbs=thumbs on_save=save on_remove=remove />
        }
        .into_any()
    };
    PublicList {
        open,
        screen: Callback::new(move |phone| {
            view! {
                {move || if open.get() == Some(true) {
                    managing(phone, false, Callback::new(move |_| open.set(Some(false))))
                } else {
                    public(phone)
                }}
            }
            .into_any()
        }),
        managing: Callback::new(move |phone| {
            managing(
                phone,
                true,
                Callback::new(move |_| page.set(Page::Inventory)),
            )
        }),
        forget: Callback::new(move |_| {
            members.forget();
            all.forget();
            removed.set(Vec::new());
            said.set(None);
            form.open.set(false);
            open.set(None);
        }),
    }
}
