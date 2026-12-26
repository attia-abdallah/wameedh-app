//! P9.05 Take back (section 336:39104, PC 1193:199230, phone 1193:200100): which items came
//! back, then how many of each, starting at all that is out; an item on its own starts there.
//! "Something happened" under an item says how many came back broken or won't come back.
//! Pardon (434:48228, R141, R143) is a step of the same dialog: how many of each won't come
//! back, and why. Drawn like Lend (`form_page`).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use wameedh_supa::loans::{BackLine, Lines, Loan, Out};

use super::logistics_form::tidy;
use super::logistics_inventory::{InventoryState, comma, with_n};
use super::logistics_lend::{ItemLine, Tried, form_page, with_code, wrong};
use super::logistics_many::{HowMany, count};
use super::logistics_pick::TickRow;
use super::logistics_words::{day, inside, list_of, of, own, sentences, to_whom, within};
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Checkbox, TextField};
use crate::i18n::t;
use crate::screens::media::Thumbs;

/// The database keeps a note of at most this many letters.
const NOTE: usize = 200;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Which items came back.
    Tick,
    /// How many of each.
    Count,
    /// What won't come back.
    Pardon,
}

/// One item of the loan, and what happened to it.
#[derive(Clone)]
pub struct BackItem {
    pub out: Out,
    pub on: RwSignal<bool>,
    /// How many came back fine: all of them to start with.
    pub fine: RwSignal<String>,
    /// How many can have, once the broken and the gone are out.
    room: RwSignal<u32>,
    pub broken: RwSignal<String>,
    pub gone: RwSignal<String>,
    pub why: RwSignal<String>,
    /// Something happened: it is asked what.
    pub more: RwSignal<bool>,
    /// How many are pardoned, in the step for it.
    pub pardon: RwSignal<String>,
}

impl BackItem {
    fn new(out: Out) -> Self {
        let none = || RwSignal::new("0".to_string());
        let n = out.n;
        Self {
            out,
            on: RwSignal::new(false),
            fine: RwSignal::new(n.to_string()),
            room: RwSignal::new(n),
            broken: none(),
            gone: none(),
            why: RwSignal::new(String::new()),
            more: RwSignal::new(false),
            pardon: none(),
        }
    }

    /// Broken or gone, some are no longer fine: what stays out doesn't change by itself.
    fn happened(&self, was: (u32, u32), now: (u32, u32)) {
        let fine = untrack(|| count(self.fine));
        let left = self.out.n.saturating_sub(fine + was.0 + was.1);
        let room = self.out.n.saturating_sub(now.0 + now.1);
        self.fine.set(room.saturating_sub(left).to_string());
        self.room.set(room);
    }
}

#[derive(Clone, Copy)]
pub struct BackForm {
    pub open: RwSignal<bool>,
    pub loan: RwSignal<Option<Loan>>,
    pub items: RwSignal<Vec<BackItem>>,
    pub step: RwSignal<Step>,
    /// The step it opened with: one item has nothing to tick.
    first: RwSignal<Step>,
    /// Why they are pardoned.
    pub why: RwSignal<String>,
    pub busy: RwSignal<bool>,
    /// The error's code.
    pub failed: RwSignal<Option<String>>,
    /// Someone else took some back meanwhile.
    pub fewer: RwSignal<bool>,
    pub sent: Tried<(bool, Vec<BackLine>)>,
    /// Where it was made: its numbers live as long as it does, not as long as the button that
    /// opened it.
    owner: StoredValue<Option<Owner>>,
}

