//! P9.06 Loans (section 336:36467, phone 336:40013): everything that is out, late first, and
//! what happened. A loan opens its borrower (P9.07).

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::loans::{Loan, Loans, Moved};

use super::logistics_correct::correctable;
use super::logistics_inventory::{
    InventoryTools, LogisticsTab, comma, offline_line, one_piece, tabs, with_n,
};
use super::logistics_lend::with_code;
use super::logistics_notice::{NoticeLine, Said};
use super::logistics_words::{
    back_by, by, day, days_late, letters, moved, out, out_view, sentences, since,
};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, Select, SelectOption, SkeletonRow, StateBlock,
    TextField,
};
use crate::i18n::t;
use crate::icons::Icon;
use crate::pdf;
use crate::screens::search::plain;
use crate::screens::unlock::first_name;
use crate::shared::export::{self, Chosen, ExportForm, ExportRow, ExportWindow};
use crate::shared::load::{Load, load_error};

pub type LoansState = Load<Loans>;
pub type MovesState = Load<Vec<Moved>>;

#[derive(Clone, Copy)]
pub struct LoansActions {
    /// Take back, with the loan's id, and the item's when it is only that one.
    pub take_back: Callback<(String, Option<String>)>,
    /// An item's page.
    pub item: Callback<String>,
    /// Correct a take back.
    pub correct: Callback<Moved>,
    /// A borrower's page.
    pub borrower: Callback<String>,
    pub lend: Callback<()>,
    pub undo: Callback<u32>,
    pub on_retry: Callback<()>,
    pub on_back: Callback<()>,
}

/// The initials in a circle.
pub(super) fn avatar(name: &str) -> impl IntoView + use<> {
    view! { <span class="past-avatar t-caption" aria-hidden="true">{letters(name)}</span> }
}

