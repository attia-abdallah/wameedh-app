//! Export to PDF (P9.01, 1032:389528): which items, by the same search and filters as the page,
//! which start as they are there, and what the list says of each. And the lists themselves:
//! the CSV has the columns "Add from a file" reads (R112), so it can be added again.

use leptos::prelude::*;
use wameedh_core::Lang;
use wameedh_core::date::Day;
use wameedh_supa::logistics::{Category, Holder, Inventory, Item};

use super::logistics_inventory::{
    Filter, Find, InventoryState, comma, filter_picks, matching, with_n,
};
use super::logistics_lend::{form_page, wrong};
use super::logistics_photo::photo_key;
use super::logistics_words::counts;
use crate::app::Ui;
use crate::controls::{Button, ButtonKind, Checkbox, TextField};
use crate::i18n::t;
use crate::pdf;
use crate::screens::media::Thumbs;
use crate::screens::{media_export, people};

/// What can appear beside the code and the name, in the order of the page.
const PARTS: [&str; 6] = [
    "inv-photo",
    "inv-category",
    "inv-description",
    "inv-cabinet",
    "inv-lent",
    "inv-who",
];
const PHOTO: usize = 0;
const CATEGORY: usize = 1;
const DESCRIPTION: usize = 2;
const CABINET: usize = 3;
const LENT: usize = 4;
const WHO: usize = 5;

type Heads = Vec<(String, f64)>;
type Rows = Vec<Vec<String>>;

#[derive(Clone, Copy)]
pub struct ExportForm {
    pub open: RwSignal<bool>,
    pub find: Find,
    pub parts: [RwSignal<bool>; 6],
    pub busy: RwSignal<bool>,
    pub failed: RwSignal<bool>,
}

impl ExportForm {
    pub fn new() -> Self {
        Self {
            open: RwSignal::new(false),
            find: Find::new(),
            parts: std::array::from_fn(|_| RwSignal::new(true)),
            busy: RwSignal::new(false),
            failed: RwSignal::new(false),
        }
    }

    /// Starts with what the page shows; what to print stays as last time.
    pub fn start(&self, page: Find) {
        self.find.same_as(page);
        self.failed.set(false);
        self.open.set(true);
    }
}

impl Default for ExportForm {
    fn default() -> Self {
        Self::new()
    }
}

fn category(inv: &Inventory, i: &Item) -> String {
    inv.category_of(i).map_or(String::new(), |c| c.name.clone())
}

fn csv_rows(lang: Lang, inv: &Inventory, items: &[Item]) -> (Heads, Rows) {
    let heads = [
        "inv-code",
        "inv-name",
        "inv-category",
        "inv-how-many",
        "inv-description",
        "inv-photo",
    ];
    let row = |i: &Item| {
        vec![
            i.code.clone(),
            i.name.clone(),
            category(inv, i),
            i.total.to_string(),
            i.description.clone().unwrap_or_default(),
            i.photo_name.clone().unwrap_or_default(),
        ]
    };
    (
        heads.map(|k| (t(lang, k, None), 1.0)).to_vec(),
        items.iter().map(row).collect(),
    )
}

fn plain(s: String) -> String {
    s.replace(['\u{2068}', '\u{2069}'], "")
}

/// The code, the name and what is ticked; the items under their categories when that is
/// ticked, in the order given otherwise. The photos come after, in the order of the items.
fn pdf_table(lang: Lang, inv: &Inventory, items: &mut [Item], parts: [bool; 6]) -> pdf::Table {
    let mut groups = vec![];
    if parts[CATEGORY] {
        let place = |i: &Item| {
            let at = |c: &Category| Some(&c.id) == i.category.as_ref();
            inv.categories.iter().position(at).unwrap_or(usize::MAX)
        };
        items.sort_by_key(place);
        let mut at = 0;
        for part in items.chunk_by(|a, b| place(a) == place(b)) {
            let title = match category(inv, &part[0]) {
                c if c.is_empty() => t(lang, "inv-x-no-category", None),
                c => c,
            };
            groups.push((
                at,
                title,
                plain(with_n(lang, "inv-count", part.len() as u32)),
            ));
            at += part.len();
        }
    }
    let columns: Vec<_> = [
        (true, "inv-code", 1.1, pdf::Look::Code),
        (true, "inv-name", 5.2, pdf::Look::Name),
        (parts[CABINET], "inv-cabinet", 1.3, pdf::Look::Count),
        (parts[LENT], "inv-lent", 0.9, pdf::Look::Number),
        (parts[WHO], "inv-who", 2.6, pdf::Look::Plain),
    ]
    .into_iter()
    .enumerate()
    .filter(|(_, c)| c.0)
    .collect();
    let cell = |i: &Item, column: usize| match column {
        0 => i.code.clone(),
        1 => i.name.clone(),
        2 => i.in_cabinet().to_string(),
        3 if i.lent == 0 => String::new(),
        3 => i.lent.to_string(),
        _ => {
            // Each on its own line, so names in both scripts keep their order.
            let one = |h: &Holder| counts(lang, [(h.name.as_str(), h.n)]);
            plain(i.who.iter().map(one).collect::<Vec<_>>().join("\n"))
        }
    };
    let row = |i: &Item| columns.iter().map(|(k, _)| cell(i, *k)).collect();
    let note = |i: &Item| i.description.clone().unwrap_or_default();
    pdf::Table {
        title: t(lang, "inv-title", None),
        heads: columns
            .iter()
            .map(|(_, c)| (t(lang, c.1, None), c.2))
            .collect(),
        looks: columns.iter().map(|(_, c)| c.3).collect(),
        rows: items.iter().map(row).collect(),
        notes: if parts[DESCRIPTION] {
            items.iter().map(note).collect()
        } else {
            vec![]
        },
        groups,
        rtl: lang == Lang::Ar,
        ..Default::default()
    }
}