impl BackForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            loan: RwSignal::new(None),
            items: RwSignal::new(vec![]),
            step: RwSignal::new(Step::Tick),
            first: RwSignal::new(Step::Tick),
            why: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            fewer: RwSignal::new(false),
            sent: Tried::new(),
            owner: StoredValue::new(Owner::current()),
        }
    }

    /// `item` is the one to take back, or None to choose among them.
    pub fn start(&self, loan: Loan, item: Option<&str>) {
        self.why.set(String::new());
        self.busy.set(false);
        self.failed.set(None);
        self.fewer.set(false);
        self.sent.forget();
        let one = item
            .map(str::to_string)
            .or_else(|| match loan.items.as_slice() {
                [i] => Some(i.item.clone()),
                _ => None,
            });
        self.fill(loan);
        let step = if one.is_some() {
            Step::Count
        } else {
            Step::Tick
        };
        self.items.with_untracked(|l| {
            for i in l.iter().filter(|i| one.as_ref() == Some(&i.out.item)) {
                i.on.set(true);
            }
        });
        self.first.set(step);
        self.step.set(step);
        self.open.set(true);
    }

    pub fn forget(&self) {
        self.open.set(false);
        self.loan.set(None);
        self.items.set(vec![]);
        self.why.set(String::new());
        self.sent.forget();
    }

    fn fill(&self, loan: Loan) {
        let make = || {
            let items = loan.items.iter().cloned().map(BackItem::new);
            let items: Vec<_> = items.collect();
            for i in &items {
                let i = i.clone();
                Effect::new(move |was: Option<(u32, u32)>| {
                    let now = (count(i.broken), count(i.gone));
                    if let Some(was) = was.filter(|w| *w != now) {
                        i.happened(was, now);
                    }
                    now
                });
            }
            items
        };
        let items = match self.owner.get_value() {
            Some(o) => o.with(make),
            None => make(),
        };
        self.items.set(items);
        self.loan.set(Some(loan));
    }

    /// What they really still have, as the database just said; what was picked stays while it
    /// can.
    pub fn now(&self, short: &Lines) {
        let Some(mut loan) = self.loan.get_untracked() else {
            return;
        };
        let was = self.items.get_untracked();
        for i in &mut loan.items {
            if let Some((_, n)) = short.iter().find(|(id, _)| *id == i.item) {
                i.n = *n;
            }
        }
        loan.items.retain(|i| i.n > 0);
        self.fill(loan);
        let mut any = false;
        self.items.with_untracked(|l| {
            for i in l {
                let Some(w) = was.iter().find(|w| w.out.item == i.out.item) else {
                    continue;
                };
                let (ticked, n) = (w.on.get_untracked(), i.out.n);
                any |= ticked;
                i.on.set(ticked);
                i.more.set(w.more.get_untracked());
                i.why.set(w.why.get_untracked());
                let mut room = n;
                let mut keep = |from: RwSignal<String>| {
                    let k = untrack(|| count(from)).min(room);
                    room -= k;
                    k.to_string()
                };
                // Its own numbers come first: what is fine gets the rest.
                let (gone, broken) = (keep(w.gone), keep(w.broken));
                i.room.set(room);
                i.fine.set(untrack(|| count(w.fine)).min(room).to_string());
                i.gone.set(gone);
                i.broken.set(broken);
                let pardon = untrack(|| count(w.pardon)).min(n);
                i.pardon.set(pardon.to_string());
            }
        });
        // Everything that was ticked is back already.
        if !any && self.step.get_untracked() == Step::Count {
            self.first.set(Step::Tick);
            self.step.set(Step::Tick);
        }
        self.failed.set(None);
        self.fewer.set(true);
    }

    /// How many come back, the broken ones too, and how many are pardoned.
    pub fn totals(&self) -> (u32, u32) {
        let pardons = self.step.get() == Step::Pardon;
        self.items.with(|l| {
            l.iter().fold((0, 0), |(back, gone), i| {
                if pardons {
                    (back, gone + count(i.pardon))
                } else if i.on.get() {
                    (back + count(i.fine) + count(i.broken), gone + count(i.gone))
                } else {
                    (back, gone)
                }
            })
        })
    }

    /// What to send: whether it is a pardon alone, and what happened to each item.
    pub fn sends(&self) -> (bool, Vec<BackLine>) {
        untrack(|| {
            let pardons = self.step.get() == Step::Pardon;
            let line = |i: &BackItem| {
                let item = i.out.item.clone();
                if pardons {
                    let why = tidy(&self.why.get());
                    let gone = count(i.pardon);
                    return Some(BackLine {
                        item,
                        gone,
                        why,
                        ..Default::default()
                    })
                    .filter(|l| l.gone > 0);
                }
                let broken = count(i.broken);
                Some(BackLine {
                    item,
                    n: count(i.fine) + broken,
                    broken,
                    gone: count(i.gone),
                    why: tidy(&i.why.get()),
                })
                .filter(|l| i.on.get() && l.n + l.gone > 0)
            };
            (pardons, self.items.get().iter().filter_map(line).collect())
        })
    }
}

