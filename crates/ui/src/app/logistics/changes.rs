//! What can be undone in Logistics: writing off, adding more, removing an item or an empty
//! category, merging categories. Each shows at once, and is sent when its 6 seconds are over, or before
//! something else is saved.

use super::super::Nav;
use crate::screens::logistics_inventory::InventoryState;
use crate::screens::logistics_notice::{Notice, Said};
use crate::shared::undo::after_undo;
use leptos::prelude::*;
use std::future::Future;
use std::pin::Pin;
use wameedh_core::ErrorCode;
use wameedh_supa::logistics::{Event, Happened, Inventory, ItemDraft};

#[derive(Debug, Clone, PartialEq, Eq)]
enum Change {
    WriteOff {
        item: String,
        name: String,
        n: u32,
        why: String,
    },
    AddMore {
        item: String,
        name: String,
        n: u32,
    },
    Remove {
        item: String,
        name: String,
    },
    Merge {
        category: String,
        name: String,
        into: String,
    },
    RemoveCategory {
        category: String,
        name: String,
    },
}

/// The inventory as it will be.
fn apply(inv: &mut Inventory, c: &Change) {
    match c {
        Change::WriteOff { item, n, .. } => {
            if let Some(i) = inv.items.iter_mut().find(|i| i.id == *item) {
                i.total = i.total.saturating_sub(*n).max(i.lent);
            }
        }
        Change::AddMore { item, n, .. } => {
            if let Some(i) = inv.items.iter_mut().find(|i| i.id == *item) {
                i.total += n;
            }
        }
        Change::Remove { item, .. } => inv.items.retain(|i| i.id != *item),
        Change::Merge { category, into, .. } => {
            for i in &mut inv.items {
                if i.category.as_ref() == Some(category) {
                    i.category = Some(into.clone());
                }
            }
            inv.categories.retain(|c| c.id != *category);
        }
        Change::RemoveCategory { category, .. } => inv.categories.retain(|c| c.id != *category),
    }
}

/// One that waits for its Undo to be over, or for the database.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Waiting {
    turn: u32,
    change: Change,
    sent: bool,
}

#[derive(Clone, Copy)]
pub struct Changes {
    pub shown: Signal<InventoryState>,
    pub said: RwSignal<Said>,
    pub undo: Callback<u32>,
    pub merge: Callback<(String, String)>,
    pub remove_category: Callback<String>,
    /// The loans' presses that were undone, by their id.
    pub undone: RwSignal<Vec<String>>,
    /// What was lent, taken back or pardoned, by its turn: saved already, undone by asking.
    moves: RwSignal<Vec<(u32, String)>>,
    waiting: RwSignal<Vec<Waiting>>,
    turn: StoredValue<u32>,
    nav: Nav,
    read: Callback<(), Pin<Box<dyn Future<Output = ()>>>>,
}

/// An item's own changes, made on its page and in its form.
impl Changes {
    /// Its name, and how many of it are in the cabinet.
    fn now(&self, item: &str) -> Option<(String, u32)> {
        self.shown.with_untracked(|s| match s {
            InventoryState::Ready(inv) => inv.item(item).map(|i| (i.name.clone(), i.in_cabinet())),
            _ => None,
        })
    }

    pub fn write_off(&self, item: &str, n: u32, why: String) {
        let Some((name, here)) = self.now(item) else {
            return;
        };
        let left = here.saturating_sub(n);
        let item = item.to_string();
        self.propose(
            Change::WriteOff {
                item: item.clone(),
                name: name.clone(),
                n,
                why,
            },
            Notice::WrittenOff {
                item,
                name,
                n,
                left,
            },
        );
    }

    pub fn add_more(&self, item: String, n: u32) {
        let Some((name, here)) = self.now(&item) else {
            return;
        };
        let said = Notice::Added {
            item: item.clone(),
            name: name.clone(),
            n,
            here: here + n,
        };
        self.propose(Change::AddMore { item, name, n }, said);
    }

    pub fn remove(&self, item: String, name: String) {
        let said = Notice::Removed { name: name.clone() };
        self.propose(Change::Remove { item, name }, said);
    }

    /// The history with what was just written off or added on top.
    pub fn with_waiting(&self, item: &str, mut l: Vec<Event>) -> Vec<Event> {
        let by = self
            .nav
            .account
            .profile
            .with(|p| p.as_ref().map(|p| p.full_name.clone()));
        self.waiting.with(|w| {
            for w in w {
                let of_it = match &w.change {
                    Change::WriteOff {
                        item: of, n, why, ..
                    } => Some((of, Happened::WrittenOff, n, Some(why.clone()))),
                    Change::AddMore { item: of, n, .. } => Some((of, Happened::Added, n, None)),
                    _ => None,
                };
                if let Some((of, kind, n, note)) = of_it
                    && of == item
                {
                    l.insert(
                        0,
                        Event {
                            kind,
                            n: *n,
                            was: None,
                            who: None,
                            note,
                            by: by.clone(),
                            on: crate::screens::tickets::today(),
                            file: None,
                            of: None,
                        },
                    );
                }
            }
        });
        l
    }

