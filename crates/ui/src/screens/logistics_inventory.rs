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
    StateBlock, TextField, UploadRow, UploadState,
};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::pdf;
use crate::screens::media::{Thumbs, when_seen};
use crate::shared::load::Load;

pub type InventoryState = Load<Inventory>;

/// The most a photo may weigh, in MB (the server checks it again).
const LIMIT: u32 = 25;
/// "Running low" (R115) is 1 or fewer.
const LOW: u32 = 1;

/// What opens the screens around the inventory; one that is `None` isn't built yet and shows
/// nothing.
#[derive(Clone, Copy, Default)]
pub struct InventoryTools {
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
}

/// A photo on its way, or that didn't get there, for one item.
#[derive(Debug, Clone, PartialEq)]
pub struct Sending {
    pub item: String,
    /// "uno-front.jpg, 3.1 MB".
    pub name: String,
    pub state: UploadState,
}

/// Kept by the section, so a photo goes on while another item is open.
#[derive(Clone, Copy)]
pub struct PhotoForm {
    pub sending: RwSignal<Option<Sending>>,
    /// The file, for Retry.
    pub file: StoredValue<Option<web_sys::File>, LocalStorage>,
    /// Items whose photo was just removed, while Undo shows; each with its turn.
    pub removed: RwSignal<Vec<(String, u32)>>,
    /// What the server refused: the item, the words' key and the code.
    pub failed: RwSignal<Option<(String, &'static str, String)>>,
}

impl PhotoForm {
    pub fn new() -> Self {
        Self {
            sending: RwSignal::new(None),
            file: StoredValue::new_local(None),
            removed: RwSignal::new(Vec::new()),
            failed: RwSignal::new(None),
        }
    }
    fn is_removed(&self, item: &str) -> bool {
        self.removed.with(|l| l.iter().any(|(i, _)| i == item))
    }
}

/// What the item panel does; `phone` never sees it.
#[derive(Clone, Copy)]
pub struct PhotoActions {
    pub save: Callback<Item>,
    /// Sends `form.file` for this item.
    pub send: Callback<String>,
    pub remove: Callback<String>,
    pub undo: Callback<String>,
}

/// Why it was refused, and whether trying again can help.
pub fn refused(lang: Lang, code: &str) -> UploadState {
    let caption = match code {
        "F-413" => crate::controls::too_large(lang, LIMIT, None),
        "F-415" => crate::controls::wrong_type(lang, &t(lang, "inv-photo-kinds", None), false),
        "F-500" => crate::controls::stopped(lang),
        _ => {
            let mut a = FluentArgs::new();
            a.set("code", code.to_string());
            t(lang, "server-error", Some(&a))
        }
    };
    UploadState::Failed {
        caption,
        retry: !matches!(code, "F-413" | "F-415" | "A-403"),
    }
}

/// Refused before sending: another type, or over the limit. By the file's ending, as the
/// server does: browsers often give a HEIC no type.
pub fn check(name: &str, size: f64) -> Option<&'static str> {
    let end = name
        .rsplit_once('.')
        .map(|(_, e)| e.to_lowercase())
        .unwrap_or_default();
    if !matches!(end.as_str(), "jpg" | "jpeg" | "png" | "heic" | "heif") {
        Some("F-415")
    } else if size > f64::from(LIMIT) * 1_000_000.0 {
        Some("F-413")
    } else {
        None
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

fn with_n(lang: Lang, key: &str, n: u32) -> String {
    let mut a = FluentArgs::new();
    a.set("n", n);
    t(lang, key, Some(&a))
}

/// "D-503" never breaks at its dash.
fn one_piece(code: &str) -> String {
    code.replace('-', "\u{2060}-\u{2060}")
}

fn comma(lang: Lang) -> &'static str {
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
fn since_line(lang: Lang, h: &Holder, this_year: i32) -> String {
    let since = Day::parse(&h.since).map(|d| {
        let mut a = FluentArgs::new();
        a.set(
            "day",
            if d.year == this_year {
                d.short_with_weekday(lang)
            } else {
                d.format_with_weekday(lang)
            },
        );
        t(lang, "inv-since", Some(&a))
    });
    h.purpose
        .iter()
        .map(|p| p.trim_end_matches('.').to_string())
        .chain(since)
        .collect::<Vec<_>>()
        .join(". ")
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

/// A new photo has a new id, so an old copy is never shown for it.
pub fn photo_key(item: &str, photo: &str) -> String {
    format!("{item}/{photo}")
}

/// An item's photo, asked for once it comes into view. One that can't be had shows nothing.
#[component]
fn ItemPhoto(
    item: String,
    photo: String,
    thumbs: Thumbs,
    /// Where it is: it gives the size.
    class: &'static str,
) -> impl IntoView {
    let node = NodeRef::<leptos::html::Span>::new();
    let key = StoredValue::new(photo_key(&item, &photo));
    when_seen(
        node,
        Callback::new(move |_| {
            let key = key.get_value();
            if !thumbs.urls.with_untracked(|u| u.contains_key(&key)) {
                thumbs.want.run(key);
            }
        }),
    );
    let url = Memo::new(move |_| thumbs.urls.with(|u| key.with_value(|k| u.get(k).cloned())));
    view! {
        <span class=format!("lg-photo {class}") class:sk=move || url.get().is_none() aria-hidden="true" node_ref=node>
            {move || url.get().filter(|u| !u.is_empty()).map(|u| view! { <img src=u alt="" /> })}
        </span>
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
    tools: InventoryTools,
    thumbs: Thumbs,
    form: PhotoForm,
    photo: PhotoActions,
    on_retry: Callback<()>,
    on_back: Callback<()>,
    /// The debug pages: what is typed and picked, and the menu that is open.
    #[prop(optional)]
    start: &'static str,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let words = RwSignal::new(match start {
        "search" => "servo".to_string(),
        "nothing" => "raspberry".to_string(),
        _ => String::new(),
    });
    let pick = |on: bool, v: &str| RwSignal::new(if on { v.to_string() } else { String::new() });
    let category = pick(start == "nomatch", "SEN");
    let stock = pick(matches!(start, "low" | "nomatch"), "low");
    let lent = pick(start == "lent", "out");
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

    // The heading.
    let views = move || {
        // "Inventory" alone would be a choice of one.
        (tools.loans.is_some() || tools.categories.is_some()).then(|| {
            let out = state.with(|s| match s {
                InventoryState::Ready(i) => i.out,
                _ => 0,
            });
            let lang = ui.lang.get();
            let loans = if out > 0 && !phone {
                with_n(lang, "inv-loans-out", out)
            } else {
                t(lang, "inv-loans", None)
            };
            let word = move |label: String, go: Option<Callback<()>>| {
                go.map(|go| {
                    view! {
                        <button type="button" role="tab" class="view t-label" aria-selected="false"
                            on:click=move |_| go.run(())>{label}</button>
                    }
                })
            };
            view! {
                <div class="views" role="tablist">
                    <button type="button" role="tab" class="view t-label" aria-selected="true">{t(lang, "inv-title", None)}</button>
                    {word(loans, tools.loans)}
                    {word(t(lang, "inv-categories", None), tools.categories)}
                </div>
            }
        })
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

    let clear = move || {
        for f in [words, category, stock, lent] {
            f.set(String::new());
        }
    };
    let none_shown = move || {
        let lang = ui.lang.get();
        let f = filter.get();
        if f.picks() {
            return view! {
                <StateBlock icon=Icon::Workshop title=t(lang, "inv-no-match", None) body=t(lang, "inv-no-match-body", None)
                    action=Box::new(move || view! {
                        <Button label=tr("inv-clear") kind=ButtonKind::Secondary on_click=Callback::new(move |_| clear()) />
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
    let offline_line = move || {
        (offline.get() && full.get()).then(|| {
            let mut a = FluentArgs::new();
            a.set("at", read_at.get());
            view! {
                <p class="form-message t-label-regular lg-message" role="status">
                    <IconView icon=Icon::Alert size=18 />
                    <span>{t(ui.lang.get(), "inv-offline", Some(&a))}</span>
                </p>
            }
        })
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
                {offline_line}
                {export_error}
                <Show when=move || show_filters.get()>{filters()}</Show>
                {count}
                {body}
            </div>
            {panel}
        </div>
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
    let input = NodeRef::<leptos::html::Input>::new();
    let on_pick = move |_| {
        let Some(i) = input.get_untracked() else {
            return;
        };
        let file = i.files().and_then(|f| f.get(0));
        // Picking the same file again must count as a change.
        i.set_value("");
        let Some(f) = file else { return };
        let why = check(&f.name(), f.size());
        let mb = (f.size() / 1_000_000.0).max(0.1);
        let id = id.get_untracked();
        form.failed.set(None);
        form.sending.set(Some(Sending {
            item: id.clone(),
            name: match why {
                Some("F-415") => f.name(),
                _ => format!("{}, {mb:.1} MB", f.name()),
            },
            state: match why {
                Some(code) => refused(ui.lang.get_untracked(), code),
                None => UploadState::Uploading(0),
            },
        }));
        if why.is_none() {
            form.file.set_value(Some(f));
            photo.send.run(id);
        }
    };
    let sending = Memo::new(move |_| form.sending.get().filter(|s| s.item == id.get()));
    let has_row = Memo::new(move |_| sending.with(Option::is_some));
    let busy = Memo::new(move |_| {
        sending.with(|s| matches!(s, Some(s) if matches!(s.state, UploadState::Uploading(_))))
    });
    let removed = Memo::new(move |_| form.is_removed(&id.get()));
    // Its own memo: the photo stays drawn while the rest of the item changes.
    let picture = Memo::new(move |_| item.with(|i| i.as_ref().and_then(|i| i.photo.clone())));
    let act = move |key: &'static str, go: Callback<()>| {
        view! {
            <button type="button" role="menuitem" class="menu-row t-body"
                on:click=move |_| { menu.set(false); go.run(()) }>
                <span>{tr(key)}</span>
            </button>
        }
    };
    let changes = Memo::new(move |_| edits.get() && !offline.get() && !busy.get());
    // Offline there is nothing it could do.
    let has_actions = Memo::new(move |_| !offline.get());
    let photo_box = move || {
        let p = picture.get().filter(|_| !removed.get())?;
        let item_id = id.get_untracked();
        Some(view! {
            <span class="menu-anchor lg-panel-photo" on:keydown=move |ev| if ev.key() == "Escape" && menu.get_untracked() { ev.stop_propagation(); menu.set(false) }>
                <button type="button" class="lg-panel-picture" aria-haspopup="menu" aria-label=tr("inv-photo-options")
                    aria-expanded=move || menu.get().to_string()
                    disabled=move || !has_actions.get()
                    on:click=move |_| menu.update(|o| *o = !*o)>
                    <ItemPhoto item=item_id photo=p thumbs=thumbs class="lg-photo-panel" />
                </button>
                <Show when=move || menu.get() && has_actions.get()>
                    <div class="menu-away" on:click=move |_| menu.set(false)></div>
                    <div class="menu md-menu lg-photo-menu" role="menu" aria-label=tr("inv-photo-options")>
                        {act("inv-photo-save", Callback::new(move |_| {
                            form.failed.set(None);
                            if let Some(i) = item.get_untracked() { photo.save.run(i) }
                        }))}
                        {move || changes.get().then(|| view! {
                            {act("inv-photo-change", Callback::new(move |_| if let Some(i) = input.get_untracked() { i.click() }))}
                            {act("inv-photo-remove", Callback::new(move |_| {
                                form.failed.set(None);
                                form.sending.set(None);
                                photo.remove.run(id.get_untracked());
                            }))}
                        })}
                    </div>
                </Show>
            </span>
        })
    };
    let failed = move || {
        let (_, key, code) = form.failed.get().filter(|(i, ..)| *i == id.get())?;
        let mut a = FluentArgs::new();
        a.set("code", one_piece(&code));
        Some(view! {
            <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                <IconView icon=Icon::Alert size=18 />
                <span>{t(ui.lang.get(), key, Some(&a))}</span>
            </p>
        })
    };
    let row = move || {
        has_row.get().then(|| view! {
            <UploadRow name=Signal::derive(move || sending.get().map(|s| s.name).unwrap_or_default())
                state=Signal::derive(move || sending.get().map_or(UploadState::Saved, |s| s.state))
                on_retry=Callback::new(move |_| photo.send.run(id.get_untracked())) />
        })
    };
    let undo = move || {
        removed.get().then(|| view! {
            <div class="form-message t-label-regular lg-undo" role="status">
                <span>{tr("inv-photo-removed")}</span>
                <Button label=tr("rv-undo") kind=ButtonKind::Quiet on_click=Callback::new(move |_| photo.undo.run(id.get_untracked())) />
            </div>
        })
    };
    let facts = move || {
        let i = item.get()?;
        let lang = ui.lang.get();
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
            match tools.loan {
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
        Some(view! {
            <p class="lg-code lg-own">{i.code.clone()}</p>
            <h2 class="t-title lg-own">{i.name.clone()}</h2>
            {category.get().map(|c| view! { <p class="t-body lg-copy lg-own">{c}</p> })}
            {i.description.clone().map(|d| view! { <p class="t-body lg-description lg-own">{d}</p> })}
            <ListCard>
                {fact("inv-cabinet", t(lang, "inv-of", Some(&a)))}
                {fact("inv-lent", lent)}
            </ListCard>
            {(!i.who.is_empty()).then(|| view! {
                <h3 class="t-label lg-copy">{t(lang, "inv-who", None)}</h3>
                <ListCard>{who}</ListCard>
            })}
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
            <input type="file" accept="image/jpeg,image/png,image/heic,image/heif,.heic,.heif" hidden node_ref=input on:change=on_pick />
            {photo_box}
            {row}
            {undo}
            {failed}
            {facts}
            {actions}
        </aside>
    }
}

/// Debug pages: `#inv-*`, with Figma's samples (P9.01) and the design's stand-in photos.
#[cfg(debug_assertions)]
#[component]
pub fn InventoryPreview(state: String) -> impl IntoView {
    use crate::screens::shell::{PcShell, PhoneShell, TabId, Tool, Who, use_pc};
    use wameedh_supa::logistics::Category;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let say = |en: &str, fr: &str, ar: &str| {
        match lang {
            Lang::En => en,
            Lang::Fr => fr,
            Lang::Ar => ar,
        }
        .to_string()
    };
    let category = |code: &str, name: String| Category {
        id: code.into(),
        code: code.into(),
        name,
    };
    let categories = vec![
        category(
            "MCU",
            say("Microcontrollers", "Microcontrôleurs", "المتحكمات الدقيقة"),
        ),
        category("MOT", say("Motors", "Moteurs", "المحركات")),
        category(
            "DSP",
            say("Output and display", "Affichage", "الإخراج والعرض"),
        ),
        category("PWR", say("Power", "Alimentation", "التغذية")),
        category("SEN", say("Sensors", "Capteurs", "الحساسات")),
    ];
    let board = say(
        "ATmega328P board, 5 V. Comes with its USB cable.",
        "Carte ATmega328P, 5 V. Fournie avec son câble USB.",
        "لوحة ATmega328P، \u{200f}5 V. تأتي مع كابل USB.",
    );
    // Code, name, in the cabinet, lent, its photo's number.
    let nano = 1;
    let mut rows: Vec<(&str, String, u32, u32, &str)> = vec![
        ("MCU-001", "Arduino Uno".into(), 12, 3, "4"),
        ("MCU-002", "ESP32".into(), 4, 2, "1"),
        ("MCU-003", "Blue Pill STM32F103C8T6".into(), 5, 0, "20"),
        ("MCU-004", "Arduino Nano".into(), 0, nano, ""),
        (
            "SEN-001",
            say("Ultrasonic sensor", "Capteur à ultrasons", "حساس فوق صوتي"),
            11,
            4,
            "3",
        ),
        (
            "SEN-002",
            say(
                "IR line tracking",
                "Suivi de ligne IR",
                "تتبّع الخط بالأشعة تحت الحمراء",
            ),
            20,
            6,
            "14",
        ),
        (
            "SEN-003",
            say(
                "DHT22 temperature and humidity",
                "DHT22 température et humidité",
                "DHT22 للحرارة والرطوبة",
            ),
            7,
            0,
            "3",
        ),
        (
            "SEN-004",
            say("LDR sensor", "Capteur LDR", "حساس LDR"),
            40,
            0,
            "",
        ),
        (
            "MOT-001",
            say("Mini servo motor", "Mini servomoteur", "محرك سيرفو صغير"),
            11,
            2,
            "15",
        ),
        (
            "MOT-002",
            say(
                "Servo motor MG996R",
                "Servomoteur MG996R",
                "محرك سيرفو MG996R",
            ),
            4,
            0,
            "",
        ),
        (
            "MOT-003",
            say("Motors with wheels", "Moteurs avec roues", "محركات بعجلات"),
            8,
            4,
            "15",
        ),
        (
            "MOT-004",
            say("Motor driver", "Pilote de moteurs", "مشغّل محركات"),
            9,
            2,
            "20",
        ),
    ];
    if state == "low" {
        rows.extend([
            (
                "PWR-011",
                say(
                    "4-channel 5 V relay module",
                    "Module relais 5 V à 4 canaux",
                    "وحدة مرحّلات 5 V بأربع قنوات",
                ),
                1,
                0,
                "",
            ),
            (
                "PWR-012",
                say(
                    "DC-DC step-down (buck) regulator",
                    "Régulateur abaisseur DC-DC (buck)",
                    "منظّم خافض للجهد DC-DC (buck)",
                ),
                1,
                0,
                "",
            ),
        ]);
    }
    if state == "long" {
        rows[0].1 = "Development board for embedded systems with an ATmega2560, 54 digital inputs and outputs and a USB-B socket".into();
    }
    let holder = |name: String, n: u32, purpose: Option<String>, since: &str| Holder {
        loan: "l".into(),
        name,
        n,
        purpose,
        since: since.into(),
    };
    let items: Vec<Item> = rows
        .into_iter()
        .map(|(code, name, here, lent, photo)| Item {
            id: code.into(),
            code: code.into(),
            name,
            category: Some(code[..3].into()),
            description: match code {
                "MCU-001" => Some(board.clone()),
                "MOT-001" => Some(say(
                    "SG90, 9 g. Comes with its horns and screws.",
                    "SG90, 9 g. Livré avec ses palonniers et ses vis.",
                    "SG90، \u{200f}9 g. يأتي مع أذرعه وبراغيه.",
                )),
                "MCU-003" => Some(say(
                    "STM32F103C8T6, 72 MHz. Program it with an ST-Link.",
                    "STM32F103C8T6, 72 MHz. Se programme avec un ST-Link.",
                    "STM32F103C8T6، \u{200f}72 MHz. يُبرمج بواسطة ST-Link.",
                )),
                _ => None,
            },
            total: here + lent,
            lent,
            photo: (!photo.is_empty()).then(|| photo.to_string()),
            photo_name: (!photo.is_empty()).then(|| format!("{code}.jpg")),
            who: match code {
                "MCU-001" => vec![
                    holder(
                        say("Team Volt", "Équipe Volt", "فريق Volt"),
                        2,
                        Some("Hack It 2027".into()),
                        "2026-12-07",
                    ),
                    holder(
                        say("Rami Ziani", "Rami Ziani", "رامي زياني"),
                        1,
                        Some(say(
                            "Embedded systems project",
                            "Projet de systèmes embarqués",
                            "مشروع الأنظمة المدمجة",
                        )),
                        "2026-12-01",
                    ),
                ],
                "MOT-001" => vec![holder(
                    say("Lina Saadi", "Lina Saadi", "لينا سعدي"),
                    2,
                    None,
                    "2026-12-02",
                )],
                "MCU-004" => vec![holder(
                    say("Lina Saadi", "Lina Saadi", "لينا سعدي"),
                    1,
                    None,
                    "2026-12-02",
                )],
                _ => vec![],
            },
        })
        .collect();
    let inv = Inventory {
        edits: state != "view",
        out: if state == "none" { 0 } else { 14 },
        categories,
        items: if state == "none" { vec![] } else { items },
    };
    let st = match state.as_str() {
        "loading" => InventoryState::Loading,
        "error" => InventoryState::Error("D-503".into()),
        _ => InventoryState::Ready(inv),
    };
    let form = PhotoForm::new();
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
        "low" | "nothing" | "nomatch" | "loading" | "error" | "offline" | "none" | "closed" => None,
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
    let offline = state == "offline";
    // What is live before the screens around it are built.
    let live = matches!(state.as_str(), "live" | "view");
    let nothing = Callback::new(|_: ()| ());
    let with = Callback::new(|_: String| ());
    let tools = if live {
        InventoryTools::default()
    } else {
        InventoryTools {
            loans: Some(nothing),
            categories: Some(nothing),
            add: Some(nothing),
            from_file: Some(nothing),
            template: Some(nothing),
            lend: Some(with),
            item: Some(with),
            edit: Some(with),
            loan: Some(with),
        }
    };
    let from = crate::screens::media::debug_thumbs();
    let urls = RwSignal::new(std::collections::HashMap::new());
    let thumbs = Thumbs {
        urls,
        want: Callback::new(move |key: String| {
            let n = key
                .rsplit_once('/')
                .map(|(_, n)| n.to_string())
                .unwrap_or_default();
            from.want.run(n.clone());
            let u = from
                .urls
                .with_untracked(|u| u.get(&n).cloned())
                .unwrap_or_default();
            urls.update(|m| {
                m.insert(key, u);
            });
        }),
    };
    let photo = PhotoActions {
        save: Callback::new(|_| ()),
        send: with,
        remove: Callback::new(move |i: String| form.removed.update(|l| l.push((i, 0)))),
        undo: Callback::new(move |i: String| form.removed.update(|l| l.retain(|(x, _)| *x != i))),
    };
    let st = StoredValue::new(st);
    let screen = move |phone: bool| {
        view! {
            <InventoryScreen state=Signal::stored(st.get_value()) phone=phone offline=Signal::stored(offline)
                read_at=Signal::stored("10:42".to_string()) open=open grid=grid tools=tools thumbs=thumbs form=form
                photo=photo on_retry=nothing on_back=nothing start=start />
        }
    };
    let pc = use_pc();
    view! {
        <Show when=move || pc.get() fallback=move || view! {
            <PhoneShell who=Signal::stored(Who::PowerHolder) selected=RwSignal::new(TabId::Manage) bare=true
                inbox=0u32 offline=false on_inbox=nothing on_search=nothing>{screen(true)}</PhoneShell>
        }>
            <PcShell expanded=RwSignal::new(true)
                tools=Signal::stored(vec![Tool::People, Tool::WorkshopManagement, Tool::CheckIn, Tool::Media, Tool::Logistics])
                selected=RwSignal::new("logistics")>{screen(false)}</PcShell>
        </Show>
    }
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

    #[test]
    fn a_photo_is_checked_before_it_is_sent() {
        assert_eq!(check("uno.HEIC", 5.0), None);
        assert_eq!(check("uno.jpg", 25_000_001.0), Some("F-413"));
        assert_eq!(check("uno.pdf", 5.0), Some("F-415"));
        assert_eq!(check("uno", 5.0), Some("F-415"));
    }
}