impl Default for BackForm {
    fn default() -> Self {
        Self::new()
    }
}

#[component]
pub fn BackView(
    form: BackForm,
    /// Its totals, to say what leaves the stock.
    #[prop(into)]
    state: Signal<InventoryState>,
    /// May pardon (R141).
    #[prop(into)]
    pardons: Signal<bool>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] today: String,
    thumbs: Thumbs,
    on_go: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let name = move || {
        form.loan
            .with(|l| l.as_ref().map_or(String::new(), |l| l.name.clone()))
    };
    let with_who = move |key: &str, add: &dyn Fn(&mut FluentArgs)| {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("who", within(lang, &name()));
        add(&mut a);
        t(lang, key, Some(&a))
    };
    let long = move |s: RwSignal<String>| {
        Signal::derive(move || {
            let n = s.with(|s| s.trim().chars().count());
            (n > NOTE).then(|| with_n(ui.lang.get(), "itf-too-long", NOTE as u32))
        })
    };
    let why_long = long(form.why);

    let lent = move || {
        let lang = ui.lang.get();
        form.loan.with(|l| {
            let l = l.as_ref()?;
            let mut a = FluentArgs::new();
            a.set("day", day(lang, &l.since, &today.get_value()));
            let key = match &l.purpose {
                Some(p) => {
                    a.set("what", p.clone());
                    "ln-lent-on-for"
                }
                None => "ln-lent-on",
            };
            Some(view! { <p class="t-caption ln-lent">{t(lang, key, Some(&a))}</p> })
        })
    };

    let all = RwSignal::new(false);
    // Every one ticked is all of them, however they were ticked.
    Effect::new(move |_| {
        let every = form
            .items
            .with(|l| !l.is_empty() && l.iter().all(|i| i.on.get()));
        if all.get_untracked() != every {
            all.set(every);
        }
    });
    let tick_all = Callback::new(move |now: bool| {
        form.items
            .with_untracked(|l| l.iter().for_each(|i| i.on.set(now)));
    });
    let tick = move || {
        view! {
            <div class="ln-picks">
                <div class="ln-pick" on:change=move |_| tick_all.run(all.get_untracked())>
                    <Checkbox checked=all label=tr("xp-all") />
                    <span class="t-body-strong ln-pick-all" on:click=move |_| tick_all.run(!all.get_untracked())>{tr("xp-all")}</span>
                </div>
                {move || form.items.get().into_iter().map(|i| {
                    let line = Signal::derive(move || with_n(ui.lang.get(), "ln-n-lent", i.out.n));
                    view! { <TickRow on=i.on item=i.out.item name=i.out.name photo=i.out.photo thumbs=thumbs line=line /> }
                }).collect_view()}
            </div>
        }
    };

    let counted = move |i: BackItem| {
        let has = i.out.n;
        let more = i.more;
        // They live with the numbers they say something of.
        let capped = RwSignal::new(false);
        let line = Signal::derive(move || {
            let key = match (capped.get(), more.get()) {
                (true, _) => "ln-only-lent",
                (_, true) => "ln-fine-of",
                _ => "ln-n-lent",
            };
            with_n(ui.lang.get(), key, has)
        });
        let id = StoredValue::new(i.out.item.clone());
        let named = StoredValue::new(i.out.name.clone());
        let ask = move |_| {
            more.set(true);
            // The link is gone: what it opened takes its place for the keyboard.
            let of = format!("[id='ln-more-{}'] :is(button, input)", id.get_value());
            request_animation_frame(move || {
                let first = document().query_selector(&of).ok().flatten();
                if let Some(e) = first.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                    let _ = e.focus();
                }
            });
        };
        let labelled = move |key: &'static str| {
            Signal::derive(move || {
                let lang = ui.lang.get();
                format!("{}{}{}", named.get_value(), comma(lang), t(lang, key, None))
            })
        };
        let other = move |key: &'static str, n: RwSignal<String>, beside: RwSignal<String>| {
            let most = Signal::derive(move || Some(has.saturating_sub(count(beside))));
            let full = RwSignal::new(false);
            view! {
                <div class="ln-line ln-line-more">
                    <span class="ln-line-text t-body">{tr(key)}</span>
                    <div class="ln-many"><HowMany label=labelled(key) n=n from=0 most=most capped=full /></div>
                </div>
            }
        };
        let why = i.why;
        let why_long = long(why);
        let (broken, gone) = (i.broken, i.gone);
        let happened = move || {
            more.get().then(|| view! {
                <div class="ln-happened" id=format!("ln-more-{}", id.get_value())>
                    {other("ln-broken-back", broken, gone)}
                    {move || pardons.get().then(|| other("ln-gone", gone, broken))}
                    <TextField label=tr("ln-what-happened") value=why error=why_long autocomplete="off" />
                </div>
            })
        };
        let link = ViewFn::from(move || {
            (!more.get()).then(|| view! {
                <button type="button" class="ln-ask t-label-regular" aria-label=labelled("ln-happened") on:click=ask>{tr("ln-happened")}</button>
            })
        });
        let room = i.room;
        view! {
            <ItemLine item=i.out.item name=i.out.name photo=i.out.photo thumbs=thumbs
                line=line strong=capped n=i.fine from=0 most=Signal::derive(move || Some(room.get())) capped=capped under=link />
            {happened}
        }
    };
    let ticked = Memo::new(move |_| {
        form.items.with(|l| {
            l.iter()
                .filter(|i| i.on.get())
                .map(|i| i.out.item.clone())
                .collect::<Vec<_>>()
        })
    });

    // "Arduino Uno goes from 15 to 14 in all, IR line tracking from 26 to 24."
    let goes = move |gone: Vec<(Out, u32)>| {
        let lang = ui.lang.get();
        let total = |id: &str| {
            state.with(|s| match s {
                InventoryState::Ready(inv) => inv.item(id).map(|i| i.total),
                _ => None,
            })
        };
        let goes: Vec<String> = gone
            .iter()
            .filter(|(_, n)| *n > 0)
            .filter_map(|(i, n)| Some((&i.name, total(&i.item)?, *n)))
            .enumerate()
            .map(|(at, (name, from, n))| {
                let mut a = FluentArgs::new();
                a.set("name", name.clone());
                a.set("from", from);
                a.set("to", from.saturating_sub(n));
                let key = if at == 0 { "ln-goes" } else { "ln-goes-next" };
                t(lang, key, Some(&a))
            })
            .collect();
        Some(goes.join(comma(lang))).filter(|g| !g.is_empty())
    };
    // And "2 Arduino Uno stay with Team Volt.", those not ticked too.
    let after = move || {
        let lang = ui.lang.get();
        let (mut out, mut left) = (Vec::new(), Vec::new());
        form.items.with(|l| {
            for i in l {
                let (fine, off) = if i.on.get() {
                    (count(i.fine), count(i.broken) + count(i.gone))
                } else {
                    (0, 0)
                };
                let stays = i.out.n.saturating_sub(fine + off);
                if stays > 0 {
                    left.push((i.out.name.clone(), stays));
                }
                out.push((i.out.clone(), off));
            }
        });
        let stay = (!left.is_empty()).then(|| {
            with_who("ln-stay", &|a| {
                a.set("n", left.iter().map(|l| l.1).sum::<u32>());
                a.set("items", inside(lang, list_of(lang, &left)));
            })
        });
        let words = sentences(goes(out).into_iter().chain(stay));
        view! { <p class="t-caption" role="status">{words}</p> }
    };
    let how_many = move || {
        view! {
            {lent}
            {move || {
                let on = ticked.get();
                let l = form.items.get_untracked();
                l.into_iter().filter(|i| on.contains(&i.out.item)).map(counted).collect_view()
            }}
            {after}
        }
    };

    // "Arduino Uno goes from 15 to 14 in all. Everything else stays with Team Volt."
    let leaves = move || {
        let picked: Vec<(Out, u32)> = form
            .items
            .with(|l| l.iter().map(|i| (i.out.clone(), count(i.pardon))).collect());
        if picked.iter().all(|(_, n)| *n == 0) {
            return with_who("ln-all-stays", &|_| ());
        }
        let rest = picked
            .iter()
            .any(|(i, n)| *n < i.n)
            .then(|| with_who("ln-rest-stays", &|_| ()));
        sentences(goes(picked).into_iter().chain(rest))
    };
    let pardon = move || {
        view! {
            <p class="t-caption ln-says">{tr("ln-pardon-body")}</p>
            {move || form.items.get().into_iter().map(|i| {
                let has = i.out.n;
                let capped = RwSignal::new(false);
                let line = Signal::derive(move || {
                    let key = if capped.get() { "ln-only-lent" } else { "ln-n-lent" };
                    with_n(ui.lang.get(), key, has)
                });
                view! {
                    <ItemLine item=i.out.item name=i.out.name photo=i.out.photo thumbs=thumbs
                        line=line strong=capped n=i.pardon from=0 most=Signal::stored(Some(has)) capped=capped />
                }
            }).collect_view()}
            <TextField label=tr("ln-why") value=form.why error=why_long autocomplete="off" />
            <p class="t-caption" role="status">{leaves}</p>
        }
    };

    let body = view! {
        {move || form.failed.get().map(|c| wrong(with_code(ui.lang.get(), "ln-not-saved", &c)))}
        {move || form.fewer.get().then(|| wrong(t(ui.lang.get(), "ln-fewer-now", None)))}
        {move || match form.step.get() {
            Step::Tick => view! { {lent}{tick()} }.into_any(),
            Step::Count => how_many().into_any(),
            Step::Pardon => pardon().into_any(),
        }}
    }
    .into_any();
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        if form.step.get() == Step::Pardon {
            with_who("ln-pardon-title", &|a| a.set("of", of(lang, &name())))
        } else {
            with_who("ln-take-back-from", &|_| ())
        }
    });
    let step_back = Callback::new(move |_: ()| {
        let first = form.first.get_untracked();
        if form.step.get_untracked() == first {
            form.open.set(false);
        } else {
            form.failed.set(None);
            form.step.set(first);
        }
    });
    let go = Callback::new(move |_: ()| {
        let too_long = |s: RwSignal<String>| s.with_untracked(|s| s.trim().chars().count() > NOTE);
        let long = if form.step.get_untracked() == Step::Pardon {
            too_long(form.why)
        } else {
            let on = |i: &BackItem| i.on.get_untracked() && too_long(i.why);
            form.items.with_untracked(|l| l.iter().any(on))
        };
        if !long {
            on_go.run(());
        }
    });
    let main = move || {
        if form.step.get() == Step::Tick {
            let none = Signal::derive(move || ticked.with(Vec::is_empty));
            let on = Callback::new(move |_| {
                form.fewer.set(false);
                form.step.set(Step::Count);
            });
            return view! { <Button label=tr("ln-continue") disabled=none on_click=on /> }
                .into_any();
        }
        let pardons = form.step.get() == Step::Pardon;
        let word = Signal::derive(move || {
            let lang = ui.lang.get();
            match form.totals() {
                (0, 0) if pardons => t(lang, "ln-pardon", None),
                (0, 0) => t(lang, "ln-take-back", None),
                (0, n) => with_n(lang, "ln-pardon-n", n),
                (n, 0) => with_n(lang, "ln-take-back-n", n),
                (n, gone) => {
                    let mut a = FluentArgs::new();
                    a.set("n", n);
                    a.set("gone", gone);
                    t(lang, "ln-take-back-pardon", Some(&a))
                }
            }
        });
        let off = Signal::derive(move || offline.get() || form.totals() == (0, 0));
        let kind = if pardons {
            ButtonKind::Destructive
        } else {
            ButtonKind::Primary
        };
        view! { <Button label=word kind=kind busy=form.busy disabled=off on_click=go /> }.into_any()
    };
    let to_pardon = move || {
        (pardons.get() && form.step.get() == form.first.get()).then(|| {
            view! {
                <Button label=tr("ln-pardon") kind=ButtonKind::Quiet disabled=form.busy
                    on_click=Callback::new(move |_| { form.failed.set(None); form.step.set(Step::Pardon) }) />
            }
        })
    };
    let actions = ViewFn::from(move || {
        let back = move || {
            let key = if form.step.get() == form.first.get() {
                "give-cancel"
            } else {
                "ln-back"
            };
            view! { <Button label=tr(key) kind=ButtonKind::Quiet on_click=step_back /> }
        };
        view! { {to_pardon}{back}{main} }
    });
    let foot = ViewFn::from(
        move || view! { <div class="lg-foot lg-foot-wide ln-foot">{to_pardon}{main}</div> },
    );
    form_page(phone, form.open, title, step_back, body, actions, foot)
}

