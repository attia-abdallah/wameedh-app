//! The audit log (P0.39).

use super::people;
use super::{Nav, Screen};
use crate::screens::audit::{AuditLog, AuditState};
use crate::screens::shell::Tool;
use leptos::prelude::*;

/// What the other sections use of it.
#[derive(Clone, Copy)]
pub struct Section {
    pub audit_screen: Screen,
}

pub fn start(nav: Nav, people: people::Section) -> Section {
    let Nav {
        account,
        pc_section,
        phone_tool,
        ..
    } = nav;
    let people::Section { catalogue, .. } = people;
    let audit_state = RwSignal::new(AuditState::Loading);
    let load_audit = move || {
        audit_state.set(AuditState::Loading);
        leptos::task::spawn_local(async move {
            let (Some(supa), Some(s)) = (crate::session::supa(), account.session.get_untracked())
            else {
                audit_state.set(AuditState::Error("D-503".into()));
                return;
            };
            if catalogue.with_untracked(|c| c.powers.is_empty())
                && let Ok(c) = supa.power_catalogue(&s).await
            {
                catalogue.set(c);
            }
            match supa.audit_entries(&s).await {
                Ok(list) => audit_state.set(AuditState::Ready(list)),
                Err(code) => audit_state.set(AuditState::Error(code.as_str().into())),
            }
        });
    };
    // Opening the Audit log, from the sidebar, the Manage tab or Ctrl K, loads it.
    Effect::new(move |_| {
        if pc_section.get() == "audit" || phone_tool.get() == Some(Tool::AuditLog) {
            load_audit();
        }
    });
    let audit_screen = move |phone: bool| {
        view! {
            <AuditLog state=audit_state catalogue=catalogue phone=phone
                                            on_retry=Callback::new(move |_| load_audit())
                                            on_back=Callback::new(move |_| if phone { phone_tool.set(None) } else { pc_section.set("settings") }) />
        }
    };
    Section {
        audit_screen: Callback::new(move |phone| audit_screen(phone).into_any()),
    }
}
