//! The reader's own badges and stars (P8.01), from Me: read, with the device's copy.

use super::{Nav, Route, Screen};
use crate::screens::certificates_confirm::with_n;
use crate::screens::my_badges::{MyBadgesPage, MyBadgesState};
use crate::screens::shell::TabId;
use crate::shared::kept::kept;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_supa::badges::{Had, MyBadges};

const KEY: &str = "my-badges";

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// "5 badges", for Me's row; none yet and it says so.
    pub line: Signal<Option<String>>,
    pub open: Callback<()>,
    pub screen: Screen,
}

pub fn start(nav: Nav) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        route,
        tab,
        ui,
        ..
    } = nav;
    let state = RwSignal::new(MyBadgesState::Loading);
    let shown = RwSignal::new(None::<(Had, bool)>);
    let who = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let load = move || {
        account.read_kept(
            state,
            KEY.into(),
            || true,
            async |supa, s| supa.my_badges(&s).await,
        );
    };
    // Read when someone signs in, each time Me opens, and when the page does.
    Effect::new(move |was: Option<Option<String>>| {
        let now = who();
        let on =
            tab.get() == TabId::Me || pc_section.get() == "me" || route.get() == Route::MyBadges;
        let other = was.as_ref() != Some(&now);
        if other && was.is_some() {
            state.set(Load::Loading);
            shown.set(None);
        }
        if now.is_some() && (other || on) {
            untrack(load);
        }
        now
    });
    let loaded_at = Signal::derive(move || {
        state.track();
        let me = who()?;
        kept::<MyBadges>(&format!("wameedh.{KEY}.{me}")).map(|k| k.1)
    });
    let screen = move |phone: bool| {
        view! {
            <MyBadgesPage state=state shown=shown offline=offline loaded_at=loaded_at
                this_year=js_sys::Date::new_0().get_full_year() as i32 phone=phone
                on_back=Callback::new(move |()| route.set(Route::Tabs))
                on_retry=Callback::new(move |()| {
                    state.set(Load::Loading);
                    load();
                }) />
        }
    };
    Section {
        line: Signal::derive(move || {
            let n = state.with(|s| match s {
                Load::Ready(b) => b.badges.len(),
                _ => 0,
            });
            (n > 0).then(|| with_n(ui.lang.get(), "bdg-me-line", n))
        }),
        open: Callback::new(move |()| {
            shown.set(None);
            route.set(Route::MyBadges);
        }),
        screen: Callback::new(move |phone| screen(phone).into_any()),
    }
}
