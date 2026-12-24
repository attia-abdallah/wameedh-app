//! P9.01 Inventory (section 334:41931, PC 334:41932 to 365:75993, phone 334:47948 to
//! 365:76456): what the club has, in a table or a grid, with search and filters, and the item
//! picked beside it on PC: its photo, what is in the cabinet, what is lent and who has it.
//! The photo's menu saves, changes or removes it; the page's exports what is shown.

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::logistics::{Holder, Inventory, Item};

use crate::app::Ui;
use crate::controls::{
    Button, ButtonKind, IconButton, ListCard, ListRow, RowEnd, Select, SelectOption, SkeletonRow,
    StateBlock, TextField,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::logistics_notice::{NoticeLine, Said};
use crate::screens::logistics_photo::{ItemPhoto, PhotoActions, PhotoBlock, PhotoForm};
use crate::screens::media::Thumbs;
use crate::shared::load::Load;

pub type InventoryState = Load<Inventory>;

/// "Running low" (R115) is 1 or fewer.
const LOW: u32 = 1;

/// What opens the screens around the inventory; one that is `None` isn't built yet and shows
/// nothing.
#[derive(Clone, Copy, Default)]
pub struct InventoryTools {
    /// Back to the inventory from another tab.
    pub inventory: Option<Callback<()>>,
    pub loans: Option<Callback<()>>,
    pub categories: Option<Callback<()>>,
    pub add: Option<Callback<()>>,
    pub from_file: Option<Callback<()>>,
    pub template: Option<Callback<()>>,
    /// With the item's id.
    pub lend: Option<Callback<String>>,
    pub item: Option<Callback<String>>,
    pub edit: Option<Callback<String>>,
    /// With the loan's id.
    pub loan: Option<Callback<String>>,
    /// What was just pardoned of an item, by its id.
    pub told: Option<Callback<String, Option<String>>>,
}

/// What is typed and picked above the list; it stays while an item's page is open.
#[derive(Clone, Copy)]
pub struct Find {
    pub words: RwSignal<String>,
    pub category: RwSignal<String>,
    pub stock: RwSignal<String>,
    pub lent: RwSignal<String>,
}

impl Find {
    pub fn new() -> Self {
        let text = || RwSignal::new(String::new());
        Self {
            words: text(),
            category: text(),
            stock: text(),
            lent: text(),
        }
    }

    pub fn clear(&self) {
        for f in [self.words, self.category, self.stock, self.lent] {
            f.set(String::new());
        }
    }
}

impl Default for Find {
    fn default() -> Self {
        Self::new()
    }
}

/// Which items show.
#[derive(Debug, Clone, Default, PartialEq)]
struct Filter {
    words: String,
    /// A category's id; empty is All.
    category: String,
    /// "low" or "none"; empty is Any.
    stock: String,
    /// "out" or "in"; empty is Any.
    lent: String,
}

impl Filter {
    fn picks(&self) -> bool {
        !(self.category.is_empty() && self.stock.is_empty() && self.lent.is_empty())
    }
    fn narrows(&self) -> bool {
        self.picks() || !self.words.trim().is_empty()
    }
}

/// The items the filter keeps, in the same order. Every word typed is in the item's code,
/// name or category, whatever its capitals and accents; the code also without its dash.
fn matching(inv: &Inventory, f: &Filter) -> Vec<Item> {
    use crate::screens::search::plain;
    let words: Vec<String> = f
        .words
        .split_whitespace()
        .map(crate::screens::search::plain)
        .collect();
    inv.items
        .iter()
        .filter(|i| {
            let here = i.in_cabinet();
            let kept = (f.category.is_empty() || i.category.as_deref() == Some(&f.category))
                && match f.stock.as_str() {
                    "low" => here <= LOW,
                    "none" => here == 0,
                    _ => true,
                }
                && match f.lent.as_str() {
                    "out" => i.lent > 0,
                    "in" => i.lent == 0,
                    _ => true,
                };
            if !kept || words.is_empty() {
                return kept;
            }
            let category = inv.category_of(i).map_or("", |c| c.name.as_str());
            let text = plain(&format!(
                "{} {} {} {category}",
                i.code,
                i.code.replace('-', ""),
                i.name
            ));
            words.iter().all(|w| text.contains(w.as_str()))
        })
        .cloned()
        .collect()
}

pub(super) fn with_n(lang: Lang, key: &str, n: u32) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, key, Some(&a))
}

/// "D-503" never breaks at its dash.
pub(super) fn one_piece(code: &str) -> String {
    code.replace('-', "\u{2060}-\u{2060}")
}

pub(super) fn comma(lang: Lang) -> &'static str {
    if lang == Lang::Ar { "، " } else { ", " }
}

/// "12 in the cabinet, 3 lent"; nothing about lending when nothing is lent.
fn stock_line(lang: Lang, i: &Item) -> String {
    let here = with_n(lang, "inv-here", i.in_cabinet());
    if i.lent == 0 {
        here
    } else {
        format!(
            "{here}{}{}",
            comma(lang),
            with_n(lang, "inv-lent-n", i.lent)
        )
    }
}