/// "Pardoned 1 for Team Volt, Tue 9 Dec: burned during the final run. 1 taken back.", over an
/// item's numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Told {
    /// The press it was done with: its Undo takes this back too.
    pub mv: String,
    pub loan: String,
    pub who: String,
    pub pardoned: bool,
    pub lines: Lines,
    pub why: String,
    pub on: String,
}

/// What this session pardoned of an item; None when nothing.
pub fn told(lang: wameedh_core::Lang, all: &[Told], item: &str) -> Option<String> {
    let n_of = |x: &Told| {
        let of = |l: &&(String, u32)| l.0 == item;
        x.lines.iter().find(of).map_or(0, |l| l.1)
    };
    let p = all.iter().rev().find(|x| x.pardoned && n_of(x) > 0)?;
    let sum = |pardoned: bool| -> u32 {
        all.iter()
            .filter(|x| x.loan == p.loan && x.pardoned == pardoned)
            .map(n_of)
            .sum()
    };
    let mut a = FluentArgs::new();
    a.set("n", sum(true));
    a.set("who", to_whom(lang, &p.who));
    a.set("day", day(lang, &p.on, &p.on));
    let mut what = t(lang, "ln-told", Some(&a));
    if !p.why.is_empty() {
        let mut a = FluentArgs::new();
        a.set("what", what);
        a.set("why", own(&super::logistics_words::small(&p.why)));
        what = t(lang, "ln-told-why", Some(&a));
    }
    let back = Some(sum(false))
        .filter(|n| *n > 0)
        .map(|n| with_n(lang, "ln-told-back", n));
    // Without a second sentence it still ends.
    let words = sentences(std::iter::once(what).chain(back));
    let ends = words.trim_end_matches(['\u{2068}', '\u{2069}']);
    Some(if ends.ends_with('.') {
        words
    } else {
        format!("{words}.")
    })
}

