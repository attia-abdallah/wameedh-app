//! Where the app is: the language, the route, the tab or sidebar section, the open tool.

use super::Route;
use super::Ui;
use crate::screens::log_in::offline_signal;
use crate::screens::shell::{TabId, Tool, Who, use_pc, use_sidebar};
use crate::session::Account;
use leptos::prelude::*;

/// Where the app is, shared by every section.
#[derive(Clone, Copy)]
pub struct Nav {
    pub account: Account,
    /// Unread notes, for the bell; Inbox (P2.14) keeps it.
    pub inbox: RwSignal<u32>,
    pub manage_tools: Signal<Vec<crate::screens::shell::Tool>>,
    pub offline: Signal<bool>,
    pub pc: Signal<bool>,
    pub pc_section: RwSignal<&'static str>,
    pub phone_tool: RwSignal<Option<crate::screens::shell::Tool>>,
    pub route: RwSignal<Route>,
    pub sidebar: RwSignal<bool>,
    pub tab: RwSignal<crate::screens::shell::TabId>,
    pub to_inbox: Callback<()>,
    pub to_tabs: Callback<()>,
    pub ui: Ui,
    pub who: Signal<crate::screens::shell::Who>,
}

pub fn start(account: Account, start_on_me: bool, offline_sample: bool) -> Nav {
    let ui = expect_context::<Ui>();
    let pc = use_pc();
    let sidebar = use_sidebar();
    let route = RwSignal::new(Route::Tabs);
    let offline = if offline_sample {
        Signal::stored(true)
    } else {
        offline_signal()
    };
    let tab = RwSignal::new(if start_on_me {
        TabId::Me
    } else {
        TabId::Workshops
    });
    let pc_section = RwSignal::new(if start_on_me { "me" } else { "workshops" });
    // The phone's Manage tab shows for anyone holding a power (the app admin holds all).
    let who = Signal::derive(move || {
        if account.signed_in() && account.powers.with(|p| p.any()) {
            Who::PowerHolder
        } else if account.signed_in() {
            Who::Account
        } else {
            Who::Visitor
        }
    });
    let phone_tool = RwSignal::new(None::<Tool>);
    let to_inbox = Callback::new(move |_| route.set(Route::Inbox));
    let to_tabs = Callback::new(move |_| route.set(Route::Tabs));
    let manage_tools =
        Signal::derive(move || crate::screens::shell::Tool::for_powers(&account.powers.get()));
    Nav {
        account,
        inbox: RwSignal::new(0),
        manage_tools,
        offline,
        pc,
        pc_section,
        phone_tool,
        route,
        sidebar,
        tab,
        to_inbox,
        to_tabs,
        ui,
        who,
    }
}