/// "Hack It 2027. Since Mon 7 Dec"; another year says which.
pub(super) fn since_line(lang: Lang, h: &Holder, this_year: i32) -> String {
    let since = Day::parse(&h.since).map(|d| {
        let day = if d.year == this_year {
            d.short_with_weekday(lang)
        } else {
            d.format_with_weekday(lang)
        };
        let mut a = FluentArgs::new();
        a.set("day", super::logistics_words::first(lang, d, day));
        t(lang, "inv-since", Some(&a))
    });
    let purpose = h
        .purpose
        .iter()
        .map(|p| p.trim_end_matches('.').to_string());
    super::logistics_words::sentences(purpose.chain(since))
}

type Heads = Vec<(String, f64)>;

/// The list's headings and rows. The CSV has the columns "Add from a file" reads (R112), so
/// it can be added again; the PDF says what is in the cabinet and lent.
fn export_rows(
    lang: Lang,
    inv: &Inventory,
    items: &[Item],
    as_pdf: bool,
) -> (Heads, Vec<Vec<String>>) {
    let heads: &[(&str, f64)] = if as_pdf {
        &[
            ("inv-code", 1.1),
            ("inv-name", 3.0),
            ("inv-category", 2.0),
            ("inv-cabinet", 1.2),
            ("inv-lent", 0.8),
        ]
    } else {
        &[
            ("inv-code", 1.0),
            ("inv-name", 1.0),
            ("inv-category", 1.0),
            ("inv-how-many", 1.0),
            ("inv-description", 1.0),
            ("inv-photo", 1.0),
        ]
    };
    let heads = heads.iter().map(|(k, w)| (t(lang, k, None), *w)).collect();
    let rows = items
        .iter()
        .map(|i| {
            let category = inv.category_of(i).map_or(String::new(), |c| c.name.clone());
            let mut row = vec![i.code.clone(), i.name.clone(), category];
            if as_pdf {
                row.push(i.in_cabinet().to_string());
                row.push(if i.lent > 0 {
                    i.lent.to_string()
                } else {
                    String::new()
                });
            } else {
                row.push(i.total.to_string());
                row.push(i.description.clone().unwrap_or_default());
                row.push(i.photo_name.clone().unwrap_or_default());
            }
            row
        })
        .collect();
    (heads, rows)
}

/// Makes the list and saves it; false when it couldn't be made.
async fn export(lang: Lang, inv: Inventory, items: Vec<Item>, as_pdf: bool) -> bool {
    use crate::screens::{media_export, people};
    let (heads, rows) = export_rows(lang, &inv, &items, as_pdf);
    let name = t(lang, "inv-title", None);
    if !as_pdf {
        people::download(
            &media_export::csv(&heads, &rows),
            &format!("{name}.csv"),
            "text/csv;charset=utf-8",
        );
        return true;
    }
    let day = Day::parse(&crate::screens::tickets::today()).map(|d| d.format(lang));
    let line = std::iter::once(with_n(lang, "inv-count", items.len() as u32))
        .chain(day)
        .collect::<Vec<_>>()
        .join(comma(lang));
    let table = pdf::Table {
        title: name.clone(),
        line,
        heads,
        rows,
        rtl: lang == Lang::Ar,
    };
    let blob = pdf::table(&table)
        .await
        .and_then(|b| media_export::made(&b, "application/pdf"));
    match blob {
        Some(b) => {
            people::save_blob(&b, &format!("{name}.pdf"));
            true
        }
        None => false,
    }
}

