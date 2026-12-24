//! The window any list exports from (P9.01 1032:389528): which rows, what is said of each,
//! PDF or CSV. A list needs four things:
//!
//! 1. `ExportForm::new("loans", &PARTS)`: what its ticks are remembered under, and the words
//!    of its parts.
//! 2. Its rows that match `form.words` (and its own filters), as `ExportRow`s.
//! 3. `make`: from what was chosen, the table (`pdf::Table`); the same one is the PDF and the
//!    CSV. Its `title` is the file's name; how many rows and the day are added here.
//! 4. `form.start(words)` from its ⋯ menu, with what is searched on the page.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wasm_bindgen::JsCast;

use super::leaving::{LeaveQuestion, Leaving};
use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, Checkbox, ChoiceGroup, ChoiceOption, Sheet, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::{media_export, people};

/// A row of the list, to tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportRow {
    /// Its own, whatever is searched.
    pub id: String,
    pub title: String,
    /// Under the title; empty for none.
    pub line: String,
}

/// What was chosen.
#[derive(Debug, Clone)]
pub struct Chosen {
    pub lang: Lang,
    /// The rows ticked, in the order they show.
    pub ids: Vec<String>,
    /// For a page to read; a spreadsheet otherwise (dates it can sort, no line breaks).
    pub pdf: bool,
    parts: Vec<&'static str>,
}

impl Chosen {
    /// For the tests of the lists: these parts, for a PDF in English.
    #[cfg(test)]
    pub fn sample(parts: &[&'static str]) -> Self {
        Self {
            lang: Lang::En,
            ids: vec![],
            pdf: true,
            parts: parts.to_vec(),
        }
    }

    /// Whether this part is ticked, by its word.
    pub fn has(&self, part: &str) -> bool {
        self.parts.contains(&part)
    }

    /// The ones of `all` that were ticked, in the order chosen.
    pub fn of<'a, T>(&self, all: &'a [T], id: impl Fn(&T) -> &str) -> Vec<&'a T> {
        let by: HashMap<&str, &T> = all.iter().map(|x| (id(x), x)).collect();
        self.ids
            .iter()
            .filter_map(|i| by.get(i.as_str()).copied())
            .collect()
    }
}

pub type Making = Pin<Box<dyn Future<Output = pdf::Table>>>;

/// A table that is ready at once.
pub fn ready(table: pdf::Table) -> Making {
    Box::pin(std::future::ready(table))
}

type Ticks = HashMap<String, ArcRwSignal<bool>>;

#[derive(Clone, Copy)]
pub struct ExportForm {
    pub open: RwSignal<bool>,
    /// The search, for the list to narrow its rows with.
    pub words: RwSignal<String>,
    list: &'static str,
    parts: StoredValue<Vec<(&'static str, RwSignal<bool>)>>,
    /// "pdf" or "csv".
    file: RwSignal<String>,
    ticks: StoredValue<Ticks>,
    busy: RwSignal<bool>,
    failed: RwSignal<bool>,
    /// What it had when it opened: the file, the parts, the search and the list's filters.
    first: RwSignal<Option<(String, Vec<bool>, String, String)>>,
}

impl ExportForm {
    /// `list` names where its parts are remembered; `parts` are their words, all ticked the
    /// first time. What every row must have (its name) is not one of them.
    pub fn new(list: &'static str, parts: &[&'static str]) -> Self {
        Self {
            open: RwSignal::new(false),
            words: RwSignal::new(String::new()),
            list,
            parts: StoredValue::new(parts.iter().map(|p| (*p, RwSignal::new(true))).collect()),
            file: RwSignal::new("pdf".into()),
            ticks: StoredValue::new(HashMap::new()),
            busy: RwSignal::new(false),
            failed: RwSignal::new(false),
            first: RwSignal::new(None),
        }
    }

    /// Opens it with what the page searches: every row ticked, the parts as last time.
    pub fn start(&self, words: String) {
        self.words.set(words);
        self.file.set("pdf".into());
        self.failed.set(false);
        let off = remembered(self.list);
        self.parts.with_value(|p| {
            for (word, on) in p {
                on.set(!off.iter().any(|o| o == word));
            }
        });
        self.ticks
            .with_value(|t| t.values().for_each(|on| on.set(true)));
        self.first.set(None);
        self.open.set(true);
    }

    fn tick(&self, id: &str) -> ArcRwSignal<bool> {
        if let Some(t) = self.ticks.with_value(|t| t.get(id).cloned()) {
            return t;
        }
        let new = ArcRwSignal::new(true);
        self.ticks
            .update_value(|t| drop(t.insert(id.to_string(), new.clone())));
        new
    }

    fn now(&self, filters: &str) -> (String, Vec<bool>, String, String) {
        let parts = self
            .parts
            .with_value(|p| p.iter().map(|(_, on)| on.get()).collect());
        (
            self.file.get(),
            parts,
            self.words.get(),
            filters.to_string(),
        )
    }
}

fn key(list: &str) -> String {
    format!("wameedh.export.{list}")
}

