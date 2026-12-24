//! Official papers (P7.07): reading them, the year and the paper open, and the device's copy.

use super::{Nav, Screen};
use crate::screens::papers::{Look, OfficialPapers, PapersState};
use crate::screens::shell::Tool;
use crate::shared::kept::{kept, shown_or_kept};
use leptos::prelude::*;
use wameedh_core::date::Day;
use wameedh_supa::papers::Papers;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    /// The paper open now, for its address.
    pub paper_open: RwSignal<Option<String>>,
    /// Opens one, or closes what is open.
    pub open_paper: Callback<Option<String>>,
    pub papers_screen: Screen,
}

pub fn start(nav: Nav, today: Day) -> Section {
    let Nav {
        account,
        offline,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let state = RwSignal::new(PapersState::Loading);
    let loaded_at = RwSignal::new(None::<String>);
    let look = Look::new(today);
    // An address's paper, until the papers are read and tell which list it is in.
    let coming = RwSignal::new(None::<String>);
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let load = move || {
        let Some(id) = untrack(user) else {
            return;
        };
        // What is shown stays while a newer copy is read.
        if !state.with_untracked(|b| matches!(b, PapersState::Ready(_))) {
            state.set(PapersState::Loading);
        }
        leptos::task::spawn_local(async move {
            let got = match account.server() {
                Ok((supa, s)) => supa.papers(&s).await,
                Err(code) => Err(code),
            };
            // Another account signed in meanwhile.
            if untrack(user).as_ref() != Some(&id) {
                return;
            }
            let key = format!("wameedh.papers.{id}");
            let from_device = got.is_err();
            let shown = shown_or_kept(got, &key);
            loaded_at.set(
                from_device
                    .then(|| kept::<Papers>(&key).map(|k| k.1))
                    .flatten(),
            );
            state.set(shown);
        });
    };
    Effect::new(move |was: Option<Option<String>>| {
        let who = user();
        if was.is_some_and(|w| w != who) {
            state.set(PapersState::Loading);
            look.clear(today);
        }
        let open = pc_section.get() == "papers" || phone_tool.get() == Some(Tool::OfficialPapers);
        if open && who.is_some() {
            load();
        }
        who
    });
    Effect::new(move |_| {
        if let Some(id) = coming.get()
            && state.with(|b| matches!(b, PapersState::Ready(_)))
        {
            coming.set(None);
            state.with_untracked(|b| {
                if let PapersState::Ready(b) = b {
                    look.land(b, &id);
                }
            });
        }
    });
    let open_paper = Callback::new(move |id: Option<String>| {
        look.picked.set(id.clone());
        coming.set(id);
    });
    let papers_screen = move |phone: bool| {
        view! {
            <OfficialPapers state=state look=look today=today phone=phone offline=offline
                loaded_at=loaded_at
                on_retry=Callback::new(move |_| load())
                on_back=Callback::new(move |_| phone_tool.set(None)) />
        }
    };
    Section {
        paper_open: look.picked,
        open_paper,
        papers_screen: Callback::new(move |phone| papers_screen(phone).into_any()),
    }
}