#[component]
pub fn InventoryScreen(
    #[prop(into)] state: Signal<InventoryState>,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    /// When what shows was read ("10:42").
    #[prop(into)]
    read_at: Signal<String>,
    /// The item picked, on PC.
    open: RwSignal<Option<String>>,
    /// The grid instead of the list; the device remembers it.
    grid: RwSignal<bool>,
    find: Find,
    tools: InventoryTools,
    thumbs: Thumbs,
    form: PhotoForm,
    photo: PhotoActions,
    said: Signal<Said>,
    on_undo: Callback<u32>,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// The debug pages: the menu that is open.
    #[prop(optional)]
    start: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let Find {
        words,
        category,
        stock,
        lent,
    } = find;
    let menu = RwSignal::new(start == "more");
    let photo_menu = RwSignal::new(start == "photo");
    let export_failed = RwSignal::new(false);

    let filter = Memo::new(move |_| Filter {
        words: words.get(),
        category: category.get(),
        stock: stock.get(),
        lent: lent.get(),
    });
    let shown = Memo::new(move |_| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => filter.with(|f| matching(inv, f)),
            _ => Vec::new(),
        })
    });
    let picked = Memo::new(move |_| {
        let id = open.get().filter(|_| !phone)?;
        shown.with(|l| l.iter().find(|i| i.id == id).cloned())
    });
    let beside = Memo::new(move |_| picked.with(Option::is_some));
    let loading = Memo::new(move |_| state.with(|s| matches!(s, InventoryState::Loading)));
    let full = Memo::new(move |_| {
        state.with(|s| matches!(s, InventoryState::Ready(i) if !i.items.is_empty()))
    });
    let edits = Memo::new(move |_| {
        // Before it is read, what most people here may do: nothing jumps in or out.
        state.with(|s| !matches!(s, InventoryState::Ready(i) if !i.edits))
    });
    let export_to = move |as_pdf: bool| {
        menu.set(false);
        export_failed.set(false);
        let InventoryState::Ready(inv) = state.get_untracked() else {
            return;
        };
        let items = shown.get_untracked();
        leptos::task::spawn_local(async move {
            if !export(ui.lang.get_untracked(), inv, items, as_pdf).await {
                let _ = export_failed.try_set(true);
            }
        });
    };

    let out = Signal::derive(move || {
        state.with(|s| match s {
            InventoryState::Ready(i) => i.out,
            _ => 0,
        })
    });
    let views = move || {
        tabs(
            ui.lang.get(),
            out.get(),
            phone,
            LogisticsTab::Inventory,
            tools,
        )
    };
    let menu_row = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body"
                on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    // Nothing to export and nothing to add: no menu.
    let has_menu = Memo::new(move |_| {
        full.get() || (edits.get() && (tools.from_file.is_some() || tools.template.is_some()))
    });
    let more = move || {
        has_menu.get().then(|| view! {
            <span class="menu-anchor" on:keydown=move |ev| if ev.key() == "Escape" && menu.get_untracked() { ev.stop_propagation(); menu.set(false) }>
                <IconButton icon=Icon::More label=tr("inv-more") on_click=Callback::new(move |_| menu.update(|o| *o = !*o)) />
                <Show when=move || menu.get()>
                    <div class="menu-away" on:click=move |_| menu.set(false)></div>
                    <div class="menu md-menu lg-menu" role="menu" aria-label=tr("inv-more")>
                        // A phone has no room for it above the list.
                        {move || (phone && full.get() && edits.get() && !offline.get())
                            .then(|| tools.add.map(|go| menu_row("inv-add", go)))}
                        {move || full.get().then(|| view! {
                            {menu_row("inv-pdf", Callback::new(move |_| export_to(true)))}
                            {menu_row("inv-csv", Callback::new(move |_| export_to(false)))}
                        })}
                        {move || edits.get().then(|| view! {
                            {(!offline.get()).then(|| tools.from_file.map(|go| menu_row("inv-from-file", go)))}
                            {tools.template.map(|go| menu_row("inv-template", go))}
                        })}
                    </div>
                </Show>
            </span>
        })
    };
    // One blue action: Lend, while an item is open (R144).
    let add = move || {
        tools.add.filter(|_| !phone && edits.get()).map(|go| {
            let kind = if beside.get() {
                ButtonKind::Secondary
            } else {
                ButtonKind::Primary
            };
            view! { <Button label=tr("inv-add") kind=kind disabled=offline on_click=go /> }
        })
    };
    let switch = move || {
        let half = move |key: &'static str, icon: Icon, is_grid: bool| {
            view! {
                <button type="button" class="lg-switch" aria-label=tr(key)
                    aria-pressed=move || (grid.get() == is_grid).to_string()
                    on:click=move |_| grid.set(is_grid)>
                    <IconView icon=icon size=20 />
                </button>
            }
        };
        view! {
            <div class="lg-switches" role="group" aria-label=tr("inv-view")>
                {half("inv-grid", Icon::Cards, true)}
                {half("inv-list", Icon::List, false)}
            </div>
        }
    };

    // Search, and on PC the filters and the switch.
    let options = move |all: &'static str, list: &'static [(&'static str, &'static str)]| {
        Signal::derive(move || {
            let lang = ui.lang.get();
            std::iter::once(("", all))
                .chain(list.iter().copied())
                .map(|(v, k)| SelectOption {
                    value: v.into(),
                    label: t(lang, k, None),
                })
                .collect::<Vec<_>>()
        })
    };
    let categories = Signal::derive(move || {
        let mut all = vec![SelectOption {
            value: String::new(),
            label: t(ui.lang.get(), "inv-all", None),
        }];
        state.with(|s| {
            if let InventoryState::Ready(i) = s {
                // One without items would only show nothing.
                all.extend(
                    i.categories
                        .iter()
                        .filter(|c| {
                            i.items
                                .iter()
                                .any(|x| x.category.as_deref() == Some(c.id.as_str()))
                        })
                        .map(|c| SelectOption {
                            value: c.id.clone(),
                            label: c.name.clone(),
                        }),
                );
            }
        });
        all
    });
    let filters = move || {
        if phone {
            return view! {
                <TextField label=tr("inv-search") value=words kind="search" />
            }
            .into_any();
        }
        view! {
            <div class="lg-filters">
                <div class="lg-search"><TextField label=tr("inv-search") value=words kind="search" /></div>
                <div class="lg-pick"><Select label=tr("inv-category") options=categories value=category /></div>
                <div class="lg-pick"><Select label=tr("inv-stock") value=stock
                    options=options("inv-any", &[("low", "inv-low"), ("none", "inv-stock-none")]) /></div>
                <div class="lg-pick"><Select label=tr("inv-lent") value=lent
                    options=options("inv-any", &[("out", "inv-lent-out"), ("in", "inv-lent-in")]) /></div>
                {switch()}
            </div>
        }
        .into_any()
    };
    let show_filters = Memo::new(move |_| full.get() || (loading.get() && !phone));
    let count = move || {
        // The Lent filter says it all in its own column; the frames count the others.
        let n = shown.with(Vec::len) as u32;
        (full.get() && n > 0 && filter.with(Filter::narrows)).then(|| {
            view! { <p class="t-caption lg-count" role="status">{with_n(ui.lang.get(), "inv-count", n)}</p> }
        })
    };

    let photo_of = move |i: &Item, class: &'static str| {
        let (id, p) = (i.id.clone(), i.photo.clone()?);
        (!form.is_removed(&id))
            .then(|| view! { <ItemPhoto item=id photo=p thumbs=thumbs class=class /> })
    };
    let category_name = move |i: &Item| {
        state.with_untracked(|s| match s {
            InventoryState::Ready(inv) => inv.category_of(i).map(|c| c.name.clone()),
            _ => None,
        })
    };
    // Again on the picked one closes it.
    let toggle = move |id: &str| {
        photo_menu.set(false);
        open.update(|o| *o = (o.as_deref() != Some(id)).then(|| id.to_string()));
    };
    let table = move || {
        let rows = shown.get().into_iter().map(|i| {
            let id = StoredValue::new(i.id.clone());
            let on = Memo::new(move |_| open.with(|o| id.with_value(|id| o.as_ref() == Some(id))));
            let small = {
                let i = i.clone();
                move || photo_of(&i, "lg-photo-row")
            };
            view! {
                <div class="lg-row" role="row" tabindex="0" class:lg-on=on aria-selected=move || on.get().to_string()
                    on:click=move |_| id.with_value(|id| toggle(id))
                    on:keydown=move |ev: leptos::ev::KeyboardEvent| {
                        if ev.key() == "Enter" || ev.key() == " " { ev.prevent_default(); id.with_value(|id| toggle(id)) }
                    }>
                    <span role="cell">{small}</span>
                    <span role="cell" class="lg-code lg-own">{i.code.clone()}</span>
                    <span role="cell" class="t-body-strong lg-name lg-own">{i.name.clone()}</span>
                    <span role="cell" class="t-body lg-category lg-own">{category_name(&i)}</span>
                    <span role="cell" class="t-body">{i.in_cabinet().to_string()}</span>
                    <span role="cell" class="t-body">{(i.lent > 0).then(|| i.lent.to_string())}</span>
                </div>
            }
        }).collect_view();
        view! {
            <div class="lg-table" role="table" aria-label=tr("inv-title")>
                <div class="lg-row lg-head t-label" role="row">
                    <span role="columnheader" aria-label=tr("inv-photo")></span>
                    <span role="columnheader">{tr("inv-code")}</span>
                    <span role="columnheader">{tr("inv-name")}</span>
                    <span role="columnheader">{tr("inv-category")}</span>
                    <span role="columnheader">{tr("inv-cabinet")}</span>
                    <span role="columnheader">{tr("inv-lent")}</span>
                </div>
                {rows}
            </div>
        }
    };
    // A phone opens the item's own page (P9.02); until it is built a row only says.
    let line = move |i: Item| {
        let lang = ui.lang.get();
        let id = i.id.clone();
        let small = {
            let i = i.clone();
            move || photo_of(&i, "lg-photo-line")
        };
        let text = view! {
            <span class="lg-line-photo">{small}</span>
            <span class="lg-line-text">
                <span class="t-body-strong lg-name lg-own">{i.name.clone()}</span>
                <span class="t-caption lg-copy"><bdi class="mono" dir="ltr">{i.code.clone()}</bdi>{comma(lang)}{stock_line(lang, &i)}</span>
            </span>
        };
        match tools.item {
            Some(go) => view! {
                <button type="button" class="lg-line" on:click=move |_| go.run(id.clone())>
                    {text}<IconView icon=Icon::Chevron size=24 />
                </button>
            }
            .into_any(),
            None => view! { <div class="lg-line">{text}</div> }.into_any(),
        }
    };
    let cards = move || {
        let lang = ui.lang.get();
        let all = shown.get().into_iter().map(|i| {
            let id = StoredValue::new(i.id.clone());
            let on = Memo::new(move |_| !phone && open.with(|o| id.with_value(|id| o.as_ref() == Some(id))));
            let big = {
                let i = i.clone();
                move || photo_of(&i, "lg-photo-card")
            };
            let inside = view! {
                <span class="lg-card-photo">{big}</span>
                <span class="lg-card-text">
                    <span class="t-caption lg-card-code lg-own">{i.code.clone()}</span>
                    <span class="t-body-strong lg-name lg-own">{i.name.clone()}</span>
                    <span class="t-caption lg-copy">{stock_line(lang, &i)}</span>
                </span>
            };
            let go = match (phone, tools.item) {
                (true, None) => return view! { <div class="lg-card">{inside}</div> }.into_any(),
                (true, item) => item,
                (false, _) => None,
            };
            view! {
                <button type="button" class="lg-card" class:lg-on=on aria-pressed=move || (!phone).then(|| on.get().to_string())
                    on:click=move |_| id.with_value(|id| match go {
                        Some(go) => go.run(id.clone()),
                        None => toggle(id),
                    })>{inside}</button>
            }
            .into_any()
        }).collect_view();
        view! { <div class="lg-cards">{all}</div> }
    };

    let none_shown = move || {
        let lang = ui.lang.get();
        let f = filter.get();
        if f.picks() {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "inv-no-match", None) body=t(lang, "inv-no-match-body", None)
                    action=Box::new(move || view! {
                        <Button label=tr("inv-clear") kind=ButtonKind::Secondary on_click=Callback::new(move |_| find.clear()) />
                    }.into_any()) />
            }
            .into_any();
        }
        let mut a = FluentArgs::new();
        a.set("q", f.words.trim().to_string());
        let title = t(lang, "inv-nothing", Some(&a));
        match tools.add.filter(|_| edits.get()) {
            Some(go) => view! {
                <StateBlock icon=Icon::Workshop title=title body=t(lang, "inv-nothing-add", None)
                    action=Box::new(move || view! {
                        <Button label=tr("inv-add") kind=ButtonKind::Secondary disabled=offline on_click=go />
                    }.into_any()) />
            }
            .into_any(),
            None => view! {
                <StateBlock icon=Icon::Workshop title=title body=t(lang, "inv-nothing-body", None) />
            }
            .into_any(),
        }
    };
    let body = move || {
        let lang = ui.lang.get();
        if loading.get() {
            let n = if phone { 8 } else { 10 };
            return view! {
                <div class="lg-loading" aria-busy="true">{(0..n).map(|_| view! { <SkeletonRow /> }).collect_view()}</div>
            }
            .into_any();
        }
        if let Some(code) = state.with(|s| match s {
            InventoryState::Error(c) => Some(c.clone()),
            _ => None,
        }) {
            let mut a = FluentArgs::new();
            a.set("code", one_piece(&code));
            // Without a connection it says so; anything else is the server's.
            let key = if code == "D-503" {
                "inv-error"
            } else {
                "server-error"
            };
            return view! {
                <StateBlock icon=Icon::Alert title=t(lang, "inv-error-title", None) body=t(lang, key, Some(&a))
                    action=Box::new(move || view! {
                        <Button label=tr("me-retry") kind=ButtonKind::Secondary on_click=on_retry />
                    }.into_any()) />
            }
            .into_any();
        }
        if !full.get() {
            // PC has Add an item above already, so its block offers the file.
            let go = if phone {
                tools.add.map(|g| ("inv-add", g))
            } else {
                tools.from_file.map(|g| ("inv-from-file", g))
            };
            return match go.filter(|_| edits.get()) {
                Some((key, go)) => view! {
                    <StateBlock icon=Icon::Workshop title=t(lang, "inv-none", None) body=t(lang, "inv-none-body", None)
                        action=Box::new(move || view! {
                            <Button label=tr(key) kind=ButtonKind::Secondary disabled=offline on_click=go />
                        }.into_any()) />
                }
                .into_any(),
                None => view! {
                    <StateBlock icon=Icon::Workshop title=t(lang, "inv-none", None) body=t(lang, "inv-none-here", None) />
                }
                .into_any(),
            };
        }
        if shown.with(Vec::is_empty) {
            none_shown().into_any()
        } else if grid.get() {
            cards().into_any()
        } else if phone {
            view! { <div class="lg-lines">{shown.get().into_iter().map(line).collect_view()}</div> }
                .into_any()
        } else {
            table().into_any()
        }
    };
    let export_error = move || {
        export_failed.get().then(|| {
            let mut a = FluentArgs::new();
            a.set("code", "F-500");
            view! {
                <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "mx-list-failed", Some(&a))}</span>
                </p>
            }
        })
    };
    let panel = move || {
        beside.get().then(|| {
            view! {
                <ItemPanel item=Signal::derive(move || picked.get()) category=Signal::derive(move || picked.get().and_then(|i| category_name(&i)))
                    edits=edits offline=offline tools=tools thumbs=thumbs form=form photo=photo menu=photo_menu />
            }
        })
    };
    let title = view! { <h1 class="t-large-title lg-title">{tr("inv-logistics")}</h1> };
    let head = if phone {
        view! {
            <nav class="lg-nav">
                <IconButton icon=Icon::Back label=tr("go-back") on_click=on_back />
                {switch()}
                {more}
            </nav>
            {title}
            {views}
        }
        .into_any()
    } else {
        view! { <header class="lg-top">{title}{views}<span class="lg-space"></span>{more}{add}</header> }
            .into_any()
    };
    view! {
        <div class="lg" class:lg-phone=phone
            on:click=move |ev| if crate::screens::shell::on_empty(&ev) { open.set(None) }
            on:keydown=move |ev| if ev.key() == "Escape" { open.set(None) }>
            <div class="lg-main">
                {head}
                {offline_line(ui, offline, read_at, full.into(), "inv-offline")}
                <NoticeLine said=said on_undo=on_undo />
                {export_error}
                <Show when=move || show_filters.get()>{filters()}</Show>
                {count}
                {body}
            </div>
            {panel}
        </div>
    }
}

