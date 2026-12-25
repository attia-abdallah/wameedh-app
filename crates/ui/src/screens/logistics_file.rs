//! P9.10 Add from a file (section 0:133016 of the page, PC 356:67200 to 356:71993, phone
//! 358:68359 to 358:68466): the sheet is chosen or dropped, checked here (`logistics_check`),
//! and added when Add is pressed. Then what it added has its own page, where it is undone.

use std::collections::HashSet;

use fluent_bundle::FluentArgs;
use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_supa::stock_files::{Missing, StockFile};
use wasm_bindgen::JsCast;

use super::logistics_check::{
    self as rows, COLUMNS, Check, NewRow, NotASheet, Note, OutRow, Photo, ROWS, ToRow,
};
use super::logistics_inventory::{InventoryState, comma, offline_line, with_n};
use super::logistics_lend::{with_code, wrong};
use super::logistics_notice::{NoticeLine, Said};
use super::logistics_photo::ItemPhoto;
use super::logistics_words::counts;
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, IconButton, ListCard, Sheet, SkeletonRow};
use crate::i18n::t;
use crate::icons::{Icon, IconView};
use crate::screens::media::Thumbs;
use crate::screens::{media_export, people};
use crate::shared::load::{Load, load_error};
use crate::shared::sheet::Table;

/// What the picker offers: the sheet, a .zip, and photos beside the sheet.
const ACCEPT: &str =
    ".csv,.tsv,.txt,.xlsx,.zip,image/jpeg,image/png,image/webp,image/heic,.heic,.heif";
/// The rows a tab shows at first, and each time more are asked for.
const SHOWN: usize = 100;

/// What was chosen, read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Read {
    pub table: Table,
    /// The names of the photos that came with it.
    pub photos: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// Before a file is chosen.
    Choose,
    /// Its rows and photos, once they are counted.
    Reading(Option<(u32, u32)>),
    Check,
    Adding,
}

/// Why the file can't be used.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    NotRead,
    NoName,
    TooMany,
}

/// Why nothing was added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotAdded {
    /// The inventory changed since it was read: the check is made again.
    Changed,
    Error(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    New,
    To,
    Out,
}

/// The photos of the file just added, sent one after the other.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Photos {
    pub sent: u32,
    pub total: u32,
    /// The items without theirs, and the last error.
    pub failed: Vec<String>,
    pub code: String,
    pub going: bool,
}

/// Kept by the section: the check stays while another page is looked at, the photos go on.
#[derive(Clone, Copy)]
pub struct FileForm {
    pub step: RwSignal<Step>,
    pub refused: RwSignal<Option<Refused>>,
    /// The file's name.
    pub name: RwSignal<String>,
    pub read: RwSignal<Read>,
    /// The photos themselves, in the order of their names, and to look at.
    pub files: StoredValue<Vec<web_sys::File>, LocalStorage>,
    pub urls: RwSignal<Vec<String>>,
    /// The rows that are a new item, though one has the same name.
    pub apart: RwSignal<HashSet<u32>>,
    pub tab: RwSignal<Tab>,
    pub not_added: RwSignal<Option<NotAdded>>,
    /// What was added: its id, how many rows, and the ones that weren't, to download.
    pub added: RwSignal<Option<(String, u32, Check)>>,
    pub photos: RwSignal<Option<Photos>>,
    /// The page of a file that was added.
    pub page: RwSignal<Load<StockFile>>,
    pub undoing: RwSignal<bool>,
    pub undo_busy: RwSignal<bool>,
    pub stuck: RwSignal<Option<Missing>>,
}

impl FileForm {
    pub fn new() -> Self {
        Self {
            step: RwSignal::new(Step::Choose),
            refused: RwSignal::new(None),
            name: RwSignal::new(String::new()),
            read: RwSignal::new(Read::default()),
            files: StoredValue::new_local(Vec::new()),
            urls: RwSignal::new(Vec::new()),
            apart: RwSignal::new(HashSet::new()),
            tab: RwSignal::new(Tab::New),
            not_added: RwSignal::new(None),
            added: RwSignal::new(None),
            photos: RwSignal::new(None),
            page: RwSignal::new(Load::Loading),
            undoing: RwSignal::new(false),
            undo_busy: RwSignal::new(false),
            stuck: RwSignal::new(None),
        }
    }

    /// Back to choosing one.
    pub fn clear(&self) {
        for u in self
            .urls
            .get_untracked()
            .iter()
            .filter(|u| u.starts_with("blob:"))
        {
            let _ = web_sys::Url::revoke_object_url(u);
        }
        self.urls.set(Vec::new());
        self.files.set_value(Vec::new());
        self.read.set(Read::default());
        self.apart.set(HashSet::new());
        self.not_added.set(None);
        self.refused.set(None);
        self.tab.set(Tab::New);
        self.step.set(Step::Choose);
    }

    /// The check of what was read, against the inventory as it is.
    pub fn check(&self, state: &InventoryState) -> Result<Check, NotASheet> {
        let InventoryState::Ready(inv) = state else {
            return Ok(Check::default());
        };
        self.read.with(|r| {
            self.apart
                .with(|a| rows::check(inv, &r.table, &r.photos, a))
        })
    }
}