/// The parts left out last time, for this list on this device.
fn remembered(list: &str) -> Vec<String> {
    let kept = window().local_storage().ok().flatten();
    kept.and_then(|s| s.get_item(&key(list)).ok().flatten())
        .map(|s| s.split(' ').map(Into::into).collect())
        .unwrap_or_default()
}

fn remember(list: &str, off: &[&str]) {
    if let Ok(Some(s)) = window().local_storage() {
        let _ = s.set_item(&key(list), &off.join(" "));
    }
}

fn counted(lang: Lang, word: &str, n: usize, all: usize) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n as u32);
    a.set("all", all as u32);
    t(lang, word, Some(&a))
}

/// Names keep their own direction by marks a file has no use for.
fn unmarked(s: &str) -> String {
    s.replace(['\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}'], "")
}

/// Saves the table; false when it couldn't be made.
async fn save(lang: Lang, mut table: pdf::Table, count: &str, as_pdf: bool) -> bool {
    let cells = table.rows.iter_mut().flatten();
    for s in cells.chain(&mut table.notes) {
        *s = unmarked(s);
    }
    if !as_pdf {
        let csv = media_export::csv(&table.heads, &table.rows);
        let name = format!("{}.csv", table.title);
        people::download(&csv, &name, "text/csv;charset=utf-8");
        return true;
    }
    if table.line.is_empty() {
        let day = Day::parse(&crate::screens::tickets::today()).map(|d| d.format(lang));
        let n = counted(lang, count, table.rows.len(), table.rows.len());
        let comma = if lang == Lang::Ar { "، " } else { ", " };
        table.line = std::iter::once(n)
            .chain(day)
            .collect::<Vec<_>>()
            .join(comma);
    }
    table.line = unmarked(&table.line);
    let file = pdf::table(&table)
        .await
        .and_then(|b| media_export::made(&b, "application/pdf"));
    file.map(|b| people::save_blob(&b, &format!("{}.pdf", table.title)))
        .is_some()
}