/// The parts of Logistics, side by side in its heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LogisticsTab {
    Inventory,
    Loans,
    Categories,
}

/// Inventory, Loans, Categories: those that are built. "Inventory" alone would be a choice of
/// one, so then there are none.
pub(super) fn tabs(
    lang: Lang,
    out: u32,
    phone: bool,
    on: LogisticsTab,
    tools: InventoryTools,
) -> Option<impl IntoView> {
    let loans = if out > 0 && !phone {
        with_n(lang, "inv-loans-out", out)
    } else {
        t(lang, "inv-loans", None)
    };
    let word = move |label: String, is_on: bool, go: Option<Callback<()>>| {
        view! {
            <button type="button" role="tab" class="view t-label" aria-selected=is_on.to_string()
                on:click=move |_| if let Some(go) = go.filter(|_| !is_on) { go.run(()) }>{label}</button>
        }
    };
    (tools.loans.is_some() || tools.categories.is_some()).then(|| {
        view! {
            <div class="views" role="tablist">
                {word(t(lang, "inv-title", None), on == LogisticsTab::Inventory, tools.inventory)}
                {tools.loans.map(|go| word(loans, on == LogisticsTab::Loans, Some(go)))}
                {tools.categories.map(|go| word(t(lang, "inv-categories", None), on == LogisticsTab::Categories, Some(go)))}
            </div>
        }
    })
}

