//! P9.05 Take back (section 336:35998, phone 336:39452): everything a loan still has out, or a
//! part of it, and how it came back. Pardon (429:48182, R141, R143) is a second step of the
//! same dialog: how many of each won't come back, and why. Drawn like Lend (`form_page`).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_supa::loans::{Lines, Loan, Out};

use super::logistics_form::tidy;
use super::logistics_inventory::{InventoryState, with_n};
use super::logistics_lend::{ItemLine, Tried, form_page, with_code, wrong};
use super::logistics_words::{day, inside, list_of, of, own, sentences, to_whom, within};
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, TextField};
use crate::i18n::t;
use crate::screens::media::Thumbs;

/// The database keeps a note of at most this many letters.
const NOTE: usize = 200;

#[derive(Clone, Copy)]
pub struct BackForm {
    pub open: RwSignal<bool>,
    pub loan: RwSignal<Option<Loan>>,
    /// How many come back, item by item: all of them to start with.
    pub lines: RwSignal<Vec<(Out, RwSignal<String>)>>,
    pub note: RwSignal<String>,
    /// The step for what won't come back.
    pub pardon: RwSignal<bool>,
    /// How many of each: none to start with.
    pub gone: RwSignal<Vec<(Out, RwSignal<String>)>>,
    pub why: RwSignal<String>,
    pub busy: RwSignal<bool>,
    /// The error's code.
    pub failed: RwSignal<Option<String>>,
    /// Someone else took some back meanwhile.
    pub fewer: RwSignal<bool>,
    pub sent: Tried<(bool, Lines, String)>,
    /// Where it was made: its numbers live as long as it does, not as long as the button that
    /// opened it.
    owner: StoredValue<Option<Owner>>,
}