impl Default for FileForm {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Clone, Copy)]
pub struct FileActions {
    pub choose: Callback<Vec<web_sys::File>>,
    pub add: Callback<()>,
    /// Leaves the check without adding.
    pub cancel: Callback<()>,
    pub to_inventory: Callback<()>,
    pub undo: Callback<()>,
    pub on_retry: Callback<()>,
    pub send_photos: Callback<()>,
    pub notice_undo: Callback<u32>,
}

/// The empty sheet, with the names of its columns.
pub fn save_template(lang: Lang) {
    let heads = COLUMNS.map(|k| (t(lang, k, None), 1.0));
    people::download(
        &media_export::csv(&heads, &[]),
        &format!("{}.csv", t(lang, "sf-template-file", None)),
        "text/csv;charset=utf-8",
    );
}

/// The rows that weren't added, as they were in the sheet, with what is wrong at the end.
fn save_out(lang: Lang, file: &str, c: &Check) {
    let wide = c
        .out
        .iter()
        .map(|o| o.cells.len())
        .max()
        .unwrap_or(0)
        .max(c.heads.len());
    let why = t(lang, "sf-why", None);
    // Downloaded before and corrected: its own column takes the new reason.
    let had = c.heads.iter().position(|h| *h == why);
    let fill = |cells: &[String], last: String| {
        let mut row = cells.to_vec();
        row.resize(wide, String::new());
        match had {
            Some(at) => row[at] = last,
            None => row.push(last),
        }
        row
    };
    let heads: Vec<_> = fill(&c.heads, why).into_iter().map(|h| (h, 1.0)).collect();
    let rows: Vec<_> = c
        .out
        .iter()
        .map(|o| fill(&o.cells, why_words(lang, o)))
        .collect();
    let mut a = FluentArgs::new();
    a.set(
        "file",
        file.rsplit_once('.').map_or(file, |f| f.0).to_string(),
    );
    let name = t(lang, "sf-out-file", Some(&a)).replace(['\u{2068}', '\u{2069}'], "");
    people::download(
        &media_export::csv(&heads, &rows),
        &format!("{name}.csv"),
        "text/csv;charset=utf-8",
    );
}

fn why_words(lang: Lang, o: &OutRow) -> String {
    match o.why {
        rows::Why::NoName => t(lang, "sf-w-name", None),
        rows::Why::NoNumber => t(lang, "sf-w-many", None),
        rows::Why::NotANumber => t(lang, "sf-w-number", None),
        rows::Why::Nothing => t(lang, "sf-w-nothing", None),
        rows::Why::TooLong(column, n) => {
            let mut a = FluentArgs::new();
            a.set("column", t(lang, column, None));
            a.set("n", n);
            t(lang, "sf-w-long", Some(&a))
        }
    }
}

fn note_words(lang: Lang, n: &Note) -> String {
    let mut a = FluentArgs::new();
    let key = match n {
        Note::NewCategory(code) => {
            a.set("code", code.clone());
            "sf-n-category"
        }
        Note::NoPhotoFile(file) => {
            a.set("file", file.clone());
            "sf-n-no-photo"
        }
        Note::KeepsName(name) => {
            a.set("name", name.clone());
            "sf-n-name"
        }
        Note::FillsDescription => "sf-n-description",
        Note::FillsPhoto => "sf-n-photo",
        Note::FillsBoth => "sf-n-both",
        Note::WithRow(row) => {
            a.set("row", *row);
            "sf-n-with-row"
        }
    };
    t(lang, key, Some(&a))
}

/// "New category, code 3DP. No photo file named nema17.jpg. Added without a photo."
fn notes(lang: Lang, all: &[Note]) -> String {
    all.iter()
        .map(|n| note_words(lang, n).trim_end_matches('.').to_string())
        .collect::<Vec<_>>()
        .join(". ")
}

/// "45 rows and 38 photos".
fn rows_and_photos(lang: Lang, n: u32, photos: u32) -> String {
    let rows = with_n(lang, "sf-rows", n);
    if photos == 0 {
        return rows;
    }
    let mut a = FluentArgs::new();
    a.set("a", rows);
    a.set("b", with_n(lang, "sf-photos", photos));
    t(lang, "sf-and", Some(&a))
}

fn said_of(lang: Lang, key: &str, name: &'static str, value: String) -> String {
    let mut a = FluentArgs::new();
    a.set(name, value);
    t(lang, key, Some(&a))
}

fn list(e: Option<web_sys::FileList>) -> Vec<web_sys::File> {
    e.map(|l| (0..l.length()).filter_map(|i| l.item(i)).collect())
        .unwrap_or_default()
}

