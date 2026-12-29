//! Who can open tickets to whom (P7.13), opened from People: reading the rules and saving them.

use super::{Nav, Route, Screen};
use crate::screens::ticket_rules::{RulesState, TicketRules, Ticks};
use crate::shared::load::Load;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub open: Callback<()>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        route,
        ..
    } = nav;
    let state = RwSignal::new(RulesState::Loading);
    let ticks = Ticks::new();
    let load = move || {
        state.set(RulesState::Loading);
        account.read(state, async move |supa, s| supa.ticket_rules(&s).await);
    };
    Effect::new(move |_| {
        state.with(|s| {
            if let Load::Ready(r) = s {
                ticks.fill(r);
            }
        });
    });
    let open = Callback::new(move |_: ()| {
        ticks.open.set(None);
        ticks.saved.set(false);
        route.set(Route::TicketRules);
        load();
    });
    let save = Callback::new(move |_: ()| {
        if ticks.saving.get_untracked() {
            return;
        }
        ticks.saving.set(true);
        ticks.failed.set(None);
        ticks.saved.set(false);
        let (targets, rules) = ticks.written();
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.save_ticket_rules(&s, &targets, &rules).await,
                Err(code) => Err(code),
            };
            ticks.saving.set(false);
            match got {
                Err(code) => ticks.failed.set(Some(code.as_str().into())),
                Ok(()) => {
                    state.update(|s| {
                        if let Load::Ready(r) = s {
                            r.targets = targets;
                            r.rules = rules;
                        }
                    });
                    ticks.saved.set(true);
                }
            }
        });
    });
    let screen = move |phone: bool| {
        view! {
            <TicketRules state=state ticks=ticks phone=phone offline=offline on_save=save
                on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| route.set(Route::Tabs)) />
        }
    };
    Section {
        open,
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
