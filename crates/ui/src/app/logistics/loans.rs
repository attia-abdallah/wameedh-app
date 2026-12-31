//! Loans in Logistics (P9.04 to P9.07): what is out and what happened, a borrower's page,
//! lending, taking back, pardoning, and linking someone to their account. Each is saved when
//! its button is pressed; its Undo asks the database to put it back.

use super::super::Nav;
use super::Page;
use super::changes::Changes;
use crate::screens::logistics_back::{BackForm, Told, told};
use crate::screens::logistics_borrower::{BorrowerActions, BorrowerState, LinkForm};
use crate::screens::logistics_correct::CorrectForm;
use crate::screens::logistics_group::GroupForm;
use crate::screens::logistics_lend::LendForm;
use crate::screens::logistics_loans::{LoansState, MovesState};
use crate::screens::logistics_notice::Notice;
use crate::screens::ticket_form::Started;
use crate::shared::kept::{keep, kept, time_now};
use crate::shared::load::Load;
use leptos::prelude::*;
use wameedh_core::ErrorCode;
use wameedh_supa::loans::{BackLine, Found, Lines, Loan, Loans, NotMoved};

#[derive(Clone, Copy)]
pub struct Section {
    pub list: RwSignal<LoansState>,
    pub moves: RwSignal<MovesState>,
    /// "" is what is out, "history" what happened.
    pub show: RwSignal<String>,
    pub words: RwSignal<String>,
    pub read_at: RwSignal<String>,
    /// What shows is the copy kept on the device.
    pub old: RwSignal<bool>,
    /// Of the page that is open.
    pub borrower: Signal<BorrowerState>,
    pub receipt: RwSignal<bool>,
    pub lend: LendForm,
    pub back: BackForm,
    pub link: LinkForm,
    /// Edit the group.
    pub group: GroupForm,
    pub edits: Signal<bool>,
    pub pardons: Signal<bool>,
    /// Lend an item, or start with nothing.
    pub open_lend: Callback<Option<String>>,
    /// Take back a loan, or one item of it.
    pub open_back: Callback<(String, Option<String>)>,
    /// Correct a take back.
    pub correct: CorrectForm,
    pub send_correct: Callback<()>,
    pub send_lend: Callback<()>,
    pub send_back: Callback<()>,
    pub send_link: Callback<()>,
    pub send_group: Callback<()>,
    pub told: Callback<String, Option<String>>,
    pub on_borrower: BorrowerActions,
    /// Write a reminder about a late loan.
    pub reminder: super::reminder::Reminder,
    pub on_retry: Callback<()>,
    pub forget: Callback<()>,
}

/// Looks for people while someone types, a moment after the last key.
fn find(
    nav: Nav,
    open: RwSignal<bool>,
    words: RwSignal<String>,
    to: RwSignal<Option<Found>>,
    into: RwSignal<Option<Vec<Found>>>,
) {
    Effect::new(move |_| {
        let typed = words.get();
        if !open.get() || to.with_untracked(|f| f.as_ref().is_some_and(|f| f.name == typed)) {
            return;
        }
        if typed.trim().chars().count() < 2 {
            into.set(None);
            return;
        }
        set_timeout(
            move || {
                if words.get_untracked() != typed {
                    return;
                }
                leptos::task::spawn_local(async move {
                    let Ok((supa, s)) = nav.account.server() else {
                        return;
                    };
                    let got = supa.find_borrowers(&s, &typed).await;
                    if words.get_untracked() == typed {
                        // Without an answer, lending without an account still works.
                        into.set(Some(got.unwrap_or_default()));
                    }
                });
            },
            std::time::Duration::from_millis(250),
        );
    });
}