#[component]
pub fn ExportWindow(
    form: ExportForm,
    /// Those the search and the filters keep, in the order they are exported.
    #[prop(into)]
    rows: Signal<Vec<ExportRow>>,
    /// The word that counts them, with `$n` ("inv-count": "136 items").
    count: &'static str,
    make: Callback<Chosen, Making>,
    /// The list's own filters, a `Select` each, and all their values in one text, to know
    /// when one was changed.
    #[prop(optional)]
    filters: Option<(ViewFn, Signal<String>)>,
    /// The debug pages: the question open.
    #[prop(optional)]
    asks: bool,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let (picks, picked) = match filters {
        Some((view, values)) => (Some(view), values),
        None => (None, Signal::stored(String::new())),
    };
    let on = Memo::new(move |_| {
        rows.with(|l| l.iter().filter(|r| form.tick(&r.id).get()).count())
    });
    let all = Memo::new(move |_| rows.with(Vec::len));
    let off = Memo::new(move |_| {
        form.open.get();
        form.ticks
            .with_value(|t| t.values().any(|on| !on.get()))
            // A tick made after this was read is heard through the rows' count.
            || on.get() != all.get()
    });
    // What it opened with, once the page's own filters are in.
    Effect::new(move |_| {
        if form.open.get() && form.first.with(Option::is_none) {
            form.first
                .set(Some(untrack(|| form.now(&picked.get()))));
        }
    });
    let changed = Memo::new(move |_| {
        let now = form.now(&picked.get());
        off.get()
            || form
                .first
                .with(|f| f.as_ref().is_some_and(|f| *f != now))
    });
    let leaving = Leaving::new(form.open, changed.into(), form.busy.into());
    let close = leaving.close();
    // The rows of a list nobody exports cost nothing.
    let drawn = Memo::new(move |was: Option<&bool>| form.open.get() || was == Some(&true));
    let more = RwSignal::new(false);

    let go = Callback::new(move |_: ()| {
        if form.busy.get_untracked() {
            return;
        }
        let lang = ui.lang.get_untracked();
        let ids = rows.with_untracked(|l| {
            l.iter()
                .filter(|r| form.tick(&r.id).get_untracked())
                .map(|r| r.id.clone())
                .collect()
        });
        let part = |want: bool| {
            form.parts.with_value(|p| {
                p.iter()
                    .filter(|(_, on)| on.get_untracked() == want)
                    .map(|(w, _)| *w)
                    .collect::<Vec<_>>()
            })
        };
        let chosen = Chosen {
            lang,
            ids,
            pdf: form.file.with_untracked(|f| f != "csv"),
            parts: part(true),
        };
        remember(form.list, &part(false));
        form.failed.set(false);
        form.busy.set(true);
        leptos::task::spawn_local(async move {
            let as_pdf = chosen.pdf;
            let table = make.run(chosen).await;
            let ok = save(lang, table, count, as_pdf).await;
            let _ = form.busy.try_set(false);
            let _ = form.failed.try_set(!ok);
            if ok {
                let _ = form.open.try_set(false);
            }
        });
    });

    let set_all = move |to: bool| {
        rows.with_untracked(|l| {
            for r in l {
                let t = form.tick(&r.id);
                if t.get_untracked() != to {
                    t.set(to);
                }
            }
        });
    };
    let word = move |key: &'static str, to: bool| {
        view! {
            <button type="button" class="view t-label xp-word" disabled=form.busy on:click=move |_| set_all(to)>{tr(key)}</button>
        }
    };
    let row = move |r: ExportRow| {
        let tick = RwSignal::from(form.tick(&r.id));
        // The checkbox answers its own clicks; the rest of the row is a big target for it.
        let toggle = move |ev: leptos::ev::MouseEvent| {
            let own = ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|e| e.closest(".check").ok().flatten().is_some());
            if !own && !form.busy.get_untracked() {
                tick.update(|t| *t = !*t);
            }
        };
        let line = (!r.line.is_empty())
            .then(|| view! { <span class="t-caption xp-line">{r.line.clone()}</span> });
        view! {
            <div class="xp-row" on:click=toggle>
                <Checkbox checked=tick label=r.title.clone() disabled=form.busy />
                <span class="xp-words"><span class="t-body">{r.title.clone()}</span>{line}</span>
            </div>
        }
    };
    let parts = move || {
        form.parts
            .with_value(Clone::clone)
            .into_iter()
            .map(|(word, on)| {
                let label = tr(word);
                view! {
                    <div class="xp-part">
                        <Checkbox checked=on label=label disabled=form.busy />
                        <span class="t-body" on:click=move |_| if !form.busy.get_untracked() { on.update(|o| *o = !*o) }>{label}</span>
                    </div>
                }
            })
            .collect_view()
    };
    let files = Signal::derive(move || {
        [("pdf", "xp-pdf"), ("csv", "xp-csv")]
            .map(|(v, k)| ChoiceOption {
                value: v.into(),
                label: t(ui.lang.get(), k, None),
            })
            .to_vec()
    });
    let title = tr("xp-export");
    let none = Signal::derive(move || on.get() == 0);
    let actions = move || {
        view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet disabled=form.busy on_click=close />
            <Button label=title busy=form.busy disabled=none on_click=go />
        }
        .into_any()
    };
    if asks {
        // Once what it opened with is known.
        let ask = move || {
            form.parts
                .with_value(|p| p.last().map(|(_, on)| on.set(false)));
            close.run(());
        };
        set_timeout(ask, std::time::Duration::from_millis(200));
    }
    view! {
        <Sheet open=form.open title=title form=true wide=true on_close=close actions=Box::new(actions)>
            {move || form.failed.get().then(|| view! {
                <p class="form-message form-message-error t-label-regular xp-failed" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{tr("xp-failed")}</span>
                </p>
            })}
            <div class="xp" inert=form.busy>
                <div class="xp-side">
                    <ChoiceGroup label=tr("xp-file") options=files value=form.file />
                    <p class="t-label">{tr("xp-what")}</p>
                    <div class="xp-parts" role="group" aria-label=tr("xp-what")>{parts}</div>
                </div>
                <div class="xp-which">
                    <TextField label=tr("inv-search") value=form.words kind="search" />
                    {picks.map(|p| view! {
                        // A phone has no room for them beside each other: they wait behind a word.
                        <button type="button" class="view t-label xp-more" aria-expanded=move || more.get().to_string()
                            on:click=move |_| more.update(|m| *m = !*m)>
                            {tr("xp-filters")}<IconView icon=Icon::ChevronDown size=20 />
                        </button>
                        <div class="xp-picks" class:xp-picks-open=move || more.get()>{p.run()}</div>
                    })}
                    <div class="xp-count">
                        <p class="t-caption" role="status">{move || counted(ui.lang.get(), "xp-chosen", on.get(), all.get())}</p>
                        {word("xp-all", true)}{word("xp-none", false)}
                    </div>
                    <Show when=move || drawn.get()>
                        <Show when=move || all.get() != 0 fallback=move || view! { <p class="t-body xp-nothing">{tr("xp-nothing")}</p> }>
                            <div class="xp-rows" role="group" aria-label=tr("xp-which") tabindex="-1">
                                <For each=move || rows.get() key=|r| r.clone().id let:r>{row(r)}</For>
                            </div>
                        </Show>
                    </Show>
                </div>
            </div>
        </Sheet>
        <LeaveQuestion leaving=leaving title=tr("xp-leave") stay=tr("xp-stay") />
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_chosen_keeps_its_order() {
        let c = Chosen {
            lang: Lang::En,
            ids: vec!["b".into(), "gone".into(), "a".into()],
            pdf: true,
            parts: vec!["inv-photo"],
        };
        let all = ["a".to_string(), "b".into(), "c".into()];
        assert_eq!(c.of(&all, |s| s), [&all[1], &all[0]]);
        assert!(c.has("inv-photo") && !c.has("inv-who"));
    }

    #[test]
    fn it_says_how_many() {
        assert_eq!(
            unmarked(&counted(Lang::En, "xp-chosen", 12, 136)),
            "12 of 136 chosen"
        );
        assert_eq!(
            unmarked(&counted(Lang::Ar, "xp-chosen", 12, 136)),
            "اختير 12 من 136"
        );
    }
}
