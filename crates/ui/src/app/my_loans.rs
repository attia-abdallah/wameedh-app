//! My loans (P9.09), from Me: what someone holds from the club. Its row shows only when there
//! is something.

use super::logistics;
use super::{Nav, Route, Screen};
use crate::screens::my_loans::{MyLoansScreen, MyLoansState};
use crate::screens::shell::TabId;
use crate::shared::kept::shown_or_kept;
use crate::shared::load::Load;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// "3 loans", for Me's row; none and it has no row.
    pub line: Signal<Option<String>>,
    pub open: Callback<()>,
    pub screen: Screen,
}

pub fn start(nav: Nav, logistics: logistics::Section) -> Section {
    let Nav {
        account,
        pc,
        pc_section,
        route,
        tab,
        to_tabs,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(MyLoansState::Loading);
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
                Ok((supa, s)) => supa.my_loans(&s).await,
                Err(code) => Err(code),
            };
            // Another account since.
            if untrack(who).as_ref() != Some(&me) {
                return;
            }
            let new = shown_or_kept(got, &format!("wameedh.my-loans.{me}"));
            let ready = |s: &MyLoansState| matches!(s, Load::Ready(_));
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
                state.set(MyLoansState::Loading);
            }
            load();
        } else if on_me {
            load();
        }
        now
    });
    let open = Callback::new(move |_: ()| {
        load();
        route.set(Route::MyLoans);
    });
    let sees = Memo::new(move |_| {
        let p = account.powers.with(|p| p.get("inventory"));
        p.view || p.edit
    });
    // An item opens in Logistics; its Back comes here again.
    let back = Callback::new(move |_: ()| {
        if pc.get_untracked() {
            pc_section.set("me");
        } else {
            tab.set(TabId::Me);
        }
        set_timeout(move || open.run(()), std::time::Duration::ZERO);
    });
    let to_item = Callback::new(move |id: String| logistics.item_from.run((id, back)));
    let screen = move |phone: bool| {
        view! {
            <MyLoansScreen state=state phone=phone thumbs=logistics.thumbs today=crate::screens::tickets::today()
                on_item=Signal::derive(move || sees.get().then_some(to_item))
                on_retry=Callback::new(move |_| { state.set(MyLoansState::Loading); load() }) on_back=to_tabs />
        }
        .into_any()
    };
    Section {
        line: Signal::derive(move || {
            state.with(|s| match s {
                Load::Ready(l) => crate::screens::my_loans::count(ui.lang.get(), l),
                _ => None,
            })
        }),
        open,
        screen: Callback::new(screen),
    }
}