pub fn save_csv(lang: Lang, inv: &Inventory, items: &[Item]) {
    let (heads, rows) = csv_rows(lang, inv, items);
    people::download(
        &media_export::csv(&heads, &rows),
        &format!("{}.csv", t(lang, "inv-title", None)),
        "text/csv;charset=utf-8",
    );
}

/// Each item's photo as an address on the device, empty for one without or that can't be had.
/// A few at a time, for a slow connection.
async fn photos(items: &[Item], thumbs: Thumbs) -> Vec<String> {
    const TOGETHER: usize = 8;
    let keys: Vec<Option<String>> = items
        .iter()
        .map(|i| i.photo.as_ref().map(|p| photo_key(&i.id, p)))
        .collect();
    let all: Vec<&String> = keys.iter().flatten().collect();
    for few in all.chunks(TOGETHER) {
        let there = |k: &str| thumbs.urls.with_untracked(|u| u.contains_key(k));
        for k in few.iter().filter(|k| !there(k)) {
            thumbs.want.run(k.to_string());
        }
        // Half a minute at most for each few.
        for _ in 0..300 {
            if few.iter().all(|k| there(k)) {
                break;
            }
            media_export::pause(100).await;
        }
    }
    let url = |k: Option<String>| {
        k.and_then(|k| thumbs.urls.with_untracked(|u| u.get(&k).cloned()))
            .unwrap_or_default()
    };
    keys.into_iter().map(url).collect()
}

/// Makes the PDF and saves it; false when it couldn't be made.
async fn save_pdf(
    lang: Lang,
    inv: Inventory,
    mut items: Vec<Item>,
    parts: [bool; 6],
    thumbs: Thumbs,
) -> bool {
    let day = Day::parse(&crate::screens::tickets::today()).map(|d| d.format(lang));
    let line = std::iter::once(with_n(lang, "inv-count", items.len() as u32))
        .chain(day)
        .collect::<Vec<_>>()
        .join(comma(lang));
    let mut table = pdf_table(lang, &inv, &mut items, parts);
    table.line = plain(line);
    if parts[PHOTO] {
        table.photos = photos(&items, thumbs).await;
    }
    let title = table.title.clone();
    let blob = pdf::table(&table)
        .await
        .and_then(|b| media_export::made(&b, "application/pdf"));
    blob.map(|b| people::save_blob(&b, &format!("{title}.pdf")))
        .is_some()
}

