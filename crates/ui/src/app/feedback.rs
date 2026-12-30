//! Feedback answers (P4.12), a tab of Certificates: read each time it is come back to, with
//! the copy the device keeps.

use super::{Nav, Screen, certificates};
use crate::screens::certificates_all::Tabs;
use crate::screens::feedback_answers::{AnswersLook, FeedbackAnswers};
use crate::screens::shell::{TabId, Tool};
use crate::shared::kept::kept;
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_supa::feedback::AllFeedback;

const KEY: &str = "feedback";

pub fn start(nav: Nav, certificates: certificates::Section) -> Screen {
    let Nav {
        account,
        offline,
        pc,
        pc_section,
        phone_tool,
        tab,
        ..
    } = nav;
    let tabs: Tabs = certificates.tabs;
    let state = RwSignal::new(Load::<AllFeedback>::Loading);
    let look = AnswersLook::new();
    let user = move || {
        account
            .session
            .with(|s| s.as_ref().map(|s| s.user.id.clone()))
    };
    let load = move || {
        account.read_kept(
            state,
            KEY.into(),
            || true,
            async |supa, s| supa.all_feedback(&s).await,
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
        let here = if pc.get() {
            pc_section.get() == "certificates"
        } else {
            tab.get() == TabId::Manage && phone_tool.get() == Some(Tool::Certificates)
        };
        (
            here && tabs.which() == "feedback"
                && certificates.open.with(Option::is_none)
                && user().is_some(),
            offline.get(),
        )
    });
    Effect::new(move |_| {
        if shown.get().0 {
            untrack(load);
        }
    });
    let loaded_at = Signal::derive(move || {
        state.track();
        let me = user()?;
        kept::<AllFeedback>(&format!("wameedh.{KEY}.{me}")).map(|k| k.1)
    });
    Screen::new(move |phone| {
        view! {
            <FeedbackAnswers state=state look=look offline=offline loaded_at=loaded_at
                tabs=move || tabs.row() phone=phone
                on_retry=Callback::new(move |()| {
                    state.set(Load::Loading);
                    load();
                })
                on_back=Callback::new(move |()| phone_tool.set(None)) />
        }
        .into_any()
    })
}