/// The loans with every word typed, in who, what or what for.
fn matching(all: &[Loan], words: &str) -> Vec<Loan> {
    let words: Vec<String> = words.split_whitespace().map(plain).collect();
    all.iter()
        .filter(|l| {
            let items = l.items.iter().map(|i| format!("{} {}", i.name, i.code));
            let text = plain(&format!(
                "{} {} {}",
                l.name,
                l.purpose.as_deref().unwrap_or_default(),
                items.collect::<Vec<_>>().join(" ")
            ));
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .cloned()
        .collect()
}

/// The one item the words name in every loan found: "3 loans with Arduino Uno".
fn one_item(found: &[Loan], words: &str) -> Option<String> {
    let words: Vec<String> = words.split_whitespace().map(plain).collect();
    if words.is_empty() {
        return None;
    }
    let mut name = None;
    for l in found {
        let mut hits = l.items.iter().filter(|i| {
            let n = plain(&i.name);
            words.iter().all(|w| n.contains(w.as_str()))
        });
        let (hit, None) = (hits.next()?, hits.next()) else {
            return None;
        };
        if name.get_or_insert(&hit.name) != &&hit.name {
            return None;
        }
    }
    name.cloned()
}

/// "14 loans, 1 late", or what the search found.
fn count_line(lang: Lang, found: &[Loan], words: &str, today: &str) -> String {
    let n = found.len() as u32;
    if let Some(item) = one_item(found, words) {
        let mut a = FluentArgs::new();
        a.set("n", n);
        a.set("item", item);
        return t(lang, "ln-count-with", Some(&a));
    }
    let late = found.iter().filter(|l| days_late(l, today) > 0).count() as u32;
    let count = with_n(lang, "ln-count", n);
    if late == 0 || !words.trim().is_empty() {
        return count;
    }
    format!("{count}{}{}", comma(lang), with_n(lang, "ln-n-late", late))
}

/// The third line: what for, since when and back by when.
fn dates(lang: Lang, l: &Loan, today: &str) -> String {
    let since = std::iter::once(since(lang, l, today));
    sentences(
        l.purpose
            .clone()
            .into_iter()
            .chain(since)
            .chain(back_by(lang, l, today)),
    )
}

/// Whether every word searched is in what happened.
fn move_has(m: &Moved, words: &[String]) -> bool {
    let items = m.items.iter().map(|i| i.name.clone());
    let text = plain(&format!(
        "{} {} {} {}",
        items.collect::<Vec<_>>().join(" "),
        m.who.as_deref().unwrap_or_default(),
        m.note.as_deref().unwrap_or_default(),
        m.by.as_deref().unwrap_or_default()
    ));
    words.iter().all(|w| text.contains(w.as_str()))
}

fn words_of(typed: &str) -> Vec<String> {
    typed.split_whitespace().map(plain).collect()
}

fn moves_matching(all: &[Moved], typed: &str) -> Vec<Moved> {
    let words = words_of(typed);
    all.iter()
        .filter(|m| move_has(m, &words))
        .cloned()
        .collect()
}

/// What can be left out of the exported loans, and of their history.
const LOAN_PARTS: [&str; 5] = ["ln-items", "ln-for", "ln-r-since", "ln-back-by", "ln-r-by"];
const MOVE_PARTS: [&str; 3] = ["ln-when", "ln-who", "ln-by"];

/// A day for people on a page, and one that sorts in a spreadsheet.
fn day_in(c: &Chosen, on: &str, today: &str) -> String {
    if c.pdf {
        super::logistics_words::capital(&day(c.lang, on, today))
    } else {
        on.to_string()
    }
}

/// A column: its word, how wide, how it is written and what a row says.
type Column<'a, T> = (&'static str, f64, pdf::Look, &'a dyn Fn(&T) -> String);

fn columns_table<T>(c: &Chosen, title: &str, rows: &[&T], all: &[Column<T>]) -> pdf::Table {
    pdf::Table {
        title: t(c.lang, title, None),
        heads: all.iter().map(|x| (t(c.lang, x.0, None), x.1)).collect(),
        looks: all.iter().map(|x| x.2).collect(),
        rows: rows
            .iter()
            .map(|r| all.iter().map(|x| x.3(r)).collect())
            .collect(),
        rtl: c.lang == Lang::Ar,
        ..Default::default()
    }
}

fn loans_table(c: &Chosen, all: &[Loan], today: &str) -> pdf::Table {
    use pdf::Look::{Name, Plain};
    let columns: [Column<Loan>; 6] = [
        ("ln-who", 2.0, Name, &|l| l.name.clone()),
        ("ln-items", 3.6, Plain, &|l| out(c.lang, &l.items)),
        ("ln-for", 2.0, Plain, &|l| {
            l.purpose.clone().unwrap_or_default()
        }),
        ("ln-r-since", 1.4, Plain, &|l| day_in(c, &l.since, today)),
        ("ln-back-by", 1.4, Plain, &|l| {
            let back = l.back_by.as_deref();
            back.map(|d| day_in(c, d, today)).unwrap_or_default()
        }),
        ("ln-r-by", 1.2, Plain, &|l| {
            l.lent_by.clone().unwrap_or_default()
        }),
    ];
    let shown: Vec<_> = columns
        .into_iter()
        .filter(|x| x.0 == "ln-who" || c.has(x.0))
        .collect();
    columns_table(c, "inv-loans", &c.of(all, |l| &l.id), &shown)
}

/// The rows' ids are their places in the whole history.
fn moves_table(c: &Chosen, all: &[Moved], today: &str) -> pdf::Table {
    use pdf::Look::Plain;
    let columns: [Column<Moved>; 4] = [
        ("ln-when", 1.4, Plain, &|m| day_in(c, &m.on, today)),
        ("ln-what", 4.0, Plain, &|m| {
            moved(c.lang, m, today).text(c.lang)
        }),
        ("ln-who", 2.0, Plain, &|m| m.who.clone().unwrap_or_default()),
        ("ln-by", 1.6, Plain, &|m| m.by.clone().unwrap_or_default()),
    ];
    let shown: Vec<_> = columns
        .into_iter()
        .filter(|x| x.0 == "ln-what" || c.has(x.0))
        .collect();
    let rows: Vec<&Moved> = c
        .ids
        .iter()
        .filter_map(|i| all.get(i.parse::<usize>().ok()?))
        .collect();
    columns_table(c, "ln-history", &rows, &shown)
}

#[component]
pub fn LoansScreen(
    #[prop(into)] state: Signal<LoansState>,
    #[prop(into)] moves: Signal<MovesState>,
    /// "" is what is out now, "history" what happened.
    show: RwSignal<String>,
    words: RwSignal<String>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] read_at: Signal<String>,
    said: Signal<Said>,
    tools: InventoryTools,
    #[prop(into)] today: String,
    actions: LoansActions,
    /// The debug pages: the menu open.
    #[prop(optional)]
    menu_open: bool,
    /// And the export window.
    #[prop(optional)]
    exports: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let today = StoredValue::new(today);
    let menu = RwSignal::new(menu_open);
    let history = Memo::new(move |_| show.with(|s| s == "history"));
    let edits = Memo::new(move |_| state.with(|s| !matches!(s, Load::Ready(l) if !l.edits)));
    let any =
        Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(l) if !l.loans.is_empty())));
    let loading = Memo::new(move |_| state.with(|s| matches!(s, Load::Loading)));
    let ready = Memo::new(move |_| state.with(|s| matches!(s, Load::Ready(_))));
    let found = Memo::new(move |_| {
        state.with(|s| match s {
            Load::Ready(l) => words.with(|w| matching(&l.loans, w)),
            _ => vec![],
        })
    });
    let found_moves = Memo::new(move |_| {
        moves.with(|s| match s {
            Load::Ready(l) => words.with(|w| moves_matching(l, w)),
            _ => vec![],
        })
    });
    let count = move || {
        let n = ui.lang.get();
        found.with(|f| words.with(|w| count_line(n, f, w, &today.get_value())))
    };

    // What shows is what is exported: what is out, or what happened.
    let export_loans = ExportForm::new("loans", &LOAN_PARTS);
    let export_moves = ExportForm::new("loans-history", &MOVE_PARTS);
    let to_export = Callback::new(move |_: ()| {
        let form = if history.get_untracked() {
            export_moves
        } else {
            export_loans
        };
        form.start(words.get_untracked());
    });
    let loan_rows = Memo::new(move |_| {
        let lang = ui.lang.get();
        let row = |l: Loan| ExportRow {
            line: out(lang, &l.items),
            id: l.id,
            title: l.name,
        };
        state.with(|s| match s {
            Load::Ready(l) => {
                let found = export_loans.words.with(|w| matching(&l.loans, w));
                found.into_iter().map(row).collect()
            }
            _ => vec![],
        })
    });
    let move_rows = Memo::new(move |_| {
        let lang = ui.lang.get();
        let words = export_moves.words.with(|w| words_of(w));
        let line = |m: &Moved| {
            let on = super::logistics_words::capital(&day(lang, &m.on, &today.get_value()));
            let said: Vec<_> = std::iter::once(on).chain(m.who.clone()).collect();
            said.join(comma(lang))
        };
        moves.with(|s| match s {
            Load::Ready(l) => l
                .iter()
                .enumerate()
                .filter(|(_, m)| move_has(m, &words))
                .map(|(i, m)| ExportRow {
                    id: i.to_string(),
                    title: moved(lang, m, &today.get_value()).text(lang),
                    line: line(m),
                })
                .collect(),
            _ => vec![],
        })
    });
    if exports {
        to_export.run(());
    }
    let make_loans = Callback::new(move |c: Chosen| {
        export::ready(state.with_untracked(|s| match s {
            Load::Ready(l) => loans_table(&c, &l.loans, &today.get_value()),
            _ => pdf::Table::default(),
        }))
    });
    let make_moves = Callback::new(move |c: Chosen| {
        export::ready(moves.with_untracked(|s| match s {
            Load::Ready(l) => moves_table(&c, l, &today.get_value()),
            _ => pdf::Table::default(),
        }))
    });
    let menu_row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body"
                on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let can_export = Memo::new(move |_| {
        if history.get() {
            found_moves.with(|m| !m.is_empty())
        } else {
            found.with(|l| !l.is_empty())
        }
    });
    let more = move || {
        (can_export.get() || (phone && ready.get())).then(|| view! {
            <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" && menu.get_untracked() { ev.stop_propagation(); menu.set(false) }>
                <IconButton icon=Icon::More label=tr("inv-more") on_click=Callback::new(move |_| menu.update(|o| *o = !*o)) />
                <Show when=move || menu.get()>
                    <div class="menu-away" on:click=move |_| menu.set(false)></div>
                    <div class="menu md-menu lg-menu" role="menu" aria-label=tr("inv-more")>
                        // A phone has no room for the filter above the list.
                        {move || phone.then(|| if history.get() {
                            menu_row("ln-out-now", Callback::new(move |_| show.set(String::new())))
                        } else {
                            menu_row("ln-history", Callback::new(move |_| show.set("history".into())))
                        })}
                        {move || can_export.get().then(|| menu_row("xp-export", to_export))}
                    </div>
                </Show>
            </span>
        })
    };

    let row = move |l: Loan| {
        let lang = ui.lang.get();
        let today = today.get_value();
        let (id, who) = (StoredValue::new(l.id.clone()), l.borrower.clone());
        let go = Callback::new(move |_: ()| actions.borrower.run(who.clone()));
        // The whole row opens who has it; an item in it opens itself.
        let words = view! {
            <div class="ln-open">
                {(!phone).then(|| avatar(&l.name))}
                <div class="ln-row-text">
                    <button type="button" class="ln-name t-body-strong lg-name lg-own" on:click=move |_| go.run(())>{l.name.clone()}</button>
                    <p class="t-body">{out_view(lang, &l.items, Some(actions.item))}</p>
                    <p class="t-caption lg-copy" class:lg-ink=days_late(&l, &today).gt(&0)>{dates(lang, &l, &today)}</p>
                </div>
            </div>
        };
        if phone {
            return view! { <div class="row ln-loan">{words}</div> }.into_any();
        }
        view! {
            <li class="ln-row">
                {words}
                {move || edits.get().then(|| view! {
                    <Button label=tr("ln-take-back") kind=ButtonKind::Secondary disabled=offline
                        on_click=Callback::new(move |_| actions.take_back.run((id.get_value(), None))) />
                })}
            </li>
        }
        .into_any()
    };
    let move_row = move |m: Moved| {
        let lang = ui.lang.get();
        let on = super::logistics_words::capital(&day(lang, &m.on, &today.get_value()));
        let by = m.by.as_deref().map(first_name).unwrap_or_default();
        let what = moved(lang, &m, &today.get_value()).view(lang, Some(actions.item));
        let correct = correctable(&m).then(|| {
            let m = m.clone();
            move || {
                let m = m.clone();
                edits.get().then(|| {
                    let go = Callback::new(move |_| actions.correct.run(m.clone()));
                    view! { <Button label=tr("ln-correct") kind=ButtonKind::Quiet disabled=offline on_click=go /> }
                })
            }
        });
        if phone {
            let mut a = FluentArgs::new();
            a.set("by", by.clone());
            let by = (!by.is_empty()).then(|| t(lang, "ln-r-by-name", Some(&a)));
            let line = sentences([on].into_iter().chain(m.who.clone()).chain(by));
            return view! {
                <div class="row"><span class="row-text">
                    <span class="row-title t-body">{what}</span><span class="row-caption t-caption">{line}</span>
                    {correct}
                </span></div>
            }
            .into_any();
        }
        let who = match (m.borrower.clone(), m.who.clone().unwrap_or_default()) {
            (Some(id), who) => view! {
                <button type="button" class="ln-who lg-own" on:click=move |_| actions.borrower.run(id.clone())>{who}</button>
            }
            .into_any(),
            (None, who) => who.into_any(),
        };
        view! {
            <div class="ln-moves-row t-body" role="row">
                <span role="cell">{on}</span>
                <span role="cell" class="lg-ink">{what}</span>
                <span role="cell">{who}</span>
                <span role="cell">{by}</span>
                <span role="cell" class="ln-moves-do">{correct}</span>
            </div>
        }
        .into_any()
    };

    let nothing_for = move |title: &'static str, body: &'static str| {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("q", words.get().trim().to_string());
        view! {
            <StateBlock icon=Icon::Workshop title=t(lang, title, Some(&a)) body=t(lang, body, None)
                action=Box::new(move || view! {
                    <Button label=tr("inv-clear") kind=ButtonKind::Secondary on_click=Callback::new(move |_| words.set(String::new())) />
                }.into_any()) />
        }
        .into_any()
    };
    let waits = move || {
        view! {
            <div class="lg-loading" aria-busy="true">{(0..8).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
        }
        .into_any()
    };
    let failed = move |title: &'static str, code: String| {
        let lang = ui.lang.get();
        if code != "D-503" {
            return load_error(lang, title, one_piece(&code), actions.on_retry);
        }
        view! {
            <StateBlock icon=Icon::Alert title=t(lang, title, None) body=with_code(lang, "inv-error", &code)
                action=Box::new(move || view! {
                    <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=actions.on_retry />
                }.into_any()) />
        }
        .into_any()
    };
    let past = move || {
        let lang = ui.lang.get();
        match moves.get() {
            Load::Loading => return waits(),
            Load::Error(code) => return failed("ln-history-error", code),
            Load::Ready(l) if l.is_empty() => {
                return view! {
                    <StateBlock icon=Icon::Workshop title=t(lang, "ln-never", None) body=t(lang, "ln-never-body", None) />
                }
                .into_any();
            }
            _ => {}
        }
        let rows = found_moves.get();
        if rows.is_empty() {
            return nothing_for("ln-no-moves", "ln-no-moves-body");
        }
        let rows = rows.into_iter().map(move_row).collect_view();
        if phone {
            return view! { <ListCard>{rows}</ListCard> }.into_any();
        }
        view! {
            <div class="ln-moves" role="table" aria-label=tr("ln-history")>
                <div class="ln-moves-row ln-moves-head t-label" role="row">
                    <span role="columnheader">{tr("ln-when")}</span>
                    <span role="columnheader">{tr("ln-what")}</span>
                    <span role="columnheader">{tr("ln-who")}</span>
                    <span role="columnheader">{tr("ln-by")}</span>
                    <span role="columnheader" aria-label=tr("ln-correct")></span>
                </div>
                {rows}
            </div>
        }
        .into_any()
    };
    let body = move || {
        let lang = ui.lang.get();
        if history.get() {
            return past();
        }
        if loading.get() {
            return waits();
        }
        if let Load::Error(code) = state.get() {
            return failed("ln-error", code);
        }
        if !any.get() {
            return if edits.get() {
                view! {
                    <StateBlock icon=Icon::Workshop title=t(lang, "ln-none", None) body=t(lang, "ln-none-body", None)
                        action=Box::new(move || view! {
                            <Button label=tr("inv-lend") kind=ButtonKind::Secondary disabled=offline on_click=actions.lend />
                        }.into_any()) />
                }
                .into_any()
            } else {
                view! { <StateBlock icon=Icon::Workshop title=t(lang, "ln-none", None) body=t(lang, "ln-none-here", None) /> }
                    .into_any()
            };
        }
        let rows = found.get();
        if rows.is_empty() {
            return nothing_for("ln-no-match", "ln-no-match-body");
        }
        let rows = rows.into_iter().map(row).collect_view();
        if phone {
            view! { <ListCard>{rows}</ListCard> }.into_any()
        } else {
            view! { <ul class="ln-rows">{rows}</ul> }.into_any()
        }
    };
    let shows = Signal::derive(move || {
        let lang = ui.lang.get();
        [("", "ln-out-now"), ("history", "ln-history")]
            .map(|(v, k)| SelectOption {
                value: v.into(),
                label: t(lang, k, None),
            })
            .to_vec()
    });
    // Nothing is out and nothing was picked: only what to do about it, as in the frame.
    let filters = move || {
        let past = history.get();
        (!phone && (loading.get() || any.get() || past)).then(|| view! {
            <div class="lg-filters ln-filters">
                <div class="ln-search"><TextField label=tr("inv-search") value=words kind="search" /></div>
                <div class="ln-show"><Select label=tr("ln-show") options=shows value=show /></div>
            </div>
        })
    };
    // Someone who only wants the history when nothing is out finds it under the block.
    let to_history = move || {
        (!phone && ready.get() && !any.get() && !history.get()).then(|| view! {
            <div class="ln-to-history">
                <Button label=tr("ln-history") kind=ButtonKind::Quiet on_click=Callback::new(move |_| show.set("history".into())) />
            </div>
        })
    };
    let how_many = move || {
        (!history.get() && any.get() && found.with(|f| !f.is_empty()))
            .then(|| view! { <p class="t-caption lg-count" role="status">{count()}</p> })
    };
    let lend = move || {
        edits.get().then(
            || view! { <Button label=tr("inv-lend") disabled=offline on_click=actions.lend /> },
        )
    };
    let lent = Signal::derive(move || {
        state.with(|s| match s {
            Load::Ready(l) => l.loans.len() as u32,
            _ => 0,
        })
    });
    let title = view! { <h1 class="t-large-title lg-title">{tr("inv-logistics")}</h1> };
    let views = move || tabs(ui.lang.get(), lent.get(), phone, LogisticsTab::Loans, tools);
    let head = if phone {
        view! {
            <nav class="lg-nav lg-nav-ends">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=actions.on_back />
                {more}
            </nav>
            {title}
            {views}
        }
        .into_any()
    } else {
        view! { <header class="lg-top">{title}{views}<span class="lg-space"></span>{more}{lend}</header> }
            .into_any()
    };
    view! {
        <div class="lg" class:lg-phone=phone class:lg-with-foot=phone>
            <div class="lg-main">
                {head}
                {offline_line(ui, offline, read_at, ready.into(), "ln-offline")}
                <NoticeLine said=said on_undo=actions.undo />
                {filters}
                {how_many}
                {body}
                {to_history}
            </div>
            {phone.then_some(move || (any.get() && edits.get() && !history.get())
                .then(|| view! { <div class="lg-foot lg-foot-wide lg-foot-tabs">{lend}</div> }))}
            <ExportWindow form=export_loans rows=loan_rows count="ln-count" make=make_loans />
            <ExportWindow form=export_moves rows=move_rows count="ln-moves" make=make_moves />
        </div>
    }
}