#[component]
pub fn FileScreen(
    form: FileForm,
    #[prop(into)] state: Signal<InventoryState>,
    /// The page of a file that was added, instead of adding one.
    done: bool,
    phone: bool,
    #[prop(into)] offline: Signal<bool>,
    #[prop(into)] read_at: Signal<String>,
    said: Signal<Said>,
    thumbs: Thumbs,
    actions: FileActions,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let ready = Memo::new(move |_| state.with(|s| matches!(s, InventoryState::Ready(_))));
    let head = if phone {
        view! {
            <nav class="lg-nav"><IconButton icon=Icon::Back label=tr("go-back") on_click=actions.to_inventory /></nav>
        }
        .into_any()
    } else {
        view! {
            <div class="lg-back"><Button label=tr("inv-title") kind=ButtonKind::Quiet on_click=actions.to_inventory /></div>
        }
        .into_any()
    };
    let foot = move || {
        let checks = matches!(form.step.get(), Step::Check | Step::Adding);
        (phone && !done && checks && ready.get())
            .then(|| view! { <div class="lg-foot lg-foot-wide"><AddButton form=form state=state offline=offline add=actions.add /></div> })
    };
    let body = move || {
        if done {
            return view! { <Added form=form phone=phone offline=offline actions=actions /> }
                .into_any();
        }
        match state.with(|s| match s {
            InventoryState::Loading => Load::Loading,
            InventoryState::Error(c) => Load::Error(c.clone()),
            InventoryState::Ready(_) => Load::Ready(()),
        }) {
            Load::Loading => loading().into_any(),
            Load::Error(code) => {
                load_error(ui.lang.get(), "inv-error-title", code, actions.on_retry)
            }
            Load::Ready(()) => view! {
                {move || match form.step.get() {
                    Step::Choose => view! { <Choose form=form phone=phone choose=actions.choose /> }.into_any(),
                    Step::Reading(n) => view! {
                        <p class="t-body lg-copy" role="status">{move || {
                            let lang = ui.lang.get();
                            match n {
                                Some((r, p)) => said_of(lang, "sf-reading", "what", rows_and_photos(lang, r, p)),
                                None => t(lang, "sf-reading-file", None),
                            }
                        }}</p>
                        {loading()}
                    }
                    .into_any(),
                    Step::Check | Step::Adding => view! {
                        <Checked form=form state=state phone=phone offline=offline thumbs=thumbs actions=actions />
                    }
                    .into_any(),
                }}
            }
            .into_any(),
        }
    };
    let title = move || {
        if done {
            return form.page.with(|p| match p {
                Load::Ready(f) => f.name.clone(),
                _ => form.name.get(),
            });
        }
        if form.step.get() == Step::Choose {
            t(ui.lang.get(), "inv-from-file", None)
        } else {
            form.name.get()
        }
    };
    view! {
        <div class="lg sf" class:lg-phone=phone class:lg-full=phone class:lg-form-page=phone>
            <div class="lg-main">
                {head}
                <h1 class="t-large-title lg-title sf-title"><bdi>{title}</bdi></h1>
                <NoticeLine said=said on_undo=actions.notice_undo />
                {offline_line(ui, offline, read_at, ready.into(), "inv-offline")}
                {body}
            </div>
            {foot}
        </div>
    }
}

fn loading() -> impl IntoView {
    view! { <div class="lg-loading" aria-busy="true">{(0..6).map(|_| view! { <SkeletonRow /> }).collect_view()}</div> }
}

/// The drop zone, and what each column says.
#[component]
fn Choose(form: FileForm, phone: bool, choose: Callback<Vec<web_sys::File>>) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let input = NodeRef::<leptos::html::Input>::new();
    let over = RwSignal::new(false);
    let ask = Callback::new(move |_: ()| {
        if let Some(i) = input.get_untracked() {
            i.set_value("");
            i.click();
        }
    });
    let template = Callback::new(move |_: ()| save_template(ui.lang.get_untracked()));
    let refused = move || {
        form.refused.get().map(|why| {
            let lang = ui.lang.get();
            let mut a = FluentArgs::new();
            a.set("file", form.name.get());
            a.set("n", ROWS as u32);
            let key = match why {
                Refused::NotRead => "sf-not-read",
                Refused::NoName => "sf-no-name",
                Refused::TooMany => "sf-too-many",
            };
            wrong(t(lang, key, Some(&a)).replace("F-4", "F\u{2060}-\u{2060}4"))
        })
    };
    let pick = view! {
        <input type="file" multiple accept=ACCEPT hidden node_ref=input
            on:change=move |_| choose.run(list(input.get_untracked().and_then(|i| i.files()))) />
        <div class="sf-drop" class:sf-drop-over=move || over.get() class:sf-drop-wrong=move || form.refused.with(Option::is_some)
            on:dragover=move |ev: web_sys::DragEvent| { ev.prevent_default(); over.set(true) }
            on:dragleave=move |ev: web_sys::DragEvent| {
                // Leaving for one of its own children isn't leaving.
                let to = ev.related_target().and_then(|x| x.dyn_into::<web_sys::Node>().ok());
                let zone = ev.current_target().and_then(|x| x.dyn_into::<web_sys::Node>().ok());
                if !(to.is_some() && zone.is_some_and(|z| z.contains(to.as_ref()))) { over.set(false) }
            }
            on:drop=move |ev: web_sys::DragEvent| {
                ev.prevent_default();
                over.set(false);
                choose.run(list(ev.data_transfer().and_then(|d| d.files())));
            }>
            {(!phone).then(|| view! { <p class="t-body-strong lg-ink">{tr("sf-drop")}</p> })}
            <p class="t-label-regular lg-copy">{tr(if phone { "sf-kinds-phone" } else { "sf-kinds" })}</p>
            <div class="lg-actions">
                <Button label=tr("sf-choose") on_click=ask />
                {(!phone).then(|| view! { <Button label=tr("inv-template") kind=ButtonKind::Secondary on_click=template /> })}
            </div>
        </div>
    };
    let says: [Option<&'static str>; 6] = if phone {
        [
            Some("sf-p-code"),
            Some("sf-p-needed"),
            None,
            Some("sf-p-needed"),
            None,
            Some("sf-p-photo"),
        ]
    } else {
        [
            Some("sf-c-code"),
            Some("sf-c-name"),
            Some("sf-c-category"),
            Some("sf-c-many"),
            None,
            Some("sf-c-photo"),
        ]
    };
    let columns = COLUMNS
        .into_iter()
        .zip(says)
        .map(|(k, says)| {
            view! {
                <div class="sf-column">
                    <span class="sf-column-name">{tr(k)}</span>
                    {says.map(|s| view! { <span class=if phone { "t-caption lg-copy" } else { "t-body lg-copy" }>{tr(s)}</span> })}
                </div>
            }
        })
        .collect_view();
    view! {
        <p class="t-body lg-copy">{tr("sf-what")}</p>
        {refused}
        {pick}
        {phone.then(|| view! { <div class="lg-back"><Button label=tr("inv-template") kind=ButtonKind::Quiet on_click=template /></div> })}
        <h2 class="t-label lg-copy">{tr("sf-columns")}</h2>
        <ListCard>{columns}</ListCard>
    }
}