#[component]
pub fn ExportView(
    form: ExportForm,
    #[prop(into)] state: Signal<InventoryState>,
    phone: bool,
    thumbs: Thumbs,
) -> impl IntoView {
    let ui = expect_context::<Ui>();
    let tr = move |k: &'static str| Signal::derive(move || t(ui.lang.get(), k, None));
    let filter = Memo::new(move |_| Filter::of(form.find));
    let items = Memo::new(move |_| {
        state.with(|s| match s {
            InventoryState::Ready(inv) => filter.with(|f| matching(inv, f)),
            _ => vec![],
        })
    });
    let none = Signal::derive(move || items.with(Vec::is_empty));
    let close = Callback::new(move |_: ()| form.open.set(false));
    let go = Callback::new(move |_: ()| {
        let InventoryState::Ready(inv) = state.get_untracked() else {
            return;
        };
        if form.busy.get_untracked() {
            return;
        }
        let (lang, items) = (ui.lang.get_untracked(), items.get_untracked());
        let parts = form.parts.map(|p| p.get_untracked());
        form.failed.set(false);
        form.busy.set(true);
        leptos::task::spawn_local(async move {
            let ok = save_pdf(lang, inv, items, parts, thumbs).await;
            form.busy.set(false);
            form.failed.set(!ok);
            if ok {
                form.open.set(false);
            }
        });
    });
    let part = move |k: usize| {
        let label = tr(PARTS[k]);
        view! {
            <div class="lg-part">
                <Checkbox checked=form.parts[k] label=label />
                <span class="t-body">{label}</span>
            </div>
        }
    };
    let body = view! {
        {move || form.failed.get().then(|| wrong(t(ui.lang.get(), "inv-x-failed", None)))}
        <TextField label=tr("inv-search") value=form.find.words kind="search" />
        <div class="lg-export-picks">{filter_picks(form.find, state)}</div>
        <p class="t-label lg-copy">{tr("inv-x-what")}</p>
        <div class="lg-parts" role="group" aria-label=tr("inv-x-what")>{(0..6).map(part).collect_view()}</div>
        <p class="t-caption lg-copy" role="status">{move || with_n(ui.lang.get(), "inv-count", items.with(Vec::len) as u32)}</p>
    }
    .into_any();
    let main =
        move || view! { <Button label=tr("inv-x-go") busy=form.busy disabled=none on_click=go /> };
    let actions = ViewFn::from(move || {
        view! {
            <Button label=tr("give-cancel") kind=ButtonKind::Quiet on_click=close />
            {main}
        }
    });
    let foot = ViewFn::from(move || view! { <div class="lg-foot lg-foot-wide">{main}</div> });
    form_page(phone, form.open, tr("inv-pdf"), close, body, actions, foot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn inventory() -> Inventory {
        let item = |code: &str, name: &str, total, lent| Item {
            id: code.into(),
            code: code.into(),
            name: name.into(),
            category: Some("MCU".into()),
            description: Some("5 V".into()),
            total,
            lent,
            photo: None,
            photo_name: Some(format!("{code}.jpg")),
            who: vec![],
            fields: vec![],
        };
        let mut uno = item("MCU-001", "Arduino Uno", 15, 3);
        uno.who = [("Team Volt", 2), ("Rami Ziani", 1)]
            .map(|(name, n)| Holder {
                loan: "l".into(),
                borrower: "b".into(),
                name: name.into(),
                n,
                purpose: None,
                since: "2026-12-07".into(),
            })
            .to_vec();
        Inventory {
            edits: true,
            out: 1,
            categories: vec![Category {
                id: "MCU".into(),
                code: "MCU".into(),
                name: "Microcontrôleurs".into(),
            }],
            items: vec![uno, item("MCU-002", "ESP32", 1, 0)],
        }
    }

    #[test]
    fn the_csv_can_be_added_again_from_a_file() {
        let inv = inventory();
        let (heads, rows) = csv_rows(Lang::En, &inv, &inv.items);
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
    }

    #[test]
    fn the_pdf_says_what_is_ticked() {
        let mut inv = inventory();
        inv.categories.insert(
            0,
            Category {
                id: "SEN".into(),
                code: "SEN".into(),
                name: "Sensors".into(),
            },
        );
        let mut sensor = inv.items[1].clone();
        sensor.category = Some("SEN".into());
        sensor.name = "DHT22".into();
        inv.items.push(sensor);
        let mut items = inv.items.clone();
        let all = pdf_table(Lang::En, &inv, &mut items, [true; 6]);
        assert_eq!(all.heads.len(), 5);
        assert_eq!(
            all.groups,
            [
                (0, "Sensors".into(), "1 item".into()),
                (1, "Microcontrôleurs".into(), "2 items".into())
            ]
        );
        assert_eq!(
            all.rows[1],
            [
                "MCU-001",
                "Arduino Uno",
                "12",
                "3",
                "Team Volt 2\nRami Ziani 1"
            ]
        );
        assert_eq!(all.rows[0], ["MCU-002", "DHT22", "1", "", ""]);
        assert_eq!(all.notes[1], "5 V");
        // As given, and only the code and the name.
        let mut items = inv.items.clone();
        let few = pdf_table(Lang::En, &inv, &mut items, [false; 6]);
        assert_eq!(
            (few.heads.len(), few.groups.len(), few.notes.len()),
            (2, 0, 0)
        );
        assert_eq!(few.rows[0], ["MCU-001", "Arduino Uno"]);
    }
}