impl BackForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            loan: RwSignal::new(None),
            lines: RwSignal::new(vec![]),
            note: RwSignal::new(String::new()),
            pardon: RwSignal::new(false),
            gone: RwSignal::new(vec![]),
            why: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(None),
            fewer: RwSignal::new(false),
            sent: Tried::new(),
            owner: StoredValue::new(Owner::current()),
        }
    }

    pub fn start(&self, loan: Loan) {
        self.note.set(String::new());
        self.why.set(String::new());
        self.pardon.set(false);
        self.busy.set(false);
        self.failed.set(None);
        self.fewer.set(false);
        self.sent.forget();
        self.fill(loan);
        self.open.set(true);
    }

    fn fill(&self, loan: Loan) {
        let each = |n: fn(&Out) -> u32| {
            let one = |i: &Out| (i.clone(), RwSignal::new(n(i).to_string()));
            loan.items.iter().map(one).collect::<Vec<_>>()
        };
        let both = || (each(|i| i.n), each(|_| 0));
        let (lines, gone) = match self.owner.get_value() {
            Some(o) => o.with(both),
            None => both(),
        };
        self.lines.set(lines);
        self.gone.set(gone);
        self.loan.set(Some(loan));
    }

    /// What they really still have, as the database just said; what was picked stays while it
    /// can.
    pub fn now(&self, short: &Lines) {
        let Some(mut loan) = self.loan.get_untracked() else {
            return;
        };
        let was = |l: RwSignal<Vec<(Out, RwSignal<String>)>>| {
            l.with_untracked(|l| {
                l.iter()
                    .map(|(i, n)| (i.item.clone(), n.with_untracked(|n| n.parse().unwrap_or(0))))
                    .collect::<Vec<(String, u32)>>()
            })
        };
        let (back, gone) = (was(self.lines), was(self.gone));
        for i in &mut loan.items {
            if let Some((_, n)) = short.iter().find(|(id, _)| *id == i.item) {
                i.n = *n;
            }
        }
        loan.items.retain(|i| i.n > 0);
        self.fill(loan);
        for (l, was) in [(self.lines, back), (self.gone, gone)] {
            l.with_untracked(|l| {
                for (i, n) in l {
                    if let Some((_, w)) = was.iter().find(|(id, _)| *id == i.item) {
                        n.set((*w).min(i.n).to_string());
                    }
                }
            });
        }
        self.failed.set(None);
        self.fewer.set(true);
    }

    fn picked(&self, gone: bool) -> Vec<(Out, u32)> {
        let l = if gone { self.gone } else { self.lines };
        l.with(|l| {
            l.iter()
                .map(|(i, n)| (i.clone(), n.with(|n| n.parse().unwrap_or(0))))
                .collect()
        })
    }

    pub fn total(&self, gone: bool) -> u32 {
        self.picked(gone).iter().map(|(_, n)| n).sum()
    }

    /// What to send: whether it is a pardon, how many of each, and the note.
    pub fn sends(&self) -> (bool, Lines, String) {
        untrack(|| {
            let gone = self.pardon.get();
            let lines = self
                .picked(gone)
                .into_iter()
                .filter(|(_, n)| *n > 0)
                .map(|(i, n)| (i.item, n))
                .collect();
            let note = if gone { self.why } else { self.note };
            (gone, lines, tidy(&note.get()))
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
    /// Its totals, to say what a pardon leaves in the stock.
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

    let lines = move |l: RwSignal<Vec<(Out, RwSignal<String>)>>, from: u32| {
        l.get()
            .into_iter()
            .map(|(i, n)| {
                let has = i.n;
                // They live with the numbers they say something of.
                let capped = RwSignal::new(false);
                let line = Signal::derive(move || {
                    let key = if capped.get() { "ln-only-lent" } else { "ln-n-lent" };
                    with_n(ui.lang.get(), key, has)
                });
                view! {
                    <ItemLine item=i.item name=i.name photo=i.photo thumbs=thumbs
                        line=line strong=capped n=n from=from most=Signal::stored(Some(has)) capped=capped />
                }
            })
            .collect_view()
    };
    let long = move |s: RwSignal<String>| {
        Signal::derive(move || {
            let n = s.with(|s| s.trim().chars().count());
            (n > NOTE).then(|| with_n(ui.lang.get(), "itf-too-long", NOTE as u32))
        })
    };
    let (note_long, why_long) = (long(form.note), long(form.why));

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
    // "1 Arduino Uno and 2 IR line tracking stay with Team Volt."
    let stay = move || {
        let left: Vec<(String, u32)> = form
            .picked(false)
            .into_iter()
            .filter(|(i, n)| *n < i.n)
            .map(|(i, n)| (i.name, i.n - n))
            .collect();
        (!left.is_empty()).then(|| {
            let lang = ui.lang.get();
            let n: u32 = left.iter().map(|l| l.1).sum();
            let words = with_who("ln-stay", &|a| {
                a.set("n", n);
                a.set("items", inside(lang, list_of(lang, &left)));
            });
            view! { <p class="t-caption">{words}</p> }
        })
    };
    let back = move || {
        view! {
            {lent}
            {move || lines(form.lines, 0)}
            <TextField label=tr("ln-condition") value=form.note error=note_long autocomplete="off" />
            {stay}
        }
    };

    // "Arduino Uno goes from 15 to 14 in all, IR line tracking from 26 to 24. Everything else
    // stays with Team Volt."
    let leaves = move || {
        let lang = ui.lang.get();
        let picked = form.picked(true);
        let gone: Vec<_> = picked.iter().filter(|(_, n)| *n > 0).collect();
        if gone.is_empty() {
            return with_who("ln-all-stays", &|_| ());
        }
        let total = |id: &str| {
            state.with(|s| match s {
                InventoryState::Ready(inv) => inv.item(id).map(|i| i.total),
                _ => None,
            })
        };
        let goes: Vec<String> = gone
            .iter()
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
        let rest = picked
            .iter()
            .any(|(i, n)| *n < i.n)
            .then(|| with_who("ln-rest-stays", &|_| ()));
        let goes = goes.join(super::logistics_inventory::comma(lang));
        sentences(std::iter::once(goes).chain(rest))
    };
    let pardon = move || {
        view! {
            <p class="t-caption ln-says">{tr("ln-pardon-body")}</p>
            {move || lines(form.gone, 0)}
            <TextField label=tr("ln-why") value=form.why error=why_long autocomplete="off" />
            <p class="t-caption" role="status">{leaves}</p>
        }
    };

    let body = view! {
        {move || form.failed.get().map(|c| wrong(with_code(ui.lang.get(), "ln-not-saved", &c)))}
        {move || form.fewer.get().then(|| wrong(t(ui.lang.get(), "ln-fewer-now", None)))}
        {move || if form.pardon.get() { pardon().into_any() } else { back().into_any() }}
    }
    .into_any();
    let title = Signal::derive(move || {
        let lang = ui.lang.get();
        if form.pardon.get() {
            with_who("ln-pardon-title", &|a| a.set("of", of(lang, &name())))
        } else {
            with_who("ln-take-back-from", &|_| ())
        }
    });
    let step_back = Callback::new(move |_: ()| {
        if form.pardon.get_untracked() {
            form.failed.set(None);
            form.pardon.set(false);
        } else {
            form.open.set(false);
        }
    });
    let go = Callback::new(move |_: ()| {
        let long = if form.pardon.get_untracked() {
            why_long
        } else {
            note_long
        };
        if long.with_untracked(Option::is_none) {
            on_go.run(());
        }
    });
    let main = move || {
        let gone = form.pardon.get();
        let word = Signal::derive(move || {
            let lang = ui.lang.get();
            match (gone, form.total(gone)) {
                (true, 0) => t(lang, "ln-pardon", None),
                (true, n) => with_n(lang, "ln-pardon-n", n),
                (false, 0) => t(lang, "ln-take-back", None),
                (false, n) => with_n(lang, "ln-take-back-n", n),
            }
        });
        let off = Signal::derive(move || offline.get() || form.total(gone) == 0);
        let kind = if gone {
            ButtonKind::Destructive
        } else {
            ButtonKind::Primary
        };
        view! { <Button label=word kind=kind busy=form.busy disabled=off on_click=go /> }
    };
    let to_pardon = move || {
        (pardons.get() && !form.pardon.get()).then(|| {
            view! {
                <Button label=tr("ln-pardon") kind=ButtonKind::Quiet disabled=form.busy
                    on_click=Callback::new(move |_| { form.failed.set(None); form.pardon.set(true) }) />
            }
        })
    };
    let actions = ViewFn::from(move || {
        view! {
            {to_pardon}
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=step_back />
            {main}
        }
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
    form.start(if state == "more" {
        sample::many_loan(lang)
    } else {
        sample::volt_loan(lang)
    });
    let set = |l: RwSignal<Vec<(Out, RwSignal<String>)>>, to: [&str; 3]| {
        l.with_untracked(|l| {
            for ((_, n), v) in l.iter().zip(to) {
                n.set(v.into());
            }
        });
    };
    if !matches!(state.as_str(), "all" | "fewer") {
        set(form.lines, ["1", "4", "4"]);
        form.note.set(sample::repaired(lang));
    }
    match state.as_str() {
        "saving" => form.busy.set(true),
        "notsaved" => form.failed.set(Some("D-500".into())),
        "fewer" => form.now(&vec![("SEN-002".into(), 4)]),
        // 20 typed where 14 are lent.
        "more" => set(form.lines, ["1", "4", "20"]),
        "pardon" => {
            form.pardon.set(true);
            set(form.gone, ["1", "0", "2"]);
            form.why.set(sample::burned(lang));
        }
        "pardonnone" => form.pardon.set(true),
        _ => {}
    }
    let pardons = !matches!(
        state.as_str(),
        "all" | "part" | "saving" | "notsaved" | "fewer" | "more"
    );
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