/// "Offline. This is the inventory from 10:42", over what was read.
pub(super) fn offline_line(
    ui: Ui,
    offline: Signal<bool>,
    read_at: Signal<String>,
    // There is something under it.
    full: Signal<bool>,
    key: &'static str,
) -> impl IntoView {
    move || {
        (offline.get() && full.get()).then(|| {
            let mut a = FluentArgs::new();
            a.set("at", read_at.get());
            view! {
                <p class="form-message t-label-regular lg-message" role="status">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), key, Some(&a))}</span>
                </p>
            }
        })
    }
}

/// What is in the cabinet, what is lent, and who has it. `on_loan` opens a loan.
pub(super) fn stock_cards(
    lang: Lang,
    i: &Item,
    on_loan: Option<Callback<String>>,
) -> impl IntoView + use<> {
    let mut a = FluentArgs::new();
    a.set("here", i.in_cabinet());
    a.set("total", i.total);
    let fact = move |key: &str, value: String| {
        view! {
            <div class="row"><span class="row-text t-body">{t(lang, key, None)}</span><span class="row-value t-body">{value}</span></div>
        }
    };
    let lent = if i.lent == 0 {
        t(lang, "inv-lent-none", None)
    } else {
        i.lent.to_string()
    };
    let year = js_sys::Date::new_0().get_full_year() as i32;
    let who = i.who.iter().map(|h| {
        let mut a = FluentArgs::new();
        a.set("name", h.name.clone());
        a.set("n", h.n);
        let title = t(lang, "inv-holder", Some(&a));
        let caption = since_line(lang, h, year);
        let loan = h.loan.clone();
        match on_loan {
            Some(go) => view! {
                <ListRow title=title caption=caption end=RowEnd::Chevron on_click=Callback::new(move |_| go.run(loan.clone())) />
            }
            .into_any(),
            None => view! {
                <div class="row"><span class="row-text">
                    <span class="row-title t-body">{title}</span><span class="row-caption t-caption">{caption}</span>
                </span></div>
            }
            .into_any(),
        }
    }).collect_view();
    view! {
        <ListCard>
            {fact("inv-cabinet", t(lang, "inv-of", Some(&a)))}
            {fact("inv-lent", lent)}
        </ListCard>
        {(!i.who.is_empty()).then(|| view! {
            <h3 class="t-label lg-copy">{t(lang, "inv-who", None)}</h3>
            <ListCard>{who}</ListCard>
        })}
    }
}

