//! The public components (P9.11): the list members see in Club, and the page where it is
//! changed, opened from there or from Logistics. The list is the inventory as it stands.

use super::super::{Nav, Screen};
use super::Page;
use crate::prefs;
use crate::screens::audience::unfinished;
use crate::screens::components::{
    ComponentForm, ComponentWindow, ComponentsActions, ComponentsScreen, ComponentsState,
    ComponentsWho, Look, Pick,
};
use crate::screens::logistics_notice::{Notice, Said};
use crate::screens::logistics_public::OnPublicList;
use crate::screens::logistics_words::new_id;
use crate::screens::media::Thumbs;
use crate::screens::shell::TabId;
use crate::screens::workshop_editor::AudienceForm;
use crate::shared::drive::send_percent;
use crate::shared::kept::{keep, kept, time_now};
use crate::shared::leaving::{LeaveQuestion, Leaving};
use crate::shared::load::Load;
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::audience::AudienceRule;
use wameedh_supa::components::{Component, Components};

/// Debug only: whoever signs in sees the public components.
#[cfg(debug_assertions)]
#[derive(Clone, Copy)]
pub struct SeesComponents;

#[derive(Clone, Copy)]
pub struct PublicList {
    /// The page in Club: `Some(true)` is where it is changed.
    pub open: RwSignal<Option<bool>>,
    pub screen: Screen,
    /// Where it is changed, in Logistics.
    pub managing: Screen,
    /// The switch on an item.
    pub of_item: OnPublicList,
    /// There is something on it for this person: the way in, in Me and in Ctrl K.
    pub seen: Signal<bool>,
    /// Opened from Me, where its Back comes again.
    pub from_me: Callback<()>,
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

/// `picked` is the item open beside the inventory.
pub fn start(
    nav: Nav,
    page: RwSignal<Page>,
    picked: RwSignal<Option<String>>,
    thumbs: Thumbs,
    catalogue: RwSignal<wameedh_supa::people::Catalogue>,
) -> PublicList {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        tab,
        ui,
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
    // How many switches were saved: a list asked for before one is older than it.
    let switched = StoredValue::new(0u32);
    let read = move |managing: bool| async move {
        let list = if managing { all } else { members };
        let before = switched.get_value();
        let (supa, s) = match account.server() {
            Ok(x) => x,
            Err(code) => return list.state.set(Err(code).into()),
        };
        let part = if managing { "all" } else { "public" };
        let key = format!("wameedh.components.{part}.{}", s.user.id);
        let got = supa.public_components(&s, managing).await;
        if !still(&s.user.id) || (managing && switched.get_value() != before) {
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

    // Who sees the list, or one component of it.
    let audience = AudienceForm::new();
    let who_open = RwSignal::new(false);
    let who_of = RwSignal::new(None::<Component>);
    let who_was = RwSignal::new(AudienceRule::default());
    let who_changed = Signal::derive(move || audience.rule.with(|r| who_was.with(|w| r != w)));
    let same = |r: &AudienceRule| r.see.mode == "same";
    let open_who = move |of: Option<Component>| {
        let rule = match &of {
            Some(c) => c.who.clone().unwrap_or_else(|| {
                let mut r = AudienceRule::default();
                r.see.mode = "same".into();
                r
            }),
            None => all
                .state
                .with_untracked(|s| match s {
                    Load::Ready(l) => l.who.clone(),
                    _ => None,
                })
                .unwrap_or_default(),
        };
        who_was.set(rule.clone());
        audience.rule.set(rule);
        audience.count.set(None);
        audience.failed.set(None);
        form.open.set(false);
        who_of.set(of);
        who_open.set(true);
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(subs) = supa.audience_subjects(&s).await {
                audience.subjects.set(subs);
            }
        });
    };
    // Its window comes back as it was left, whichever way the page closed.
    Effect::new(move |was: Option<bool>| {
        let now = who_open.get();
        if was == Some(true) && !now && who_of.with_untracked(Option::is_some) {
            who_of.set(None);
            if shows.get_untracked() == Some(true) {
                form.open.set(true);
            }
        }
        now
    });
    Effect::new(move |_| {
        if shows.get() != Some(true) {
            who_open.set(false);
        }
    });
    // Counted again as the rule changes; the last answer for the rule shown wins.
    Effect::new(move |_| {
        let rule = audience.rule.get();
        if !who_open.get() || same(&rule) || unfinished(&rule).is_some() {
            return;
        }
        leptos::task::spawn_local(async move {
            let Ok((supa, s)) = account.server() else {
                return;
            };
            if let Ok(c) = supa.audience_count(&s, &rule).await
                && audience.rule.with_untracked(|r| *r == rule)
            {
                audience.count.set(Some(c));
            }
        });
    });
    let save_who = Callback::new(move |_: ()| {
        let rule = audience.rule.get_untracked();
        if audience.saving.get_untracked() || unfinished(&rule).is_some() {
            return;
        }
        audience.saving.set(true);
        audience.failed.set(None);
        leptos::task::spawn_local(async move {
            let of = who_of.get_untracked();
            let id = of.as_ref().map(|c| c.id.clone());
            let sent = (!same(&rule)).then(|| rule.clone());
            let got = match account.server() {
                Ok((supa, s)) => {
                    supa.components_who_save(&s, id.as_deref(), sent.as_ref())
                        .await
                }
                Err(code) => Err(code),
            };
            match got {
                Ok(()) => {
                    form.of.update(|o| {
                        if let Some(c) = o.as_mut().filter(|c| Some(&c.id) == id.as_ref()) {
                            c.who = sent;
                        }
                    });
                    read(true).await;
                    who_was.set(rule);
                    audience.saving.set(false);
                    who_open.set(false);
                }
                Err(code) => {
                    audience.failed.set(Some(code.as_str().into()));
                    audience.saving.set(false);
                }
            }
        });
    });
    let who_page = move |phone: bool| {
        let leaving = Leaving::page(who_open, who_changed, audience.saving.into());
        let of = who_of.get_untracked();
        let words =
            move |k: &'static str| Signal::derive(move || crate::i18n::t(ui.lang.get(), k, None));
        view! {
                <ComponentsWho of=of.map(|c| c.name) audience=audience catalogue=catalogue phone=phone
                    on_back=leaving.close() on_save=save_who />
                <LeaveQuestion leaving=leaving title=words("rce-leave") stay=words("rce-stay") />
        }
        .into_any()
    };

    // The way in: asked when somebody signs in, and each time Me opens.
    let seen = RwSignal::new(false);
    let back_to_me = RwSignal::new(false);
    Effect::new(move |was: Option<Option<String>>| {
        let now = who();
        let on_me = tab.get() == TabId::Me || pc_section.get() == "me";
        let new = was.as_ref() != Some(&now);
        if new {
            seen.set(false);
        }
        if let Some(me) = now.clone().filter(|_| new || on_me) {
            leptos::task::spawn_local(async move {
                let Ok((supa, s)) = account.server() else {
                    return;
                };
                if let Ok(sees) = supa.sees_components(&s).await
                    && still(&me)
                {
                    seen.set(sees);
                }
            });
        }
        now
    });
    // Debug only: Me with its Components row (`#me-full`).
    #[cfg(debug_assertions)]
    if use_context::<SeesComponents>().is_some() {
        request_animation_frame(move || seen.set(true));
    }
    // Gone somewhere else by the menu: Back doesn't lead to Me any more.
    Effect::new(move |_| {
        let there = if pc.get() {
            pc_section.with(|s| *s == "club")
        } else {
            tab.get() == TabId::Club
        };
        if !there {
            back_to_me.set(false);
        }
    });
    let from_me = Callback::new(move |_: ()| {
        back_to_me.set(true);
        if pc.get_untracked() {
            pc_section.set("club");
        } else {
            tab.set(TabId::Club);
        }
        open.set(Some(false));
    });
    let leave_public = Callback::new(move |_: ()| {
        open.set(None);
        if back_to_me.get_untracked() {
            back_to_me.set(false);
            if pc.get_untracked() {
                pc_section.set("me");
            } else {
                tab.set(TabId::Me);
            }
        }
    });

    // The switch on an item. What was asked for shows until the database has it.
    let switching = RwSignal::new(Vec::<(String, bool)>::new());
    let not_switched = RwSignal::new(None::<(String, String)>);
    let may = Memo::new(move |_| account.powers.with(|p| p.get("components").edit));
    let looked_at = Memo::new(move |_| match page.get() {
        Page::Item(id) => Some(id),
        Page::Inventory => picked.get(),
        _ => None,
    });
    Effect::new(move |_| {
        let id = looked_at.get();
        not_switched.update(|f| {
            if f.as_ref().is_some_and(|(of, _)| Some(of) != id.as_ref()) {
                *f = None;
            }
        });
        let Some(id) = id.filter(|_| may.get() && !offline.get() && who().is_some()) else {
            return;
        };
        // Opened as a page it is read again; picked in the list, only when it isn't known yet.
        let known = all
            .state
            .with_untracked(|s| matches!(s, Load::Ready(l) if l.get(&id).is_some()));
        if !known || matches!(page.get_untracked(), Page::Item(_)) {
            load(true);
        }
    });
    let asked = move |id: &str| {
        switching.with_untracked(|l| l.iter().find(|(of, _)| of == id).map(|(_, now)| *now))
    };
    // From the list as it is now, so what others wrote about it stays.
    let switch = move |id: String, now: bool| async move {
        let (supa, s) = account.server()?;
        let mut list = supa.public_components(&s, true).await?;
        let c = list
            .components
            .iter_mut()
            .find(|c| c.id == id)
            .ok_or(ErrorCode::D500)?;
        supa.component_save(&s, &id, &c.saying(now)).await?;
        c.hidden = !now;
        switched.update_value(|n| *n += 1);
        if still(&s.user.id) {
            keep(&format!("wameedh.components.all.{}", s.user.id), &list);
            all.read_at.set(time_now());
            all.old.set(false);
            all.state.set(Load::Ready(list));
            if members
                .state
                .with_untracked(|s| matches!(s, Load::Ready(_)))
            {
                load(false);
            }
        }
        Ok::<(), ErrorCode>(())
    };
    let of_item = OnPublicList {
        shown: Callback::new(move |id: String| {
            if !may.get() {
                return None;
            }
            let wants = switching.with(|l| l.iter().find(|(of, _)| *of == id).map(|(_, now)| *now));
            all.state.with(|s| match s {
                Load::Ready(l) => l.get(&id).map(|c| wants.unwrap_or(!c.hidden)),
                _ => None,
            })
        }),
        set: Callback::new(move |(id, now): (String, bool)| {
            not_switched.set(None);
            let busy = asked(&id).is_some();
            switching.update(|l| {
                l.retain(|(of, _)| *of != id);
                l.push((id.clone(), now));
            });
            if busy {
                return;
            }
            leptos::task::spawn_local(async move {
                // Pressed again meanwhile, the last one is what counts.
                while let Some(now) = asked(&id) {
                    let got = switch(id.clone(), now).await;
                    if let Err(code) = &got {
                        not_switched.set(Some((id.clone(), code.as_str().into())));
                    }
                    if got.is_err() || asked(&id) == Some(now) {
                        switching.update(|l| l.retain(|(of, _)| *of != id));
                    }
                }
            });
        }),
        failed: Callback::new(move |id: String| {
            not_switched.with(|f| f.clone().filter(|(of, _)| *of == id).map(|(_, code)| code))
        }),
    };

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
        who: Callback::new(move |_| open_who(None)),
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
                thumbs=thumbs said=quiet actions=actions(false, leave_public) />
        }
        .into_any()
    };
    let managing = move |phone: bool, tabs: bool, on_back: Callback<()>| {
        let waits = Signal::derive(move || offline.get() || all.old.get());
        view! {
            <Show when=move || !who_open.get() fallback=move || who_page(phone)>
            <ComponentsScreen state=all_shown managing=true phone=phone tabs=tabs offline=waits read_at=all.read_at
                look=look thumbs=thumbs said=Signal::from(said) actions=actions(true, on_back) />
            </Show>
            <ComponentWindow form=form state=all_shown offline=waits thumbs=thumbs on_save=save on_remove=remove
                on_who=Callback::new(move |c| open_who(Some(c))) />
        }
        .into_any()
    };
    PublicList {
        open,
        of_item,
        seen: seen.into(),
        from_me,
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
            switching.set(Vec::new());
            not_switched.set(None);
            said.set(None);
            form.open.set(false);
            who_open.set(false);
            seen.set(false);
            back_to_me.set(false);
            open.set(None);
        }),
    }
}