/// Debug pages: `#ba-*`, with Team Volt's loan, over the loans.
#[cfg(debug_assertions)]
#[component]
pub fn BackPreview(state: String) -> impl IntoView {
    use super::logistics_loans::LoansPreview;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    match state.as_str() {
        "back" => return view! { <LoansPreview state="back".into() /> }.into_any(),
        "pardoned" => {
            return view! { <super::logistics_inventory::InventoryPreview state="pardoned".into() /> }
                .into_any();
        }
        _ => {}
    }
    let form = BackForm::new();
    let loan = if state == "more" {
        sample::many_loan(lang)
    } else {
        sample::volt_loan(lang)
    };
    let one = loan.items.first().map(|i| i.item.clone());
    form.start(loan, one.as_deref().filter(|_| state == "one"));
    let set = |of: fn(&BackItem) -> RwSignal<String>, to: [&str; 3]| {
        form.items.with_untracked(|l| {
            for (i, v) in l.iter().zip(to) {
                of(i).set(v.into());
            }
        });
    };
    // All but the Arduino, as drawn.
    if !matches!(state.as_str(), "none" | "one") {
        form.items.with_untracked(|l| {
            for (at, i) in l.iter().enumerate() {
                i.on.set(at != 0 || state == "more");
            }
        });
    }
    if !matches!(state.as_str(), "none" | "tick" | "one") {
        form.step.set(Step::Count);
    }
    match state.as_str() {
        "happened" => {
            form.items.with_untracked(|l| {
                if let Some(i) = l.last() {
                    i.more.set(true);
                    i.fine.set("4".into());
                    i.room.set(4);
                    i.broken.set("1".into());
                    i.gone.set("1".into());
                    i.why.set(sample::burned(lang));
                }
            });
        }
        "saving" => form.busy.set(true),
        "notsaved" => form.failed.set(Some("D-500".into())),
        "fewer" => form.now(&vec![("SEN-002".into(), 4)]),
        // 20 typed where 14 are lent.
        "more" => set(|i| i.fine, ["1", "4", "20"]),
        "pardon" => {
            form.step.set(Step::Pardon);
            set(|i| i.pardon, ["1", "0", "2"]);
            form.why.set(sample::burned(lang));
        }
        "pardonnone" => form.step.set(Step::Pardon),
        _ => {}
    }
    let pardons = !matches!(state.as_str(), "saving" | "notsaved" | "fewer" | "more");
    let inv = StoredValue::new(sample::inventory(lang, "full"));
    let thumbs = sample::thumbs();
    let pc = crate::screens::shell::use_pc();
    let one = move |phone: bool| {
        view! {
            <BackView form=form state=Signal::stored(InventoryState::Ready(inv.get_value())) pardons=Signal::stored(pardons)
                phone=phone offline=Signal::stored(false) today="2026-12-09" thumbs=thumbs on_go=Callback::new(|_| ()) />
        }
    };
    view! {
        <Show when=move || pc.get() fallback=move || view! { <div class="edit-phone">{one(true)}</div> }>
            <LoansPreview state="out".into() />
            {one(false)}
        </Show>
    }
    .into_any()
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_core::Lang;

    #[test]
    fn a_pardon_is_told_with_what_came_back_of_the_same_loan() {
        let x = |loan: &str, pardoned, n, why: &str| Told {
            mv: String::new(),
            loan: loan.into(),
            who: "Équipe Volt".into(),
            pardoned,
            lines: vec![("uno".into(), n)],
            why: why.into(),
            on: "2026-12-09".into(),
        };
        let bare = |s: String| s.replace(['\u{2068}', '\u{2069}'], "");
        let mut all = vec![x("a", false, 1, ""), x("b", false, 5, "")];
        assert_eq!(told(Lang::En, &all, "uno"), None, "nothing pardoned");
        all.push(x("a", true, 1, "Grillé pendant la finale"));
        assert_eq!(
            bare(told(Lang::Fr, &all, "uno").unwrap()),
            "1 excusé pour l’équipe Volt, mer. 9 déc.\u{a0}: grillé pendant la finale. 1 repris."
        );
        assert_eq!(told(Lang::Fr, &all, "servo"), None);
        all[2].why.clear();
        all.remove(0);
        assert_eq!(
            bare(told(Lang::Fr, &all, "uno").unwrap()),
            "1 excusé pour l’équipe Volt, mer. 9 déc."
        );
    }
}