#[component]
fn AddButton(
    form: FileForm,
    state: Signal<InventoryState>,
    offline: Signal<bool>,
    add: Callback<()>,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let n = Memo::new(move |_| state.with(|s| form.check(s)).map_or(0, |c| c.rows()));
    let busy = Signal::derive(move || form.step.get() == Step::Adding);
    view! {
        <Button label=Signal::derive(move || {
            let lang = ui.lang.get();
            if busy.get() { t(lang, "sf-adding", None) } else { with_n(lang, "sf-add", n.get()) }
        }) busy=busy disabled=Signal::derive(move || offline.get() || n.get() == 0) on_click=add />
    }
}

/// What it would add, before anything is.
#[component]
fn Checked(
    form: FileForm,
    state: Signal<InventoryState>,
    phone: bool,
    offline: Signal<bool>,
    thumbs: Thumbs,
    actions: FileActions,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let check = Memo::new(move |_| state.with(|s| form.check(s)).unwrap_or_default());
    let busy = Memo::new(move |_| form.step.get() == Step::Adding);
    let more = RwSignal::new(SHOWN);
    let count = move |tab: Tab| {
        check.with(|c| match tab {
            Tab::New => c.new.len(),
            Tab::To => c.to.len(),
            Tab::Out => c.out.len(),
        }) as u32
    };
    let what = move || {
        let lang = ui.lang.get();
        let n = [Tab::New, Tab::To, Tab::Out].map(count).iter().sum();
        // A phone has room for the rows only.
        let photos = if phone {
            0
        } else {
            form.read.with(|r| r.photos.len() as u32)
        };
        [rows_and_photos(lang, n, photos), t(lang, "sf-until", None)].join(". ")
    };
    let not_added = move || {
        form.not_added.get().map(|why| {
            let lang = ui.lang.get();
            wrong(match why {
                NotAdded::Changed => t(lang, "sf-changed", None),
                NotAdded::Error(code) => with_code(lang, "sf-not-added", &code),
            })
        })
    };
    let tab = move |which: Tab, key: &'static str| {
        view! {
            <button type="button" role="tab" class="view t-label" aria-selected=move || (form.tab.get() == which).to_string()
                on:click=move |_| { more.set(SHOWN); form.tab.set(which) }>
                {move || with_n(ui.lang.get(), key, count(which))}
            </button>
        }
    };
    let own_photo = move |p: &Option<Photo>| match p {
        Some(Photo::File(i)) => {
            let i = *i;
            Some(
                view! {
                    <span class="lg-photo sf-photo" aria-hidden="true">
                        {move || form.urls.with(|u| u.get(i).filter(|u| !u.is_empty()).cloned())
                            .map(|u| view! { <img src=u alt="" loading="lazy" /> })}
                    </span>
                }
                .into_any(),
            )
        }
        _ => None,
    };
    let photo_to = move |r: &ToRow| {
        match &r.to.photo {
        Some(p) => Some(
            view! { <ItemPhoto item=r.to.id.clone() photo=p.clone() thumbs=thumbs class="sf-photo" /> }
                .into_any(),
        ),
        None => own_photo(&r.photo),
    }
    };
    let choice = move |r: &ToRow| {
        let at = r.at;
        let is_new = r.asks.as_ref().is_some_and(Option::is_some);
        let half = move |key: &'static str, apart: bool| {
            view! {
                <button type="button" class="sf-choice t-label" aria-pressed=(is_new == apart).to_string() disabled=busy
                    on:click=move |_| form.apart.update(|s| { if apart { s.insert(at); } else { s.remove(&at); } })>
                    {tr(key)}
                </button>
            }
        };
        view! {
            <div class="sf-choices" role="group" aria-label=r.name.clone()>{half("sf-add-to-it", false)}{half("sf-a-new", true)}</div>
        }
    };
    let new_code = move |r: &ToRow| {
        r.asks
            .clone()
            .flatten()
            .map(|c| said_of(ui.lang.get(), "sf-n-new-code", "code", c))
    };

    // PC: a table.
    let heads = move |keys: &'static [&'static str]| {
        view! {
            <div class="sf-row sf-head t-label" role="row">
                {keys.iter().map(|k| view! { <span role="columnheader">{tr(k)}</span> }).collect_view()}
            </div>
        }
    };
    let new_row = move |r: NewRow| {
        view! {
            <div class="sf-row" role="row">
                <span role="cell">{own_photo(&r.photo)}</span>
                <span role="cell" class="lg-code lg-own">{r.code}</span>
                <span role="cell" class="t-body lg-name lg-own">{r.name}</span>
                <span role="cell" class="t-body lg-name lg-own">{r.category}</span>
                <span role="cell" class="t-body">{r.n}</span>
                <span role="cell" class="t-label-regular lg-copy">{notes(ui.lang.get(), &r.notes)}</span>
            </div>
        }
    };
    let to_row = move |r: ToRow| {
        let lang = ui.lang.get();
        let to = if r.asks.is_some() {
            format!("{}{}{}", r.to.name, comma(lang), r.to.code)
        } else {
            r.to.name.clone()
        };
        view! {
            <div class="sf-row" role="row">
                <span role="cell">{photo_to(&r)}</span>
                <span role="cell" class="lg-code lg-own">{r.code.clone()}</span>
                <span role="cell" class="t-body lg-name lg-own">{r.name.clone()}</span>
                <span role="cell" class="t-body lg-name lg-own">{to}</span>
                <span role="cell" class="t-body"><bdi dir="ltr">{format!("+{}", r.n)}</bdi></span>
                <span role="cell" class="t-label-regular lg-copy sf-notes">
                    {r.asks.is_some().then(|| choice(&r))}
                    {new_code(&r)}
                    {(!r.notes.is_empty()).then(|| view! { <span>{notes(lang, &r.notes)}</span> })}
                </span>
            </div>
        }
    };
    let out_row = move |r: OutRow| {
        let why = why_words(ui.lang.get(), &r);
        view! {
            <div class="sf-row" role="row">
                <span role="cell" class="t-body lg-ink">{r.at}</span>
                <span role="cell" class="lg-code lg-own">{r.code}</span>
                <span role="cell" class="t-body lg-name lg-own">{r.name}</span>
                <span role="cell" class="t-body lg-name lg-own">{r.category}</span>
                <span role="cell" class="t-body lg-own">{r.many}</span>
                <span role="cell" class="t-body sf-wrong">{why}</span>
            </div>
        }
    };
    // A phone: lines.
    let line = move |photo: Option<AnyView>, title: String, says: AnyView, end: Option<AnyView>| {
        view! {
            <li class="sf-line">
                <span class="sf-line-photo">{photo}</span>
                <span class="lg-line-text">
                    <span class="t-body-strong lg-name lg-own">{title}</span>
                    {says}
                </span>
                {end}
            </li>
        }
    };
    // The code in its own font.
    let caption = |code: &str, first: String, rest: String| {
        let sep = if first.is_empty() || rest.is_empty() {
            ""
        } else {
            ". "
        };
        let (before, code, after) = match first.split_once(code) {
            Some((a, b)) if !code.is_empty() => (a.to_string(), code.to_string(), b.to_string()),
            _ => (first, String::new(), String::new()),
        };
        view! {
            <span class="t-caption lg-copy">{before}<span class="mono">{code}</span>{after}{sep}{rest}</span>
        }
        .into_any()
    };
    let new_line = move |r: NewRow| {
        let lang = ui.lang.get();
        let says = [r.code.clone(), r.category, r.n.to_string()]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(comma(lang));
        line(
            own_photo(&r.photo),
            r.name,
            caption(&r.code, says, notes(lang, &r.notes)),
            None,
        )
    };
    let to_line = move |r: ToRow| {
        let lang = ui.lang.get();
        let mut a = FluentArgs::new();
        a.set("code", r.to.code.clone());
        a.set("name", r.to.name.clone());
        a.set("n", r.n);
        let key = if r.asks.is_some() {
            "sf-same"
        } else {
            "sf-adds"
        };
        let more = new_code(&r)
            .into_iter()
            .chain((!r.notes.is_empty()).then(|| notes(lang, &r.notes)))
            .collect::<Vec<_>>()
            .join(". ");
        let title = if r.name.is_empty() {
            r.to.name.clone()
        } else {
            r.name.clone()
        };
        let end = r.asks.is_some().then(|| choice(&r).into_any());
        line(
            photo_to(&r),
            title,
            caption(&r.to.code, t(lang, key, Some(&a)), more),
            end,
        )
    };
    let out_line = move |r: OutRow| {
        let lang = ui.lang.get();
        let row = format!("{} {}", t(lang, "sf-row", None), r.at);
        let says = std::iter::once(row)
            .chain(
                [r.code.clone(), r.category.clone()]
                    .into_iter()
                    .filter(|s| !s.is_empty()),
            )
            .collect::<Vec<_>>()
            .join(comma(lang));
        let why = why_words(lang, &r);
        let title = if r.name.is_empty() {
            r.code.clone()
        } else {
            r.name.clone()
        };
        let says = view! { <span class="t-caption lg-copy">{says}</span><span class="t-caption sf-wrong">{why}</span> }.into_any();
        line(None, title, says, None)
    };

    let shown = move || {
        let (most, tab) = (more.get(), form.tab.get());
        let class = match tab {
            Tab::New => "sf-new",
            Tab::To => "sf-to",
            Tab::Out => "sf-out",
        };
        let rows = check.with(|c| match (tab, phone) {
            (Tab::New, true) => c
                .new
                .iter()
                .take(most)
                .cloned()
                .map(new_line)
                .collect_view()
                .into_any(),
            (Tab::To, true) => {
                c.to.iter()
                    .take(most)
                    .cloned()
                    .map(to_line)
                    .collect_view()
                    .into_any()
            }
            (Tab::Out, true) => c
                .out
                .iter()
                .take(most)
                .cloned()
                .map(out_line)
                .collect_view()
                .into_any(),
            (Tab::New, false) => c
                .new
                .iter()
                .take(most)
                .cloned()
                .map(new_row)
                .collect_view()
                .into_any(),
            (Tab::To, false) => {
                c.to.iter()
                    .take(most)
                    .cloned()
                    .map(to_row)
                    .collect_view()
                    .into_any()
            }
            (Tab::Out, false) => c
                .out
                .iter()
                .take(most)
                .cloned()
                .map(out_row)
                .collect_view()
                .into_any(),
        });
        let n = count(tab);
        if n == 0 {
            let key = match tab {
                Tab::New => "sf-none-new",
                Tab::To => "sf-none-to",
                Tab::Out => "sf-none-out",
            };
            return view! { <p class="t-body lg-copy sf-none">{tr(key)}</p> }.into_any();
        }
        let rest = n.saturating_sub(most as u32);
        let table = if phone {
            view! { <ul class=format!("sf-lines {class}")>{rows}</ul> }.into_any()
        } else {
            let keys: &'static [&'static str] = match tab {
                Tab::New => &[
                    "inv-photo",
                    "inv-code",
                    "inv-name",
                    "inv-category",
                    "inv-how-many",
                    "sf-note",
                ],
                Tab::To => &[
                    "inv-photo",
                    "inv-code",
                    "sf-in-file",
                    "sf-adds-to",
                    "inv-how-many",
                    "sf-note",
                ],
                Tab::Out => &[
                    "sf-row",
                    "inv-code",
                    "inv-name",
                    "inv-category",
                    "inv-how-many",
                    "sf-why",
                ],
            };
            view! { <div class=format!("sf-table {class}") role="table" aria-label=tr("sf-in-file")>{heads(keys)}{rows}</div> }.into_any()
        };
        view! {
            {table}
            {(rest > 0).then(|| view! {
                <div class="lg-back">
                    <Button label=Signal::derive(move || with_n(ui.lang.get(), "sf-more", rest.min(SHOWN as u32))) kind=ButtonKind::Quiet
                        on_click=Callback::new(move |_| more.update(|m| *m += SHOWN)) />
                </div>
            })}
            {(tab == Tab::Out).then(|| view! {
                <div class="lg-back">
                    <Button label=Signal::derive(move || with_n(ui.lang.get(), "sf-get-these", n)) kind=ButtonKind::Secondary
                        on_click=Callback::new(move |_| check.with_untracked(|c| save_out(ui.lang.get_untracked(), &form.name.get_untracked(), c))) />
                </div>
            })}
        }
        .into_any()
    };
    view! {
        <p class="t-body lg-copy">{what}</p>
        {not_added}
        <div class="views sf-tabs" role="tablist">
            {tab(Tab::New, "sf-new")}
            {tab(Tab::To, if phone { "sf-to-phone" } else { "sf-to" })}
            {tab(Tab::Out, "sf-out")}
        </div>
        {shown}
        {(!phone).then(|| view! {
            <div class="lg-actions">
                <AddButton form=form state=state offline=offline add=actions.add />
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet disabled=busy on_click=actions.cancel />
            </div>
        })}
    }
}

