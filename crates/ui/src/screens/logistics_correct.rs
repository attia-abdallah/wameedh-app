//! Correct a take back from its line in the history (P9.06, 1200:203367): how many of each
//! really came back. The rest is out again, for as long as the pieces are in the cabinet
//! (1200:203513). The first line stays; the correction is one of its own.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::loans::{Count, Lines, Move, Moved};

use super::logistics_inventory::{InventoryState, with_n};
use super::logistics_lend::{ItemLine, Tried, form_page, with_code, wrong};
use super::logistics_many::count;
use super::logistics_words::{capital, day, inside, list_of, sentences, within};
use crate::app::Ui;
use crate::controls::{Button, ButtonKind};
use crate::i18n::t;
use crate::screens::media::Thumbs;
use crate::screens::unlock::first_name;

/// Whether some of what it marked still counts as back.
pub fn correctable(m: &Moved) -> bool {
    m.kind == Move::Back && m.mv.is_some() && m.items.iter().any(|i| i.now.unwrap_or(0) > 0)
}

/// An item of the take back, and how many really came back.
#[derive(Clone)]
struct Line {
    of: Count,
    n: RwSignal<String>,
}

impl Line {
    fn now(&self) -> u32 {
        self.of.now.unwrap_or(0)
    }
    fn can(&self) -> u32 {
        self.of.can.unwrap_or(0).min(self.now())
    }
    /// How many are out again.
    fn less(&self) -> u32 {
        self.now().saturating_sub(count(self.n))
    }
}

#[derive(Clone, Copy)]
pub struct CorrectForm {
    pub open: RwSignal<bool>,
    pub of: RwSignal<Option<Moved>>,
    lines: RwSignal<Vec<Line>>,
    pub busy: RwSignal<bool>,
    /// The error's code.
    pub failed: RwSignal<Option<String>>,
    pub sent: Tried<Lines>,
    owner: StoredValue<Option<Owner>>,
}

impl CorrectForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            of: RwSignal::new(None),
            lines: RwSignal::new(vec![]),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            sent: Tried::new(),
            owner: StoredValue::new(Owner::current()),
        }
    }

    pub fn start(&self, m: Moved) {
        self.busy.set(false);
        self.failed.set(None);
        self.sent.forget();
        self.fill(m);
        self.open.set(true);
    }

    pub fn forget(&self) {
        self.open.set(false);
        self.of.set(None);
        self.lines.set(vec![]);
        self.sent.forget();
    }

    fn fill(&self, m: Moved) {
        let make = || {
            let left = m.items.iter().filter(|i| i.now.unwrap_or(0) > 0);
            left.map(|i| Line {
                of: i.clone(),
                n: RwSignal::new(i.now.unwrap_or(0).to_string()),
            })
            .collect()
        };
        self.lines.set(match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        });
        self.of.set(Some(m));
    }

    /// Fewer can be corrected than the page read, as the database just said.
    pub fn now(&self, short: &Lines) {
        let Some(mut m) = self.of.get_untracked() else {
            return;
        };
        let was = self.lines.get_untracked();
        for i in &mut m.items {
            if let Some((_, n)) = short.iter().find(|(id, _)| *id == i.item) {
                i.can = Some(*n);
            }
        }
        self.fill(m);
        self.lines.with_untracked(|l| {
            for (l, w) in l.iter().zip(&was) {
                let n = untrack(|| count(w.n)).max(l.now() - l.can());
                l.n.set(n.to_string());
            }
        });
    }

    /// Says this many really came back, for the debug pages.
    #[cfg(debug_assertions)]
    pub fn pick(&self, n: u32) {
        self.lines
            .with_untracked(|l| l.iter().for_each(|l| l.n.set(n.to_string())));
    }

    /// How many are out again in all.
    pub fn total(&self) -> u32 {
        self.lines.with(|l| l.iter().map(Line::less).sum())
    }

    /// How many of each really came back, for those that change.
    pub fn sends(&self) -> Lines {
        untrack(|| {
            self.lines.with(|l| {
                l.iter()
                    .filter(|l| l.less() > 0)
                    .map(|l| (l.of.item.clone(), count(l.n)))
                    .collect()
            })
        })
    }
}

impl Default for CorrectForm {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub fn CorrectView(
    form: CorrectForm,
    /// For the photos.
    #[prop(into)]
    state: Signal<InventoryState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] today: String,
    thumbs: Thumbs,
    on_go: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    // "Amina Belkacem, Sun 6 Dec. Marked by Ayoub"
    let which = move || {
        let lang = ui.lang.get();
        let m = form.of.get()?;
        let on = day(lang, &m.on, &today.get_value());
        let line = match m.who {
            Some(who) => format!("{who}{}{on}", super::logistics_inventory::comma(lang)),
            None => capital(&on),
        };
        let by = m.by.map(|by| {
            let mut a = FluentArgs::new();
            a.set("by", first_name(&by));
            t(lang, "ln-marked-by", Some(&a))
        });
        Some(
            view! { <p class="t-caption ln-lent lg-own">{sentences(std::iter::once(line).chain(by))}</p> },
        )
    };
    let row = move |l: Line| {
        let photo = state.with_untracked(|s| match s {
            InventoryState::Ready(inv) => inv.item(&l.of.item).and_then(|i| i.photo.clone()),
            _ => None,
        });
        let (marked, can, least) = (l.now(), l.can(), l.now() - l.can());
        let capped = RwSignal::new(false);
        let n = l.n;
        let line = Signal::derive(move || {
            let lang = ui.lang.get();
            match can {
                0 => t(lang, "ln-cant-correct", None),
                c if c < marked => with_n(lang, "ln-only-correct", c),
                _ => with_n(lang, "ln-marked", marked),
            }
        });
        view! {
            <ItemLine item=l.of.item name=l.of.name photo=photo thumbs=thumbs line=line n=n from=least
                most=Signal::stored(Some(marked)) capped=capped fixed=can == 0 />
        }
    };
    // "1 Ultrasonic sensor is with Amina Belkacem again."
    let again = move || {
        let lang = ui.lang.get();
        let back = form.lines.with(|l| {
            l.iter()
                .map(|l| (l.of.name.clone(), l.less()))
                .filter(|(_, n)| *n > 0)
                .collect::<Vec<_>>()
        });
        let who = form.of.with(|m| m.as_ref().and_then(|m| m.who.clone()));
        let words = who.filter(|_| !back.is_empty()).map(|who| {
            let mut a = FluentArgs::new();
            a.set("n", back.iter().map(|b| b.1).sum::<u32>());
            a.set("items", inside(lang, list_of(lang, &back)));
            a.set("who", within(lang, &who));
            t(lang, "ln-with-again", Some(&a))
        });
        view! { <p class="t-caption ln-status" role="status">{words}</p> }
    };
    let body = view! {
        {move || form.failed.get().map(|c| wrong(with_code(ui.lang.get(), "ln-not-saved", &c)))}
        {which}
        {move || form.lines.get().into_iter().map(row).collect_view()}
        {again}
    }
    .into_any();
    let close = Callback::new(move |_: ()| form.open.set(false));
    let main = move || {
        let off = Signal::derive(move || offline.get() || form.total() == 0);
        view! { <Button label=tr("ln-correct") busy=form.busy disabled=off on_click=on_go /> }
    };
    let actions = ViewFn::from(move || {
        view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
            {main()}
        }
    });
    let foot = ViewFn::from(move || view! { <div class="lg-foot lg-foot-wide">{main()}</div> });
    form_page(
        phone,
        form.open,
        tr("ln-correct-title"),
        close,
        body,
        actions,
        foot,
    )
}