/// The item picked, beside the list (334:41932): 400 wide on Surface, 24 in, 12 between.
#[component]
fn ItemPanel(
    item: Signal<Option<Item>>,
    category: Signal<Option<String>>,
    #[prop(into)] edits: Signal<bool>,
    offline: Signal<bool>,
    tools: InventoryTools,
    thumbs: Thumbs,
    form: PhotoForm,
    photo: PhotoActions,
    /// The photo's menu.
    menu: RwSignal<bool>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let id =
        Memo::new(move |_| item.with(|i| i.as_ref().map(|i| i.id.clone()).unwrap_or_default()));
    let facts = move || {
        let i = item.get()?;
        let lang = ui.lang.get();
        Some(view! {
            <p class="lg-code lg-own">{i.code.clone()}</p>
            <h2 class="t-title lg-own">{i.name.clone()}</h2>
            {category.get().map(|c| view! { <p class="t-body lg-copy lg-own">{c}</p> })}
            {i.description.clone().map(|d| view! { <p class="t-body lg-description lg-own">{d}</p> })}
            {tools.told.and_then(|f| f.run(i.id.clone())).map(|words| view! {
                <p class="form-message t-label-regular lg-message lg-told">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{words}</span>
                </p>
            })}
            {stock_cards(lang, &i, tools.loan)}
        })
    };
    let on_item = move |go: Callback<String>| Callback::new(move |_| go.run(id.get_untracked()));
    let actions = move || {
        let e = edits.get();
        let (lend, edit) = (tools.lend.filter(|_| e), tools.edit.filter(|_| e));
        (lend.is_some() || edit.is_some() || tools.item.is_some()).then(|| view! {
            <div class="lg-actions">
                {lend.map(|go| view! { <Button label=tr("inv-lend") disabled=offline on_click=on_item(go) /> })}
                {tools.item.map(|go| view! { <Button label=tr("inv-open") kind=ButtonKind::Secondary on_click=on_item(go) /> })}
                {edit.map(|go| view! { <Button label=tr("inv-edit") kind=ButtonKind::Quiet disabled=offline on_click=on_item(go) /> })}
            </div>
        })
    };
    view! {
        <aside class="lg-panel" aria-label=tr("inv-item")>
            <PhotoBlock item=item edits=edits offline=offline phone=false thumbs=thumbs form=form photo=photo menu=menu class="lg-photo-panel" />
            {facts}
            {actions}
        </aside>
    }
}