/// What a file added, right after or found again in an item's history.
#[component]
fn Added(
    form: FileForm,
    phone: bool,
    offline: Signal<bool>,
    actions: FileActions,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let page = move || match form.page.get() {
        Load::Loading => loading().into_any(),
        Load::Error(code) => load_error(ui.lang.get(), "sf-page-error", code, actions.on_retry),
        Load::Ready(f) => {
            let lang = ui.lang.get();
            // Its rows are known on this device only, right after.
            let just = form.added.with(|a| {
                a.as_ref()
                    .filter(|a| a.0 == f.id && !f.undone)
                    .map(|a| (a.1, a.2.out.len() as u32))
            });
            let message = just.map(|(n, _)| {
                let first = with_n(lang, "sf-added", n);
                if phone {
                    return first;
                }
                let mut a = FluentArgs::new();
                a.set("made", f.made);
                a.set("to", f.added_to);
                format!("{first} {}", t(lang, "sf-added-of", Some(&a)))
            });
            let fact = move |key: &'static str, value: String| {
                view! { <div class="row"><span class="row-text t-body">{tr(key)}</span><span class="row-value t-body">{value}</span></div> }
            };
            let categories = (!f.categories.is_empty()).then(|| {
                let n = f.categories.len().to_string();
                if phone {
                    n
                } else {
                    format!("{n}{}{}", comma(lang), f.categories.join(comma(lang)))
                }
            });
            let photos = move || {
                let p = form.photos.get().filter(|_| just.is_some())?;
                let mut a = FluentArgs::new();
                a.set("n", p.sent);
                a.set("total", p.total);
                Some(fact(
                    "sf-r-photos",
                    t(ui.lang.get(), "sf-photos-of", Some(&a)),
                ))
            };
            let not_sent = move || {
                let p = form
                    .photos
                    .get()
                    .filter(|p| just.is_some() && !p.going && !p.failed.is_empty())?;
                let lang = ui.lang.get();
                let mut a = FluentArgs::new();
                a.set("n", p.failed.len() as u32);
                a.set("names", names_of(lang, &p.failed));
                a.set("code", super::logistics_inventory::one_piece(&p.code));
                Some(view! {
                    <p class="form-message form-message-error t-label-regular lg-message" role="alert">
                        <IconView icon=Icon::Alert size=18 />
                        <span>
                            {t(lang, "sf-photos-failed", Some(&a))}
                            " "
                            <button type="button" class="message-action" on:click=move |_| actions.send_photos.run(())>{tr("me-retry")}</button>
                        </span>
                    </p>
                })
            };
            let undone = f.undone;
            let left = just.filter(|j| j.1 > 0).map(|j| j.1);
            // Until its photos are there, what it added isn't whole.
            let waits = Signal::derive(move || {
                offline.get() || form.photos.with(|p| p.as_ref().is_some_and(|p| p.going))
            });
            view! {
                {message.map(|m| view! {
                    <p class="form-message form-message-success t-label-regular lg-message" role="status">
                        <IconView icon=Icon::Check size=18 /><span>{m}</span>
                    </p>
                })}
                {undone.then(|| view! {
                    <p class="form-message t-label-regular lg-message" role="status">
                        <IconView icon=Icon::Alert size=18 /><span>{tr("sf-was-undone")}</span>
                    </p>
                })}
                {not_sent}
                <ListCard>
                    {fact("sf-r-new", f.made.to_string())}
                    {fact("sf-r-to", f.added_to.to_string())}
                    {categories.map(|c| fact("sf-r-categories", c))}
                    {photos}
                    {(f.left_out > 0).then(|| fact("sf-r-out", f.left_out.to_string()))}
                </ListCard>
                <div class="lg-actions sf-after">
                    <Button label=tr("sf-open") on_click=actions.to_inventory />
                    {left.map(|n| view! {
                        <Button label=Signal::derive(move || with_n(ui.lang.get(), "sf-get-out", n)) kind=ButtonKind::Secondary
                            on_click=Callback::new(move |_| form.added.with_untracked(|a| if let Some(a) = a {
                                save_out(ui.lang.get_untracked(), &form.name.get_untracked(), &a.2)
                            })) />
                    })}
                    {(!undone).then(|| view! {
                        <Button label=tr("sf-undo") kind=ButtonKind::Quiet disabled=waits on_click=Callback::new(move |_| form.undoing.set(true)) />
                    })}
                </div>
            }
            .into_any()
        }
    };
    let file = Memo::new(move |_| match form.page.get() {
        Load::Ready(f) => f,
        _ => StockFile::default(),
    });
    let title = Signal::derive(move || {
        said_of(
            ui.lang.get(),
            "sf-undo-title",
            "file",
            file.with(|f| f.name.clone()),
        )
    });
    let takes = move || {
        let lang = ui.lang.get();
        file.with(|f| {
            let made = (f.made > 0).then(|| with_n(lang, "sf-undo-made", f.made));
            let to = (f.added_to > 0).then(|| with_n(lang, "sf-undo-to", f.added_to));
            let what = match (made, to) {
                (Some(x), Some(y)) => {
                    let mut a = FluentArgs::new();
                    a.set("a", x);
                    a.set("b", y);
                    t(lang, "sf-and", Some(&a))
                }
                (x, y) => x.or(y).unwrap_or_default(),
            };
            let mut all = said_of(lang, "sf-undo-what", "what", what);
            if !f.categories.is_empty() {
                let mut a = FluentArgs::new();
                a.set("n", f.categories.len() as u32);
                a.set("names", f.categories.join(comma(lang)));
                all = format!("{all} {}", t(lang, "sf-undo-categories", Some(&a)));
            }
            all
        })
    };
    let stuck_open = RwSignal::new(form.stuck.with_untracked(Option::is_some));
    // The words stay while the dialog closes.
    let stuck = RwSignal::new(form.stuck.get_untracked().unwrap_or_default());
    Effect::new(move |_| {
        if let Some(m) = form.stuck.get() {
            stuck.set(m);
            stuck_open.set(true);
        }
    });
    Effect::new(move |_| {
        if !stuck_open.get() && form.stuck.with_untracked(Option::is_some) {
            form.stuck.set(None);
        }
    });
    let stuck_words = move || {
        let lang = ui.lang.get();
        stuck.with(|m| {
            let mut a = FluentArgs::new();
            a.set("n", m.missing.iter().map(|i| i.n).sum::<u32>());
            a.set(
                "names",
                counts(lang, m.missing.iter().map(|i| (i.name.as_str(), i.n))),
            );
            t(
                lang,
                if m.lent {
                    "sf-stuck-lent"
                } else {
                    "sf-stuck-gone"
                },
                Some(&a),
            )
        })
    };
    view! {
        {page}
        <Sheet open=form.undoing title=title form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=Callback::new(move |_| form.undoing.set(false)) />
                <Button label=tr("sf-undo-do") kind=ButtonKind::Destructive busy=form.undo_busy on_click=actions.undo />
            }.into_any())>
            <p class="t-body">{takes}</p>
        </Sheet>
        <Sheet open=stuck_open title=tr("sf-stuck") form=true wide=true
            actions=Box::new(move || view! {
                <Button label=tr("sf-ok") on_click=Callback::new(move |_| stuck_open.set(false)) />
            }.into_any())>
            <p class="t-body">{stuck_words}</p>
        </Sheet>
    }
}