    /// Something of the loans was saved: said, with its Undo for as long as the others.
    pub fn moved(&self, notice: Notice, mv: String) {
        self.turn.update_value(|n| *n += 1);
        let turn = self.turn.get_value();
        self.moves.update(|l| l.push((turn, mv)));
        self.said.set(Some((notice, Some(turn))));
        let said = self.said;
        after_undo(
            move || said.with_untracked(|s| s.as_ref().is_some_and(|(_, t)| *t == Some(turn))),
            move || said.set(None),
        );
    }

    /// Reads it all again.
    pub async fn reread(self) {
        self.read.run(()).await;
    }

    async fn undo_move(self, mv: String) {
        let who = || {
            let s = self.nav.account.session;
            s.with_untracked(|s| s.as_ref().map(|s| s.user.id.clone()))
        };
        let was = who();
        let got = match self.nav.account.server() {
            Ok((supa, s)) => supa.undo_loan(&s, &mv).await,
            Err(code) => Err(code),
        };
        if who() != was {
            return;
        }
        match got {
            Ok(()) => self.undone.update(|l| l.push(mv)),
            Err(code) => {
                let code = code.as_str().to_string();
                self.said.set(Some((Notice::NotUndone { code }, None)));
            }
        }
        self.read.run(()).await;
    }

    fn propose(&self, change: Change, notice: Notice) {
        self.turn.update_value(|n| *n += 1);
        let turn = self.turn.get_value();
        self.waiting.update(|l| {
            l.push(Waiting {
                turn,
                change,
                sent: false,
            })
        });
        self.said.set(Some((notice, Some(turn))));
        let me = *self;
        after_undo(
            move || me.is_waiting(turn),
            move || leptos::task::spawn_local(async move { me.send(turn).await }),
        );
    }

    fn is_waiting(&self, turn: u32) -> bool {
        self.waiting
            .with_untracked(|l| l.iter().any(|w| w.turn == turn && !w.sent))
    }

    /// Sends what still waits, before something else is saved over it.
    pub async fn send_all(self) {
        let turns: Vec<u32> = self
            .waiting
            .with_untracked(|l| l.iter().filter(|w| !w.sent).map(|w| w.turn).collect());
        for turn in turns {
            self.send(turn).await;
        }
    }

    async fn send(self, turn: u32) {
        let Some(change) = self
            .waiting
            .try_update(|l| {
                let w = l.iter_mut().find(|w| w.turn == turn && !w.sent)?;
                w.sent = true;
                Some(w.change.clone())
            })
            .flatten()
        else {
            return;
        };
        // Its Undo is over.
        self.said.update(|s| {
            if s.as_ref().is_some_and(|(_, t)| *t == Some(turn)) {
                *s = None;
            }
        });
        let got = match self.nav.account.server() {
            Ok((supa, s)) => match &change {
                Change::WriteOff { item, n, why, .. } => {
                    supa.write_off_item(&s, item, *n, why).await
                }
                Change::AddMore { item, n, .. } => {
                    let more = ItemDraft {
                        total: Some(*n),
                        ..Default::default()
                    };
                    supa.add_to_item(&s, item, &more).await
                }
                Change::Remove { item, .. } => supa.remove_item(&s, item).await,
                Change::Merge { category, into, .. } => {
                    supa.merge_item_category(&s, category, into).await
                }
                Change::RemoveCategory { category, .. } => {
                    supa.remove_item_category(&s, category).await
                }
            },
            Err(code) => Err(code),
        };
        // Another account by now: nothing of this is its own.
        if !self
            .waiting
            .with_untracked(|l| l.iter().any(|w| w.turn == turn))
        {
            return;
        }
        if let Err(code) = got {
            self.said.set(Some((not_done(change, code), None)));
        }
        self.read.run(()).await;
        self.waiting.update(|l| l.retain(|w| w.turn != turn));
    }

    /// Another account is here.
    pub fn forget(&self) {
        self.waiting.set(Vec::new());
        self.moves.set(Vec::new());
        self.undone.set(Vec::new());
        self.said.set(None);
    }
}