pub fn start(
    nav: Nav,
    changes: Changes,
    page: RwSignal<Page>,
    // Counts each time Logistics is read: the loans are read with it.
    tick: RwSignal<u32>,
    go: Callback<Page>,
    ticket: Callback<Started>,
) -> Section {
    let account = nav.account;
    let list = RwSignal::new(LoansState::Loading);
    let moves = RwSignal::new(MovesState::Loading);
    let show = RwSignal::new(String::new());
    let words = RwSignal::new(String::new());
    let read_at = RwSignal::new(String::new());
    let old = RwSignal::new(false);
    // Whose page it is with what it says: another one's never shows under it.
    let one = RwSignal::new((String::new(), BorrowerState::Loading));
    let receipt = RwSignal::new(false);
    let lend = LendForm::new();
    let back = BackForm::new();
    let correct = CorrectForm::new();
    let link = LinkForm::new();
    let group = GroupForm::new();
    let all_told = RwSignal::new(Vec::<Told>::new());
    let me = move || {
        account
            .session
            .with_untracked(|s| s.as_ref().map(|s| s.user.id.clone()))
    };

    let read_list = move || {
        leptos::task::spawn_local(async move {
            let who = me();
            let got = match account.server() {
                Ok((supa, s)) => supa.loans(&s).await,
                Err(code) => Err(code),
            };
            let (Some(who), now) = (who, me()) else {
                return;
            };
            if now.as_ref() != Some(&who) {
                return;
            }
            let key = format!("wameedh.loans.{who}");
            let there = list.with_untracked(|l| matches!(l, Load::Ready(_)));
            match got {
                Ok(l) => {
                    keep(&key, &l);
                    read_at.set(time_now());
                    old.set(false);
                    list.set(Load::Ready(l));
                }
                Err(ErrorCode::D503) if there => old.set(true),
                Err(ErrorCode::D503) => match kept::<Loans>(&key) {
                    Some((l, at)) => {
                        read_at.set(at);
                        old.set(true);
                        list.set(Load::Ready(l));
                    }
                    None => list.set(Load::Error(ErrorCode::D503.as_str().into())),
                },
                Err(code) => list.set(Load::Error(code.as_str().into())),
            }
        });
    };
    let read_moves = move || {
        leptos::task::spawn_local(async move {
            let who = me();
            let got = match account.server() {
                Ok((supa, s)) => supa.loans_history(&s).await,
                Err(code) => Err(code),
            };
            let there = moves.with_untracked(|l| matches!(l, Load::Ready(_)));
            if who.is_some() && me() == who && !(got.is_err() && there) {
                moves.set(got.into());
            }
        });
    };
    let read_one = move |id: String| {
        if one.with_untracked(|(of, _)| *of != id) {
            one.set((id.clone(), Load::Loading));
        }
        leptos::task::spawn_local(async move {
            let who = me();
            let got = match account.server() {
                Ok((supa, s)) => supa.borrower(&s, &id).await,
                Err(code) => Err(code),
            };
            if who.is_none() || me() != who {
                return;
            }
            one.update(|(of, b)| {
                if *of == id && !(got.is_err() && matches!(b, Load::Ready(_))) {
                    *b = got.into();
                }
            });
        });
    };
    Effect::new(move |_| {
        if tick.get() > 0 {
            read_list();
            if show.with_untracked(|s| s == "history") {
                read_moves();
            }
            if let Page::Borrower(id) = page.get_untracked() {
                read_one(id);
            }
        }
    });
    Effect::new(move |_| {
        if show.with(|s| s == "history") {
            read_moves();
        }
    });
    Effect::new(move |_| {
        receipt.set(false);
        if let Page::Borrower(id) = page.get() {
            read_one(id);
        }
    });
    find(nav, lend.open, lend.words, lend.to, lend.found);
    find(nav, link.open, link.words, link.to, link.found);
    for g in [lend.group, group] {
        find(nav, g.open, g.lead_words, g.lead, g.lead_found);
        find(nav, g.open, g.add_words, g.add, g.add_found);
    }

    let power = move |of: fn(&Loans) -> bool| {
        Signal::derive(move || list.with(|l| matches!(l, Load::Ready(l) if of(l))))
    };
    let (edits, pardons) = (power(|l| l.edits), power(|l| l.pardons));

    let start_lend = move |item: Option<String>, to: Option<Found>| {
        lend.start(item, to);
        leptos::task::spawn_local(async move {
            if let Ok((supa, s)) = account.server()
                && let Ok(l) = supa.loan_purposes(&s).await
            {
                // Without them, a reason can still be typed.
                lend.purposes.set(l);
            }
        });
    };
    let loan_of = move |id: &str| -> Option<Loan> {
        let on_page = one.with_untracked(|(_, b)| match b {
            Load::Ready(b) => b.loans.iter().find(|l| l.id == id).cloned(),
            _ => None,
        });
        on_page.or_else(|| {
            list.with_untracked(|l| match l {
                Load::Ready(l) => l.loans.iter().find(|l| l.id == id).cloned(),
                _ => None,
            })
        })
    };
    let open_back = Callback::new(move |(id, item): (String, Option<String>)| {
        let Some(l) = loan_of(&id) else { return };
        if edits.get_untracked() {
            back.start(l, item.as_deref());
        } else {
            go.run(Page::Borrower(l.borrower));
        }
    });

    let send_lend = Callback::new(move |_: ()| {
        if lend.busy.get_untracked() {
            return;
        }
        let Some(draft) = lend.draft() else { return };
        let mv = lend.sent.id(&draft);
        let who = lend.words.get_untracked();
        lend.busy.set(true);
        lend.failed.set(None);
        leptos::task::spawn_local(async move {
            let was = me();
            changes.send_all().await;
            let got = match account.server() {
                Ok((supa, s)) => supa.lend(&s, &mv, &draft).await,
                Err(code) => Err(code.into()),
            };
            if me() != was {
                return;
            }
            lend.busy.set(false);
            match got {
                Ok(_) => {
                    let n = draft.lines.iter().map(|l| l.1).sum();
                    lend.open.set(false);
                    changes.moved(Notice::Lent { n, who }, mv);
                }
                Err(NotMoved::Short(l)) => lend.lines.with_untracked(|lines| {
                    for p in lines {
                        let id = p.item.get_untracked();
                        if let Some((_, n)) = l.iter().find(|s| s.0 == id) {
                            p.short.set(Some(*n));
                        }
                    }
                }),
                Err(NotMoved::Error(code)) => lend.failed.set(Some(code.as_str().into())),
            }
            changes.reread().await;
        });
    });
    let send_back = Callback::new(move |_: ()| {
        if back.busy.get_untracked() {
            return;
        }
        let Some(loan) = back.loan.get_untracked() else {
            return;
        };
        let sends = back.sends();
        let mv = back.sent.id(&sends);
        let (pardoned, lines) = sends;
        back.busy.set(true);
        back.failed.set(None);
        back.fewer.set(false);
        leptos::task::spawn_local(async move {
            let was = me();
            changes.send_all().await;
            let got = match account.server() {
                Ok((supa, s)) if pardoned => {
                    let gone = lines.iter().map(|l| (l.item.clone(), l.gone)).collect();
                    let why = lines.first().map(|l| l.why.clone()).unwrap_or_default();
                    supa.pardon(&s, &mv, &loan.id, &gone, &why).await
                }
                Ok((supa, s)) => supa.take_back(&s, &mv, &loan.id, &lines).await,
                Err(code) => Err(code.into()),
            };
            if me() != was {
                return;
            }
            back.busy.set(false);
            match got {
                Ok(_) => {
                    let sum = |f: fn(&BackLine) -> u32| lines.iter().map(f).sum::<u32>();
                    let (n, broken, gone) = (sum(|l| l.n), sum(|l| l.broken), sum(|l| l.gone));
                    let out: u32 = loan.items.iter().map(|i| i.n).sum();
                    let left = out.saturating_sub(n + gone);
                    let who = loan.name;
                    let notice = if n == 0 {
                        Notice::Pardoned {
                            n: gone,
                            who: who.clone(),
                        }
                    } else {
                        Notice::TookBack {
                            n,
                            who: who.clone(),
                            left,
                            broken,
                            gone,
                        }
                    };
                    // Each pardoned one with its own reason, and all that came back.
                    let tell = |pardoned: bool, lines: Lines, why: String| Told {
                        mv: mv.clone(),
                        loan: loan.id.clone(),
                        who: who.clone(),
                        pardoned,
                        lines,
                        why,
                        on: crate::screens::tickets::today(),
                    };
                    let came = lines.iter().filter(|l| l.n > 0);
                    let came: Lines = came.map(|l| (l.item.clone(), l.n)).collect();
                    let went = lines.iter().filter(|l| l.gone > 0);
                    let went = went
                        .map(|l| tell(true, vec![(l.item.clone(), l.gone)], l.why.clone()))
                        .collect::<Vec<_>>();
                    let came = (!came.is_empty()).then(|| tell(false, came, String::new()));
                    all_told.update(|l| l.extend(came.into_iter().chain(went)));
                    back.open.set(false);
                    changes.moved(notice, mv);
                }
                Err(NotMoved::Short(l)) => back.now(&l),
                Err(NotMoved::Error(code)) => back.failed.set(Some(code.as_str().into())),
            }
            changes.reread().await;
        });
    });
    let send_correct = Callback::new(move |_: ()| {
        let sends = correct.sends();
        let Some(m) = correct.of.get_untracked() else {
            return;
        };
        let Some(of) = m.mv.filter(|_| !sends.is_empty()) else {
            return;
        };
        if correct.busy.get_untracked() {
            return;
        }
        let mv = correct.sent.id(&sends);
        let n = correct.total();
        correct.busy.set(true);
        correct.failed.set(None);
        leptos::task::spawn_local(async move {
            let was = me();
            changes.send_all().await;
            let got = match account.server() {
                Ok((supa, s)) => supa.correct_back(&s, &mv, &of, &sends).await,
                Err(code) => Err(code.into()),
            };
            if me() != was {
                return;
            }
            correct.busy.set(false);
            match got {
                Ok(_) => {
                    let who = m.who.unwrap_or_default();
                    correct.open.set(false);
                    changes.moved(Notice::Corrected { n, who }, mv);
                }
                Err(NotMoved::Short(l)) => correct.now(&l),
                Err(NotMoved::Error(code)) => correct.failed.set(Some(code.as_str().into())),
            }
            changes.reread().await;
        });
    });
    let send_link = Callback::new(move |_: ()| {
        let (Page::Borrower(from), Some(to)) = (page.get_untracked(), link.to.get_untracked())
        else {
            return;
        };
        let Some(person) = to.person.clone().filter(|_| !link.busy.get_untracked()) else {
            return;
        };
        link.busy.set(true);
        link.failed.set(None);
        leptos::task::spawn_local(async move {
            let was = me();
            let got = match account.server() {
                Ok((supa, s)) => supa.link_borrower(&s, &from, &person).await,
                Err(code) => Err(code),
            };
            if me() != was {
                return;
            }
            link.busy.set(false);
            match got {
                Ok(id) => {
                    link.open.set(false);
                    // Its number is gone from the page at once.
                    one.set((String::new(), Load::Loading));
                    if id == from {
                        read_one(id);
                    } else {
                        go.run(Page::Borrower(id));
                    }
                    changes
                        .said
                        .set(Some((Notice::Linked { who: to.name }, None)));
                    changes.reread().await;
                }
                Err(code) => link.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let send_group = Callback::new(move |_: ()| {
        let Page::Borrower(id) = page.get_untracked() else {
            return;
        };
        if group.busy.get_untracked() {
            return;
        }
        let name = crate::screens::logistics_form::tidy(&group.name.get_untracked());
        let members = group.members();
        group.busy.set(true);
        group.failed.set(None);
        leptos::task::spawn_local(async move {
            let was = me();
            let got = match account.server() {
                Ok((supa, s)) => supa.save_group(&s, &id, &name, &members).await,
                Err(code) => Err(code),
            };
            if me() != was {
                return;
            }
            group.busy.set(false);
            match got {
                Ok(()) => {
                    group.open.set(false);
                    changes.said.set(Some((Notice::GroupSaved, None)));
                    changes.reread().await;
                }
                Err(code) => group.failed.set(Some(code.as_str().into())),
            }
        });
    });
    let reminder = super::reminder::start(nav, changes);
    let on_retry = Callback::new(move |_: ()| {
        if show.with_untracked(|s| s == "history") {
            moves.set(Load::Loading);
            read_moves();
        }
        if list.with_untracked(|l| !matches!(l, Load::Ready(_))) {
            list.set(Load::Loading);
            read_list();
        }
    });
    let forget = Callback::new(move |_: ()| {
        reminder.of.set(None);
        for open in [lend.open, link.open, group.open, receipt, old] {
            open.set(false);
        }
        // Names and numbers typed or found belong to the last account.
        lend.start(None, None);
        lend.open.set(false);
        link.start();
        link.open.set(false);
        group.clear();
        back.forget();
        correct.forget();
        lend.purposes.set(vec![]);
        list.set(Load::Loading);
        moves.set(Load::Loading);
        one.set((String::new(), Load::Loading));
        show.set(String::new());
        words.set(String::new());
        all_told.set(vec![]);
    });
    Section {
        list,
        moves,
        show,
        words,
        read_at,
        old,
        borrower: Signal::derive(move || {
            let Page::Borrower(id) = page.get() else {
                return Load::Loading;
            };
            one.with(|(of, b)| if *of == id { b.clone() } else { Load::Loading })
        }),
        receipt,
        lend,
        back,
        link,
        group,
        edits,
        pardons,
        open_lend: Callback::new(move |item| start_lend(item, None)),
        open_back,
        correct,
        send_correct,
        send_lend,
        send_back,
        send_link,
        send_group,
        told: Callback::new(move |item: String| {
            let undone = changes.undone.get();
            let l: Vec<Told> = all_told
                .get()
                .into_iter()
                .filter(|t| !undone.contains(&t.mv))
                .collect();
            told(nav.ui.lang.get(), &l, &item)
        }),
        on_borrower: BorrowerActions {
            take_back: open_back,
            item: Callback::new(move |id| go.run(Page::Item(id))),
            lend: Callback::new(move |f| start_lend(None, Some(f))),
            link: Callback::new(move |_| link.start()),
            group: Callback::new(move |_| {
                one.with_untracked(|(_, b)| {
                    if let Load::Ready(b) = b {
                        group.edit(nav.ui.lang.get_untracked(), b);
                    }
                });
            }),
            remind: reminder.write,
            ticket,
            undo: changes.undo,
            on_retry: Callback::new(move |_| {
                if let Page::Borrower(id) = page.get_untracked() {
                    one.set((id.clone(), Load::Loading));
                    read_one(id);
                }
            }),
            on_back: Callback::new(move |_| go.run(Page::Loans)),
        },
        reminder,
        on_retry,
        forget,
    }
}
