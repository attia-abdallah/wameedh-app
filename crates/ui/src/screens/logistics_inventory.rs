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
use crate::i18n::{Sentences, t};
use crate::icons::{Icon, IconView};
use crate::screens::logistics_item::own_fields;
use crate::screens::logistics_many::AddMore;
use crate::screens::logistics_notice::{NoticeLine, Said};
use crate::screens::logistics_photo::{ItemPhoto, PhotoActions, PhotoBlock, PhotoForm};
use crate::screens::logistics_public::{OnPublicList, PublicRow};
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
    /// From the ⋯ menu: they are set up once.
    pub categories: Option<Callback<()>>,
    /// From the ⋯ menu, for who may change the public list (P9.11).
    pub components: Signal<Option<Callback<()>>>,
    pub add: Option<Callback<()>>,
    pub from_file: Option<Callback<()>>,
    pub template: Option<Callback<()>>,
    /// Export.
    pub export: Option<Callback<()>>,
    /// With the item's id.
    pub lend: Option<Callback<String>>,
    pub item: Option<Callback<String>>,
    pub edit: Option<Callback<String>>,
    /// With the item's id, and how many came.
    pub add_more: Option<Callback<(String, u32)>>,
    /// With the loan's id.
    pub loan: Option<Callback<String>>,
    /// What was just pardoned of an item, by its id.
    pub told: Option<Callback<String, Option<String>>>,
    /// How it stands on the public list, for who may change that.
    pub public: Option<OnPublicList>,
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

    /// What the other one has.
    pub fn same_as(&self, other: Find) {
        for (f, o) in [
            (self.words, other.words),
            (self.category, other.category),
            (self.stock, other.stock),
            (self.lent, other.lent),
        ] {
            f.set(o.get_untracked());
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
pub(super) struct Filter {
    words: String,
    /// A category's id; empty is All.
    category: String,
    /// "low" or "none"; empty is Any.
    stock: String,
    /// "out" or "in"; empty is Any.
    lent: String,
}

impl Filter {
    pub(super) fn of(find: Find) -> Self {
        Self {
            words: find.words.get(),
            category: find.category.get(),
            stock: find.stock.get(),
            lent: find.lent.get(),
        }
    }
    fn picks(&self) -> bool {
        !(self.category.is_empty() && self.stock.is_empty() && self.lent.is_empty())
    }
    fn narrows(&self) -> bool {
        self.picks() || !self.words.trim().is_empty()
    }
}

/// The items the filter keeps, in the same order. Every word typed is in the item's code,
/// name or category, or in what its own rows say, whatever its capitals and accents; the code
/// also without its dash.
pub(super) fn matching(inv: &Inventory, f: &Filter) -> Vec<Item> {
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
            let mut text = format!(
                "{} {} {} {category}",
                i.code,
                i.code.replace('-', ""),
                i.name
            );
            for f in &i.fields {
                text.push(' ');
                text.push_str(&f.value);
            }
            let text = plain(&text);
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
    h.purpose
        .iter()
        .map(|p| p.trim_end_matches('.').to_string())
        .chain(since)
        .collect::<Vec<_>>()
        .sentences()
}

/// Category, Stock and Lent: above the list, and in Export.
pub(super) fn filter_picks(find: Find, state: Signal<InventoryState>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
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
    view! {
        <div class="lg-pick"><Select label=tr("inv-category") options=categories value=find.category /></div>
        <div class="lg-pick"><Select label=tr("inv-stock") value=find.stock
            options=options("inv-any", &[("low", "inv-low"), ("none", "inv-stock-none")]) /></div>
        <div class="lg-pick"><Select label=tr("inv-lent") value=find.lent
            options=options("inv-any", &[("out", "inv-lent-out"), ("in", "inv-lent-in")]) /></div>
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
    let words = find.words;
    let menu = RwSignal::new(start == "more");
    let photo_menu = RwSignal::new(start == "photo");
    let adding = RwSignal::new(false);

    let filter = Memo::new(move |_| Filter::of(find));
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
    let to_categories = Signal::derive(move || {
        let may = state.with(|s| matches!(s, InventoryState::Ready(i) if i.edits));
        tools.categories.filter(|_| may)
    });
    // Nothing to export, to add or to set up: no menu.
    let has_menu = Memo::new(move |_| {
        full.get()
            || to_categories.get().is_some()
            || tools.components.get().is_some()
            || (edits.get() && (tools.from_file.is_some() || tools.template.is_some()))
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
                        {move || full.get().then(|| tools.export.map(|go| menu_row("xp-export", go)))}
                        {move || edits.get().then(|| view! {
                            {(!offline.get()).then(|| tools.from_file.map(|go| menu_row("inv-from-file", go)))}
                            {tools.template.map(|go| menu_row("inv-template", go))}
                        })}
                        {move || tools.components.get().map(|go| menu_row("cp-manage-title", go))}
                        {move || to_categories.get().map(|go| menu_row("inv-categories", go))}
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
    // Two layouts: the word names the other one (design rules 9.3).
    let switch = move || {
        let other = move || {
            t(
                ui.lang.get(),
                if grid.get() { "inv-list" } else { "inv-grid" },
                None,
            )
        };
        view! {
            <button type="button" class="view view-link t-label lg-layout" on:click=move |_| grid.update(|g| *g = !*g)>{other}</button>
        }
    };
    // Search, and on PC the filters and the switch.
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
                {filter_picks(find, state)}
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
    let panel = move || {
        beside.get().then(|| {
            view! {
                <ItemPanel item=Signal::derive(move || picked.get()) category=Signal::derive(move || picked.get().and_then(|i| category_name(&i)))
                    edits=edits offline=offline tools=tools thumbs=thumbs form=form photo=photo menu=photo_menu adding=adding
                    on_close=Callback::new(move |()| open.set(None)) />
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

                <Show when=move || show_filters.get()>{filters()}</Show>
                {count}
                {body}
            </div>
            {panel}
        </div>
        // Beside the page, so what is pressed in it closes nothing there.
        {tools.add_more.map(|go| view! { <AddMore item=picked open=adding on_add=go /> })}
    }
}

/// The parts of Logistics, side by side in its heading.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum LogisticsTab {
    Inventory,
    Loans,
}

/// Inventory and Loans.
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
    tools.loans.map(|go| {
        view! {
            <div class="views" role="tablist">
                {word(t(lang, "inv-title", None), on == LogisticsTab::Inventory, tools.inventory)}
                {word(loans, on == LogisticsTab::Loans, Some(go))}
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
    /// Add more's dialog.
    adding: RwSignal<bool>,
    on_close: Callback<()>,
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
            {(!i.fields.is_empty()).then(|| own_fields(lang, &i.fields))}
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
                {tools.add_more.filter(|_| e).map(|_| view! {
                    <Button label=tr("it-add-more") kind=ButtonKind::Quiet disabled=offline on_click=Callback::new(move |_| adding.set(true)) />
                })}
            </div>
        })
    };
    view! {
        <aside class="lg-panel panel-closes" aria-label=tr("inv-item")>
            <crate::screens::shell::PanelClose on_close=on_close />
            <PhotoBlock item=item edits=edits offline=offline phone=false thumbs=thumbs form=form photo=photo menu=menu class="lg-photo-panel" />
            {facts}
            {actions}
            {tools.public.map(|list| view! { <PublicRow list=list item=id offline=offline /> })}
        </aside>
    }
}

/// Debug pages: `#inv-*`, with Figma's samples (P9.01) and the design's stand-in photos.
#[cfg(debug_assertions)]
#[component]
pub fn InventoryPreview(state: String) -> impl IntoView {
    use super::logistics_export::{ExportView, InventoryExport};
    use super::logistics_notice::Notice;
    use super::logistics_sample as sample;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let mut inv = sample::inventory(lang, &state);
    if state == "pardoned" {
        sample::pardon(&mut inv);
    }
    if state == "fields" {
        sample::with_fields(lang, &mut inv);
        sample::with_long_field(lang, &mut inv);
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
    let nothing = Callback::new(|_: ()| ());
    let with = Callback::new(|_: String| ());
    let exporting = InventoryExport::new();
    let tools = InventoryTools {
        inventory: Some(nothing),
        loans: Some(nothing),
        categories: Some(nothing),
        add: Some(nothing),
        components: Signal::stored(Some(nothing)),
        from_file: Some(nothing),
        template: Some(nothing),
        export: Some(Callback::new(move |_| exporting.start(find))),
        lend: Some(with),
        item: Some(with),
        edit: Some(with),
        add_more: Some(Callback::new(|_| ())),
        loan: Some(with),
        told: (state == "pardoned").then(|| Callback::new(sample::told)),
        public: super::logistics_public::sample(&state),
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
                broken: 0,
                gone: 0,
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
    if state.starts_with("export") {
        exporting.start(find);
        exporting.failed(state == "exportfailed");
    }
    let asks = state == "exportleave";
    view! {
        {sample::shell(screen)}
        <ExportView export=exporting state=Signal::stored(st.get_value()) thumbs=thumbs asks=asks />
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wameedh_supa::logistics::{Category, Field};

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
                Item {
                    fields: vec![Field {
                        name: "Torque".into(),
                        value: "1.8 kg·cm at 4.8 V".into(),
                        ..Field::default()
                    }],
                    ..item("MOT-001", "Mini servo motor", 1, 0)
                },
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
        assert_eq!(words("servo 1.8"), ["MOT-001"], "what its own rows say");
        assert!(words("torque").is_empty(), "not what they are called");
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
}