/// The first few, and how many more.
fn names_of(lang: Lang, all: &[String]) -> String {
    const FEW: usize = 5;
    let mut s = all
        .iter()
        .take(FEW)
        .cloned()
        .collect::<Vec<_>>()
        .join(comma(lang));
    if all.len() > FEW {
        s.push('…');
    }
    s
}

/// Debug pages: `#sf-*`, Figma's stock-2026.xlsx, checked as a real one is.
#[cfg(debug_assertions)]
#[component]
pub fn FilePreview(state: String) -> impl IntoView {
    use super::logistics_sample as sample;
    use wameedh_supa::stock_files::MissingItem;
    let ui = expect_context::<Ui>();
    let lang = ui.lang.get_untracked();
    let form = FileForm::new();
    let is = |all: &[&str]| all.contains(&state.as_str());
    let (table, photos) = sample::sheet(lang, is(&["full"]));
    form.name.set(
        match state.as_str() {
            "notread" => "stock-2026.pdf",
            "noname" => "stock.csv",
            "long" => "inventaire-complet-du-club-scientifique-avant-le-demenagement-de-decembre-2026.xlsx",
            _ => "stock-2026.xlsx",
        }
        .into(),
    );
    form.refused.set(match state.as_str() {
        "notread" => Some(Refused::NotRead),
        "noname" => Some(Refused::NoName),
        "toomany" => Some(Refused::TooMany),
        _ => None,
    });
    let from = crate::screens::media::debug_thumbs();
    let urls = photos.iter().map(|(_, n)| {
        from.want.run(n.to_string());
        from.urls
            .with_untracked(|u| u.get(*n).cloned())
            .unwrap_or_default()
    });
    form.urls.set(urls.collect());
    form.read.set(Read {
        table,
        photos: photos.iter().map(|p| p.0.to_string()).collect(),
    });
    form.step.set(match state.as_str() {
        "reading" => Step::Reading(Some((45, 38))),
        "adding" => Step::Adding,
        "choose" | "notread" | "noname" | "toomany" => Step::Choose,
        _ => Step::Check,
    });
    form.tab.set(match state.as_str() {
        "to" | "apart" | "adding" | "changed" => Tab::To,
        "out" => Tab::Out,
        _ => Tab::New,
    });
    if state == "apart" {
        form.apart.set([12].into());
    }
    form.not_added.set(match state.as_str() {
        "notsaved" => Some(NotAdded::Error("D-503".into())),
        "changed" => Some(NotAdded::Changed),
        _ => None,
    });
    let done = is(&[
        "added", "photos", "notsent", "undo", "stuck", "written", "undone", "found",
    ]);
    form.page.set(Load::Ready(StockFile {
        id: "f".into(),
        name: "stock-2026.xlsx".into(),
        categories: vec![sample::printing(lang)],
        left_out: 2,
        made: 12,
        added_to: 31,
        undone: state == "undone",
    }));
    let inv = sample::inventory_for_sheet(lang);
    let st = InventoryState::Ready(inv);
    if is(&["added", "photos", "notsent"]) {
        let c = untrack(|| form.check(&st)).unwrap_or_default();
        form.added.set(Some(("f".into(), 43, c)));
    }
    form.photos.set(match state.as_str() {
        "photos" => Some(Photos {
            sent: 12,
            total: 38,
            going: true,
            ..Default::default()
        }),
        "notsent" => Some(Photos {
            sent: 36,
            total: 38,
            failed: vec!["Raspberry Pi Pico".into(), sample::flame(lang)],
            code: "F-500".into(),
            going: false,
        }),
        _ => None,
    });
    form.undoing.set(state == "undo");
    form.stuck.set(is(&["stuck", "written"]).then(|| Missing {
        missing: vec![
            MissingItem {
                name: "Raspberry Pi Pico".into(),
                n: 2,
            },
            MissingItem {
                name: sample::flame(lang),
                n: 1,
            },
        ],
        lent: state == "stuck",
    }));
    let nothing = Callback::new(|_: ()| ());
    let actions = FileActions {
        choose: Callback::new(|_| ()),
        add: nothing,
        cancel: nothing,
        to_inventory: nothing,
        undo: nothing,
        on_retry: nothing,
        send_photos: nothing,
        notice_undo: Callback::new(|_| ()),
    };
    let offline = state == "offline";
    let st = RwSignal::new(st);
    let thumbs = sample::thumbs();
    let page = move |phone: bool| {
        view! {
            <FileScreen form=form state=st done=done phone=phone offline=offline read_at="10:42".to_string()
                said=Signal::stored(None) thumbs=thumbs actions=actions />
        }
        .into_any()
    };
    sample::full(page)
}