/// Debug pages: `#inv-*`, with Figma's samples (P9.01) and the design's stand-in photos.
#[cfg(debug_assertions)]
#[component]
pub fn InventoryPreview(state: String) -> impl IntoView {
    use super::logistics_notice::Notice;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut inv = sample::inventory(lang, &state);
    if state == "pardoned" {
        sample::pardon(&mut inv);
    }
    let st = match state.as_str() {
        "loading" => InventoryState::Loading,
        "error" => InventoryState::Error("D-503".into()),
        _ => InventoryState::Ready(inv),
    };
    let form = PhotoForm::new();
    use crate::controls::UploadState;
    use crate::screens::logistics_photo::{Sending, refused};
    let sending = |name: &str, state: UploadState| {
        form.sending.set(Some(Sending {
            item: "MCU-001".into(),
            name: name.into(),
            state,
        }));
    };
    match state.as_str() {
        "uploading" => sending("uno-front.jpg, 3.1 MB", UploadState::Uploading(62)),
        "stopped" => sending("uno-front.jpg, 3.1 MB", refused(lang, "F-500")),
        "big" => sending("uno-front.png, 31.2 MB", refused(lang, "F-413")),
        "wrong" => sending("uno-front.pdf", refused(lang, "F-415")),
        "removed" => form.removed.set(vec![("MCU-001".into(), 0)]),
        "notremoved" => form.failed.set(Some((
            "MCU-001".into(),
            "inv-photo-not-removed",
            "D-503".into(),
        ))),
        "notsaved" => form.failed.set(Some((
            "MCU-001".into(),
            "inv-photo-not-saved",
            "D-503".into(),
        ))),
        _ => {}
    }
    let open = RwSignal::new(match state.as_str() {
        "nolent" => Some("MCU-003".to_string()),
        "nophoto" => Some("MCU-004".to_string()),
        "search" => Some("MOT-001".to_string()),
        "low" | "nothing" | "nomatch" | "loading" | "error" | "offline" | "none" | "closed"
        | "gone" => None,
        _ => Some("MCU-001".to_string()),
    });
    let start: &'static str = match state.as_str() {
        "search" => "search",
        "nothing" => "nothing",
        "nomatch" => "nomatch",
        "low" => "low",
        "lent" => "lent",
        "more" => "more",
        "photo" => "photo",
        _ => "",
    };
    let grid = RwSignal::new(state == "grid");
    let find = Find::new();
    match start {
        "search" => find.words.set("servo".into()),
        "nothing" => find.words.set("raspberry".into()),
        "nomatch" => find.category.set("SEN".into()),
        "lent" => find.lent.set("out".into()),
        _ => {}
    }
    if matches!(start, "low" | "nomatch") {
        find.stock.set("low".into());
    }
    let offline = state == "offline";
    // What is live before adding from a file is built (P9.10).
    let live = matches!(state.as_str(), "live" | "view");
    let nothing = Callback::new(|_: ()| ());
    let with = Callback::new(|_: String| ());
    let tools = InventoryTools {
        inventory: Some(nothing),
        loans: Some(nothing),
        categories: Some(nothing),
        add: Some(nothing),
        from_file: (!live).then_some(nothing),
        template: (!live).then_some(nothing),
        lend: Some(with),
        item: Some(with),
        edit: Some(with),
        loan: Some(with),
        told: (state == "pardoned").then(|| Callback::new(sample::told)),
    };
    let thumbs = sample::thumbs();
    let photo = PhotoActions {
        save: Callback::new(|_| ()),
        send: with,
        remove: Callback::new(move |i: String| form.removed.update(|l| l.push((i, 0)))),
        undo: Callback::new(move |i: String| form.removed.update(|l| l.retain(|(x, _)| *x != i))),
    };
    // Added to the item that had the code (386:46052); one taken out, with its Undo.
    let said = StoredValue::new(match state.as_str() {
        "added" => Some((
            Notice::AddedTo {
                n: 15,
                name: "ESP32".into(),
                code: "MCU-002".into(),
                dropped: Some("Arduino Uno".into()),
            },
            None,
        )),
        "gone" => Some((
            Notice::Removed {
                name: "Arduino Uno".into(),
            },
            Some(1),
        )),
        "notgone" => Some((
            Notice::NotRemoved {
                name: "Arduino Uno".into(),
                code: "D-500".into(),
            },
            None,
        )),
        "justlent" => Some((
            Notice::Lent {
                n: 6,
                who: sample::volt(lang).name,
            },
            Some(1),
        )),
        "pardoned" => Some((
            Notice::TookBack {
                n: 9,
                who: sample::volt(lang).name,
                left: 3,
            },
            Some(1),
        )),
        "nophotosent" => Some((
            Notice::WithoutPhoto {
                name: "Arduino Uno".into(),
                code: "F-502".into(),
            },
            None,
        )),
        _ => None,
    });
    let st = StoredValue::new(st);
    let screen = move |phone: bool| {
        view! {
            <InventoryScreen state=Signal::stored(st.get_value()) phone=phone offline=Signal::stored(offline)
                read_at=Signal::stored("10:42".to_string()) open=open grid=grid find=find tools=tools thumbs=thumbs form=form
                photo=photo said=Signal::stored(said.get_value()) on_undo=Callback::new(|_| ()) on_retry=nothing on_back=nothing start=start />
        }
        .into_any()
    };
    sample::shell(screen)
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::Category;

    fn item(code: &str, name: &str, total: u32, lent: u32) -> Item {
        Item {
            id: code.into(),
            code: code.into(),
            name: name.into(),
            category: Some(code[..3].into()),
            description: None,
            total,
            lent,
            photo: None,
            photo_name: None,
            who: vec![],
            fields: vec![],
        }
    }
    fn inventory() -> Inventory {
        Inventory {
            edits: true,
            out: 1,
            categories: vec![
                Category {
                    id: "MCU".into(),
                    code: "MCU".into(),
                    name: "Microcontrôleurs".into(),
                },
                Category {
                    id: "MOT".into(),
                    code: "MOT".into(),
                    name: "Motors".into(),
                },
            ],
            items: vec![
                item("MCU-001", "Arduino Uno", 15, 3),
                item("MCU-004", "Arduino Nano", 1, 1),
                item("MOT-001", "Mini servo motor", 1, 0),
            ],
        }
    }
    fn codes(f: Filter) -> Vec<String> {
        matching(&inventory(), &f)
            .into_iter()
            .map(|i| i.code)
            .collect()
    }
    fn words(w: &str) -> Vec<String> {
        codes(Filter {
            words: w.into(),
            ..Default::default()
        })
    }

    #[test]
    fn search_finds_names_codes_and_categories() {
        assert_eq!(words("  "), ["MCU-001", "MCU-004", "MOT-001"]);
        assert_eq!(words("SERVO"), ["MOT-001"]);
        assert_eq!(words("mcu001"), ["MCU-001"]);
        assert_eq!(words("nano arduino"), ["MCU-004"], "every word, any order");
        assert_eq!(words("microcontroleurs"), ["MCU-001", "MCU-004"]);
        assert!(words("raspberry").is_empty());
    }

    #[test]
    fn the_filters_narrow_together() {
        let f = |category: &str, stock: &str, lent: &str| {
            codes(Filter {
                category: category.into(),
                stock: stock.into(),
                lent: lent.into(),
                ..Default::default()
            })
        };
        assert_eq!(f("", "low", ""), ["MCU-004", "MOT-001"]);
        assert_eq!(f("", "none", ""), ["MCU-004"]);
        assert_eq!(f("", "", "out"), ["MCU-001", "MCU-004"]);
        assert_eq!(f("", "", "in"), ["MOT-001"]);
        assert_eq!(f("MCU", "low", "out"), ["MCU-004"]);
        assert!(f("MOT", "none", "").is_empty());
    }

    /// Without the marks that keep each number in its own direction.
    fn bare(s: String) -> String {
        s.replace(['\u{2068}', '\u{2069}'], "")
    }

    #[test]
    fn a_line_says_what_is_here_and_lent() {
        let inv = inventory();
        assert_eq!(
            bare(stock_line(Lang::En, &inv.items[0])),
            "12 in the cabinet, 3 lent"
        );
        assert_eq!(
            bare(stock_line(Lang::En, &inv.items[2])),
            "1 in the cabinet"
        );
        assert_eq!(
            bare(stock_line(Lang::Fr, &inv.items[1])),
            "0 dans l’armoire, 1 prêté"
        );
        assert_eq!(
            bare(stock_line(Lang::Ar, &inv.items[0])),
            "12 في الخزانة، 3 مُعارة"
        );
    }

    #[test]
    fn who_has_it_says_since_when() {
        let mut h = Holder {
            loan: "l".into(),
            borrower: "b".into(),
            name: "Team Volt".into(),
            n: 2,
            purpose: Some("Hack It 2027.".into()),
            since: "2026-12-07".into(),
        };
        assert_eq!(
            bare(since_line(Lang::En, &h, 2026)),
            "Hack It 2027. Since Mon 7 Dec"
        );
        h.purpose = None;
        assert_eq!(bare(since_line(Lang::En, &h, 2027)), "Since Mon 7 Dec 2026");
    }

    #[test]
    fn the_csv_can_be_added_again_from_a_file() {
        let mut inv = inventory();
        inv.items[0].description = Some("5 V".into());
        inv.items[0].photo_name = Some("MCU-001.jpg".into());
        let (heads, rows) = export_rows(Lang::En, &inv, &inv.items, false);
        let heads: Vec<_> = heads.iter().map(|h| h.0.as_str()).collect();
        assert_eq!(
            heads,
            [
                "Code",
                "Name",
                "Category",
                "How many",
                "Description",
                "Photo"
            ]
        );
        assert_eq!(
            rows[0],
            [
                "MCU-001",
                "Arduino Uno",
                "Microcontrôleurs",
                "15",
                "5 V",
                "MCU-001.jpg"
            ]
        );
        let (_, rows) = export_rows(Lang::En, &inv, &inv.items, true);
        assert_eq!(rows[2], ["MOT-001", "Mini servo motor", "Motors", "1", ""]);
    }
}