fn not_done(change: Change, code: ErrorCode) -> Notice {
    let code = code.as_str().to_string();
    match change {
        Change::WriteOff { item, name, .. } => Notice::NotWrittenOff { item, name, code },
        Change::AddMore { item, name, .. } => Notice::NotAdded { item, name, code },
        Change::Remove { name, .. } | Change::RemoveCategory { name, .. } => {
            Notice::NotRemoved { name, code }
        }
        Change::Merge { name, .. } => Notice::NotMerged { name, code },
    }
}

pub fn start<F: Future<Output = ()> + 'static>(
    nav: Nav,
    state: RwSignal<InventoryState>,
    read: impl Fn() -> F + Send + Sync + 'static,
) -> Changes {
    let waiting = RwSignal::new(Vec::<Waiting>::new());
    let said = RwSignal::new(None);
    let shown = Memo::new(move |_| {
        let mut now = state.get();
        if let InventoryState::Ready(inv) = &mut now {
            waiting.with(|l| l.iter().for_each(|w| apply(inv, &w.change)));
        }
        now
    });
    let changes = Changes {
        shown: shown.into(),
        said,
        undo: Callback::new(|_| ()),
        undone: RwSignal::new(Vec::new()),
        moves: RwSignal::new(Vec::new()),
        // Set just below: they need the rest.
        merge: Callback::new(|_| ()),
        remove_category: Callback::new(|_| ()),
        waiting,
        turn: StoredValue::new(0),
        nav,
        read: Callback::new(move |_| Box::pin(read()) as Pin<Box<dyn Future<Output = ()>>>),
    };
    let named = move |id: &str| {
        shown.with_untracked(|s| match s {
            InventoryState::Ready(inv) => {
                let c = inv.categories.iter().find(|c| c.id == id)?;
                Some((c.name.clone(), inv.count_in(id)))
            }
            _ => None,
        })
    };
    Changes {
        undo: Callback::new(move |turn: u32| {
            waiting.update(|l| l.retain(|w| w.turn != turn || w.sent));
            said.set(None);
            let mv = changes
                .moves
                .try_update(|l| {
                    let at = l.iter().position(|(t, _)| *t == turn)?;
                    Some(l.remove(at).1)
                })
                .flatten();
            if let Some(mv) = mv {
                leptos::task::spawn_local(changes.undo_move(mv));
            }
        }),
        merge: Callback::new(move |(category, into): (String, String)| {
            let (Some((name, n)), Some((to, m))) = (named(&category), named(&into)) else {
                return;
            };
            changes.propose(
                Change::Merge {
                    category,
                    name,
                    into,
                },
                Notice::Merged { into: to, n: n + m },
            );
        }),
        remove_category: Callback::new(move |category: String| {
            let Some((name, _)) = named(&category) else {
                return;
            };
            let said = Notice::CategoryRemoved { name: name.clone() };
            changes.propose(Change::RemoveCategory { category, name }, said);
        }),
        ..changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::{Category, Item};

    fn inventory() -> Inventory {
        let c = |id: &str| Category {
            id: id.into(),
            code: id.into(),
            name: id.into(),
        };
        let i = |id: &str, category: &str, total, lent| Item {
            id: id.into(),
            category: Some(category.into()),
            total,
            lent,
            ..Default::default()
        };
        Inventory {
            categories: vec![c("a"), c("b"), c("e")],
            items: vec![i("1", "a", 15, 3), i("2", "b", 1, 0)],
            ..Default::default()
        }
    }

    #[test]
    fn what_waits_shows_as_done() {
        let mut inv = inventory();
        let off = |n| Change::WriteOff {
            item: "1".into(),
            name: String::new(),
            n,
            why: String::new(),
        };
        apply(&mut inv, &off(1));
        apply(&mut inv, &off(2));
        assert_eq!((inv.items[0].total, inv.items[0].in_cabinet()), (12, 9));
        apply(&mut inv, &off(50));
        assert_eq!(inv.items[0].in_cabinet(), 0, "never fewer than are lent");
        let more = Change::AddMore {
            item: "1".into(),
            name: String::new(),
            n: 4,
        };
        apply(&mut inv, &more);
        assert_eq!((inv.items[0].total, inv.items[0].in_cabinet()), (7, 4));
        apply(
            &mut inv,
            &Change::Merge {
                category: "b".into(),
                name: String::new(),
                into: "a".into(),
            },
        );
        assert_eq!((inv.count_in("a"), inv.categories.len()), (2, 2));
        apply(
            &mut inv,
            &Change::RemoveCategory {
                category: "e".into(),
                name: String::new(),
            },
        );
        apply(
            &mut inv,
            &Change::Remove {
                item: "2".into(),
                name: String::new(),
            },
        );
        assert_eq!((inv.items.len(), inv.categories.len()), (1, 1));
    }
}
