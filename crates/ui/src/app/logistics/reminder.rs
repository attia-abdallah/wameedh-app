//! "Write a reminder" on a borrower's page (P9.07, 337:39140): the dialog that sends somebody a
//! notification (P0.31, 242:112870), with what they have and when it was due already written.

use super::super::Nav;
use super::changes::Changes;
use crate::screens::logistics_borrower::reminder_words;
use crate::screens::logistics_notice::Notice;
use crate::screens::notify::{NotifyState, SendNotification};
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::loans::Loan;
use wameedh_supa::notify::Draft;

#[derive(Clone, Copy)]
pub struct Reminder {
    /// The loan it is about, while it is written.
    pub of: RwSignal<Option<Loan>>,
    open: RwSignal<bool>,
    state: RwSignal<NotifyState>,
    pub write: Callback<Loan>,
    send: Callback<Draft>,
    lang: RwSignal<Lang>,
}

pub fn start(nav: Nav, changes: Changes) -> Reminder {
    let account = nav.account;
    let lang = nav.ui.lang;
    let of = RwSignal::new(None::<Loan>);
    let open = RwSignal::new(false);
    let state = RwSignal::new(NotifyState::Editing);
    // Closed in any way: what was written goes.
    Effect::new(move |_| {
        if !open.get() && of.with_untracked(Option::is_some) {
            of.set(None);
        }
    });
    let write = Callback::new(move |loan: Loan| {
        state.set(NotifyState::Editing);
        of.set(Some(loan));
        open.set(true);
    });
    let send = Callback::new(move |draft: Draft| {
        let Some(loan) = of.get_untracked() else {
            return;
        };
        state.set(NotifyState::Sending);
        leptos::task::spawn_local(async move {
            let still = move |id: &str| {
                of.try_with_untracked(|l| l.as_ref().is_some_and(|l| l.id == id)) == Some(true)
            };
            let got = match account.server() {
                Ok((supa, s)) => match supa.remind_borrower(&s, &loan.id, &draft).await {
                    // Whoever has no notifications on a device gets it by email too (R93).
                    Ok(sent) => supa
                        .notify_email(&s, &sent.batch, lang.get_untracked().tag())
                        .await
                        .map_err(|code| NotifyState::EmailNotSent {
                            n: sent.sent,
                            code: code.as_str().into(),
                        }),
                    Err(code) => Err(NotifyState::NotSent(code.as_str().into())),
                },
                Err(code) => Err(NotifyState::NotSent(code.as_str().into())),
            };
            if !still(&loan.id) {
                return;
            }
            match got {
                Ok(()) => {
                    open.set(false);
                    changes
                        .said
                        .set(Some((Notice::Reminded { who: loan.name }, None)));
                }
                Err(failed) => state.set(failed),
            }
        });
    });
    Reminder {
        of,
        open,
        state,
        write,
        send,
        lang,
    }
}

impl Reminder {
    pub fn view(self) -> impl IntoView {
        move || {
            self.of.get().map(|loan| {
                let today = crate::screens::tickets::today();
                let draft = reminder_words(self.lang.get_untracked(), &loan, &today);
                view! {
                    <SendNotification to=loan.name.clone() count=Signal::stored(1u32) state=self.state
                        phone=false on_send=self.send dialog=self.open initial=draft
                        on_back=Callback::new(move |_| self.open.set(false)) />
                }
            })
        }
    }
}