/// "Lent by Ayoub", said on a page of one borrower.
pub(super) fn lent_by(lang: Lang, l: &Loan) -> Option<String> {
    by(lang, "ln-lent-by", l)
}

/// Debug pages: `#lo-*`, with Figma's samples (P9.06).
#[cfg(debug_assertions)]
#[component]
pub fn LoansPreview(state: String) -> impl IntoView {
    use super::logistics_correct::{CorrectForm, CorrectView};
    use super::logistics_notice::Notice;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut loans = sample::loans(lang);
    if state == "view" {
        loans.edits = false;
    }
    if matches!(state.as_str(), "none" | "noneview") {
        loans.edits = state == "none";
        loans.loans.clear();
    }
    let st = StoredValue::new(match state.as_str() {
        "loading" => Load::Loading,
        "error" => Load::Error("D-503".into()),
        _ => Load::Ready(loans),
    });
    let moves = StoredValue::new(match state.as_str() {
        "historyloading" => Load::Loading,
        "historyerror" => Load::Error("D-500".into()),
        "never" => Load::Ready(vec![]),
        "historycorrected" => Load::Ready(sample::moves_corrected(lang)),
        _ => Load::Ready(sample::moves(lang)),
    });
    let show = RwSignal::new(
        if state.starts_with("history")
            || state.starts_with("correct")
            || matches!(state.as_str(), "never" | "nomoves")
        {
            "history".to_string()
        } else {
            String::new()
        },
    );
    let words = RwSignal::new(match state.as_str() {
        "search" => "Arduino Uno".to_string(),
        "nothing" | "nomoves" => "raspberry".into(),
        _ => String::new(),
    });
    let said = StoredValue::new((state == "back").then(|| {
        let n = Notice::TookBack {
            n: 9,
            who: sample::volt(lang).name,
            left: 2,
            broken: 1,
            gone: 1,
        };
        (n, Some(1))
    }));
    let offline = state == "offline";
    let menu_open = state == "more";
    let exports = matches!(state.as_str(), "export" | "historyexport");
    let nothing = Callback::new(|_: ()| ());
    let with = Callback::new(|_: String| ());
    let tools = InventoryTools {
        inventory: Some(nothing),
        loans: Some(nothing),
        categories: Some(nothing),
        ..Default::default()
    };
    let actions = LoansActions {
        take_back: Callback::new(|_| ()),
        item: with,
        correct: Callback::new(|_| ()),
        borrower: with,
        lend: nothing,
        undo: Callback::new(|_| ()),
        on_retry: nothing,
        on_back: nothing,
    };
    let screen = move |phone: bool| {
        view! {
            <LoansScreen state=Signal::stored(st.get_value()) moves=Signal::stored(moves.get_value()) show=show words=words
                phone=phone offline=Signal::stored(offline) read_at=Signal::stored("10:42".to_string())
                said=Signal::stored(said.get_value()) tools=tools today="2026-12-09" actions=actions menu_open=menu_open exports=exports />
        }
        .into_any()
    };
    let correct = CorrectForm::new();
    if state.starts_with("correct") {
        let mut m = sample::moves_corrected(lang).swap_remove(2);
        if state == "correctgone" {
            m.items[0].can = Some(0);
        }
        correct.start(m);
        match state.as_str() {
            "correct" => correct.pick(1),
            "correctnot" => {
                correct.pick(1);
                correct.failed.set(Some("D-500".into()));
            }
            _ => {}
        }
    }
    let inv = StoredValue::new(sample::inventory(lang, "full"));
    let correcting = move |phone: bool| {
        view! {
            <CorrectView form=correct state=Signal::stored(Load::Ready(inv.get_value())) phone=phone offline=Signal::stored(false)
                today="2026-12-09" thumbs=sample::thumbs() on_go=nothing />
        }
    };
    let both = move |phone: bool| {
        if phone && correct.open.get() {
            return correcting(true).into_any();
        }
        view! { {screen(phone)}{(!phone).then(|| correcting(false))} }.into_any()
    };
    sample::shell(both)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::loans::Out;

    const TODAY: &str = "2026-12-09";

    fn loan(name: &str, items: &[(&str, u32)], back: Option<&str>) -> Loan {
        Loan {
            name: name.into(),
            since: "2026-11-15".into(),
            back_by: back.map(Into::into),
            items: items
                .iter()
                .map(|(name, n)| Out {
                    name: (*name).into(),
                    n: *n,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn the_count_names_the_item_searched() {
        let all = [
            loan(
                "Karim",
                &[("Ultrasonic sensor", 2), ("Arduino Uno", 1)],
                Some("2026-11-30"),
            ),
            loan("Rami", &[("Arduino Uno", 1)], None),
            loan("Lina", &[("Arduino Nano", 1)], None),
        ];
        let say = |w: &str| {
            let s = count_line(Lang::En, &matching(&all, w), w, TODAY);
            s.replace(['\u{2068}', '\u{2069}'], "")
        };
        assert_eq!(say(""), "3 loans, 1 late");
        assert_eq!(say("arduino uno"), "2 loans with Arduino Uno");
        assert_eq!(say("arduino"), "3 loans", "two different items");
        assert_eq!(say("rami"), "1 loan");
        assert!(matching(&all, "raspberry").is_empty());
    }

    #[test]
    fn the_exported_loans_have_what_is_ticked() {
        let mut l = loan("Karim", &[("Uno", 1)], Some("2026-11-30"));
        l.id = "l1".into();
        let mut c = Chosen::sample(&["ln-back-by"]);
        c.ids = vec!["l1".into()];
        c.pdf = false;
        let table = loans_table(&c, &[l], TODAY);
        assert_eq!(table.rows, [["Karim", "2026-11-30"]]);
        assert_eq!(table.heads.len(), 2);
    }
}
